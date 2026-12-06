//! Base UI 1.9.0's Combobox for Dioxus: an input that filters a list of
//! items, with a root that holds the value, the text and the open state,
//! the parts around the input (a group, a trigger, a clear button, chips),
//! a portal, a positioner, a popup with its list, and the list's items,
//! drawn with Base UI's attributes.
//!
//! ```ignore
//! rsx! {
//!     ComboboxRoot { items: projects,
//!         ComboboxInput { placeholder: "Search projects" }
//!         ComboboxPortal {
//!             ComboboxPositioner { side_offset: 6.0,
//!                 ComboboxPopup {
//!                     ComboboxEmpty { "No project matches." }
//!                     ComboboxList {
//!                         each: move |item: ItemLabel| rsx! {
//!                             ComboboxItem { value: item.value, {item.label} }
//!                         },
//!                     }
//!                 }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! Typing opens the list and keeps the items whose label holds the text,
//! compared as the page's `Intl.Collator` does (base sensitivity,
//! punctuation ignored). The focus stays in the input: the arrow keys move
//! a highlight that `aria-activedescendant` names, and Enter or a press
//! picks the item. A combobox with several values draws them as chips.
//! With its input inside the popup, a trigger drawn like a select's opens
//! the list and the input takes the focus.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::combobox::{
    ClosedInput, base_equal, close_reaches_focus_manager, filter_indices, input_after_close,
    toggled, without_index,
};
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::list_navigation::{ListClose, ListOptions, OpeningHighlight};
use ndekoui_core::popup::{CloseEvent, InteractionType, OpenChangeReason, close_interaction};

pub use ndekoui_core::select::ItemLabel;

use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::field::FieldContext;
use crate::focus_trap::use_focus_trap;
use crate::id::use_id;
use crate::labelable::use_labelable_id;
use crate::list_navigation::{
    ListItem, ListNavigation, ListNavigationOptions, use_list_navigation,
};
use crate::motion::{TransitionPresence, use_transition_status};
use crate::position::{Anchor, use_anchor};
use crate::select::{PageItem, read_page_items};

mod chips;
mod input;
mod item;
mod popup;

pub use crate::menu::{MenuGroup as ComboboxGroup, MenuGroupLabel as ComboboxGroupLabel};
pub use chips::{ComboboxChip, ComboboxChipRemove, ComboboxChips};
pub use input::{ComboboxClear, ComboboxIcon, ComboboxInput, ComboboxInputGroup, ComboboxTrigger};
pub use item::{ComboboxItem, ComboboxItemIndicator};
pub use popup::{ComboboxEmpty, ComboboxList, ComboboxPopup, ComboboxPortal, ComboboxPositioner};

const TRUE: &str = "true";
const ITEM_ATTRIBUTE: &str = "data-ndekoui-combobox-item";
const LIST_SUFFIX: &str = "-list";
const POPUP_SUFFIX: &str = "-popup";
const HIDDEN_INPUT_SUFFIX: &str = "-hidden-input";

/// Gives the focus to the element of an id.
const FOCUS_ID: &str = r#"
const id = await dioxus.recv();
const element = document.getElementById(id);
if (element) {
  element.focus();
}
"#;

/// Presses the element of an id, as Base UI's `clickHighlightedItem`.
const CLICK_ID: &str = r#"
const id = await dioxus.recv();
const element = document.getElementById(id);
if (element) {
  element.click();
}
"#;

/// Shows a list scrolled to its top inside its popup, as Base UI scrolls
/// the list's scrolling ancestor for a new query.
const SCROLL_LIST_TO_TOP: &str = r#"
const [popupId, listId] = await dioxus.recv();
const popup = document.getElementById(popupId);
let current = document.getElementById(listId);
while (popup && current && popup.contains(current)) {
  if (current.scrollHeight > current.clientHeight) {
    current.scrollTop = 0;
    break;
  }
  current = current.parentElement;
}
"#;

static NEXT_COMBOBOX: AtomicU64 = AtomicU64::new(0);

/// An item's value, by the mark of its element.
#[derive(Clone, Debug, PartialEq)]
struct ItemValue {
    mark: String,
    value: String,
}

/// How an event opened or closed the list.
fn key_interaction() -> Option<InteractionType> {
    close_interaction(CloseEvent::Key, None)
}

fn focus_interaction() -> Option<InteractionType> {
    close_interaction(CloseEvent::Focus, None)
}

fn pointer_interaction(pointer_type: &str) -> Option<InteractionType> {
    let is_virtual = pointer_type.is_empty();
    let event = CloseEvent::Pointer {
        pointer_type,
        is_virtual,
    };
    close_interaction(event, None)
}

/// The combobox's state, which its parts read and change.
#[derive(Clone, Copy)]
struct Combobox {
    number: u64,
    /// Whether the list is open.
    open: Signal<bool>,
    controlled_open: CopyValue<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    /// The chosen values: one at most unless `multiple`.
    values: Signal<Vec<String>>,
    controlled_values: CopyValue<bool>,
    on_value_change: CopyValue<Option<EventHandler<Vec<String>>>>,
    multiple: bool,
    /// Every item, with its label.
    labels: Signal<Vec<ItemLabel>>,
    /// The items the query keeps.
    filtered: Memo<Vec<ItemLabel>>,
    /// The text in the input.
    input_value: Signal<String>,
    on_input_value_change: CopyValue<Option<EventHandler<String>>>,
    /// The query the list keeps while it closes, Base UI's `closeQuery`.
    close_query: Signal<Option<String>>,
    /// Whether the user typed since the list opened, which stops a single
    /// value's label from keeping every item.
    query_changed: Signal<bool>,
    /// Whether the input is drawn inside the popup: a trigger drawn like a
    /// select's then opens the list.
    input_inside_popup: Signal<bool>,
    modal: bool,
    disabled: Signal<bool>,
    read_only: bool,
    required: bool,
    transition: TransitionPresence,
    /// What opened the list.
    open_method: Signal<Option<InteractionType>>,
    /// What closed the list.
    closed_with: Signal<Option<InteractionType>>,
    /// The root's id: the input outside the popup, or the trigger, takes
    /// it, and the other ids follow it.
    id: Signal<String>,
    /// The element the popup is placed against.
    anchor: Anchor,
    /// The ids of the parts in the page, once they mounted.
    input_id: Signal<Option<String>>,
    trigger_id: Signal<Option<String>>,
    group_id: Signal<Option<String>>,
    chips_id: Signal<Option<String>>,
    positioner_id: CopyValue<String>,
    positioner_in_page: Signal<bool>,
    popup_in_page: Signal<bool>,
    /// The hidden dismiss buttons before the input and after the popup.
    start_dismiss_id: CopyValue<String>,
    end_dismiss_id: CopyValue<String>,
    /// The items the page shows, in page order.
    items: Signal<Vec<PageItem>>,
    item_values: Signal<Vec<ItemValue>>,
    item_changes: Signal<u64>,
    /// The chips, by number, in the order they joined.
    chips: Signal<Vec<u64>>,
    /// The highlighted item, by its place among the drawn items.
    active: Signal<Option<usize>>,
    /// The item a press started on, so its release does not pick it twice.
    pressed_item: CopyValue<Option<String>>,
    /// The side of the anchor the popup went on, while it is placed.
    side: Signal<Option<&'static str>>,
    field: Option<FieldContext>,
}

impl Combobox {
    fn is_open(self) -> bool {
        (self.open)()
    }

    fn is_open_now(self) -> bool {
        let open = self.open.try_peek().map(|open| *open);
        open.unwrap_or_default()
    }

    /// Opens or closes the list, as Base UI's `AriaCombobox` sets its
    /// state. `typed` tells an opening that comes from typing.
    fn set_open(
        self,
        open: bool,
        reason: OpenChangeReason,
        interaction: Option<InteractionType>,
        typed: bool,
    ) {
        let Ok(current) = self.open.try_peek().map(|open| *open) else {
            return;
        };
        if current == open {
            return;
        }
        let handler = *self.on_open_change.peek();
        if let Some(handler) = handler {
            handler.call(open);
        }
        let was_closing = self.close_query.peek().is_some();
        let reopens = open && was_closing;
        if reopens {
            self.reopen(typed);
        }
        let closes_after_typing = !open && *self.query_changed.peek();
        if closes_after_typing {
            self.keep_query_while_closing();
        }
        if open {
            let mut open_method = self.open_method;
            open_method.set(interaction);
        } else {
            let reaches = close_reaches_focus_manager(reason);
            let recorded = interaction.filter(|_| reaches);
            let mut closed_with = self.closed_with;
            closed_with.set(recorded);
        }
        let leaves =
            reason == OpenChangeReason::FocusOut || reason == OpenChangeReason::OutsidePress;
        let inside_popup = *self.input_inside_popup.peek();
        let leaves_field = !open && leaves && inside_popup;
        if leaves_field {
            self.blur_field();
        }
        let controlled = self.controlled_open.cloned();
        if controlled {
            return;
        }
        let mut held = self.open;
        held.set(open);
    }

    /// The list opens again while it closes, as Base UI's
    /// `handleInterruptedReopen`.
    fn reopen(self, typed: bool) {
        let text = self.input_value.peek().clone();
        let close_query = self.close_query.peek().clone().unwrap_or_default();
        let inside_popup = *self.input_inside_popup.peek();
        let has_text = !text.is_empty();
        let names_query = text.trim() == close_query;
        let names_label = text == self.selected_label();
        let names_closing = names_query || names_label;
        let clears = !typed && inside_popup && has_text && names_closing;
        let is_single_label = !self.multiple && !inside_popup && names_label;
        let forgets = clears || !has_text || is_single_label;
        if !typed && forgets {
            let mut query_changed = self.query_changed;
            query_changed.set(false);
        }
        let mut held = self.close_query;
        held.set(None);
        if clears {
            self.set_input(String::new(), false);
        }
    }

    /// The list keeps its query while it closes after the user typed.
    fn keep_query_while_closing(self) {
        let text = self.input_value.peek().clone();
        let query = text.trim().to_string();
        let is_empty = query.is_empty();
        let mut held = self.close_query;
        held.set(Some(query));
        if !self.multiple {
            if is_empty {
                let mut query_changed = self.query_changed;
                query_changed.set(false);
            }
            return;
        }
        let inside_popup = *self.input_inside_popup.peek();
        if inside_popup {
            self.highlight(None);
            return;
        }
        self.set_input(String::new(), false);
    }

    /// Takes `text` into the input. `typed` tells text the user typed,
    /// which lets the query filter a single value's list.
    fn set_input(self, text: String, typed: bool) {
        let current = self.input_value.peek().clone();
        if typed {
            let is_open = self.is_open_now();
            let was_closing = self.close_query.peek().is_some();
            if is_open && was_closing {
                let mut held = self.close_query;
                held.set(None);
            }
            let has_query = !text.trim().is_empty();
            if has_query {
                let mut query_changed = self.query_changed;
                query_changed.set(true);
            }
            self.scroll_list_to_top();
        }
        if current == text {
            return;
        }
        let handler = *self.on_input_value_change.peek();
        if let Some(handler) = handler {
            handler.call(text.clone());
        }
        let mut held = self.input_value;
        held.set(text);
    }

    /// A new query shows the list from its top.
    fn scroll_list_to_top(self) {
        let in_page = *self.popup_in_page.peek();
        if !in_page {
            return;
        }
        let popup_id = self.positioner_id.cloned();
        let list_id = self.list_id_now();
        let script = document::eval(SCROLL_LIST_TO_TOP);
        let _ = script.send((popup_id, list_id));
    }

    /// Chooses `values`, as Base UI's `setSelectedValue`: the input of a
    /// combobox with one value outside the popup shows its label.
    fn set_values(self, values: Vec<String>) {
        let current = self.values.peek().clone();
        if current == values {
            return;
        }
        let handler = *self.on_value_change.peek();
        if let Some(handler) = handler {
            handler.call(values.clone());
        }
        let controlled = self.controlled_values.cloned();
        if !controlled {
            let mut held = self.values;
            held.set(values);
        }
        let inside_popup = *self.input_inside_popup.peek();
        let fills_input = !self.multiple && !inside_popup;
        if fills_input {
            let label = self.selected_label();
            self.set_input(label, false);
        }
    }

    /// A press on the item that holds `value`, as Base UI's
    /// `handleSelection`.
    fn pick(self, value: String, interaction: Option<InteractionType>) {
        if !self.multiple {
            self.set_values(vec![value]);
            self.set_open(false, OpenChangeReason::ItemPress, interaction, false);
            return;
        }
        let was_filtering = self.input_text_trimmed_is_set();
        let current = self.values.peek().clone();
        let next = toggled(&current, &value);
        self.set_values(next);
        if !was_filtering {
            return;
        }
        let inside_popup = *self.input_inside_popup.peek();
        if inside_popup {
            self.set_input(String::new(), false);
            return;
        }
        self.set_open(false, OpenChangeReason::ItemPress, interaction, false);
    }

    /// Whether the input holds text beyond spaces.
    fn input_text_trimmed_is_set(self) -> bool {
        let text = self.input_value.peek();
        !text.trim().is_empty()
    }

    /// Takes the value at `index` out, as a chip's removal.
    fn remove_value_at(self, index: usize) {
        let current = self.values.peek().clone();
        let next = without_index(&current, index);
        self.set_values(next);
    }

    /// Empties the input and the values, as Base UI's `Combobox.Clear`.
    fn clear_all(self) {
        self.set_input(String::new(), false);
        self.set_values(Vec::new());
        self.highlight(None);
    }

    /// The label of `value` among the items, or the value itself.
    fn label_of(self, value: &str) -> String {
        let labels = self.labels.peek();
        let found = labels.iter().find(|item| item.value == value);
        found.map_or_else(|| value.to_string(), |item| item.label.clone())
    }

    /// The label of the chosen value of a combobox with one value, or an
    /// empty text.
    fn selected_label(self) -> String {
        if self.multiple {
            return String::new();
        }
        let values = self.values.peek().clone();
        let Some(value) = values.first() else {
            return String::new();
        };
        self.label_of(value)
    }

    /// The field around the combobox learns that the focus left it.
    fn blur_field(self) {
        let Some(field) = self.field else {
            return;
        };
        field.set_touched(true);
        field.set_focused(false);
        let validates = field.validates_on_blur();
        if !validates {
            return;
        }
        let values = self.values.peek().clone();
        let joined = values.join(",");
        field.commit(joined);
    }

    /// The mark of an item: the combobox's number, then the item's.
    fn item_mark(self, item: u64) -> String {
        let combobox = self.number;
        format!("{combobox}-{item}")
    }

    /// The place of an item among the drawn items.
    fn index_of(self, mark: &str) -> Option<usize> {
        let items = self.items.read();
        items.iter().position(|item| item.mark == mark)
    }

    fn index_of_now(self, mark: &str) -> Option<usize> {
        let items = self.items.peek();
        items.iter().position(|item| item.mark == mark)
    }

    /// An item joined or left the page.
    fn items_changed(self) {
        let mut changes = self.item_changes;
        let Ok(count) = changes.try_peek().map(|count| *count) else {
            return;
        };
        let _ = changes.try_write().map(|mut held| *held = count + 1);
    }

    fn join_value(self, mark: String, value: String) {
        let mut values = self.item_values;
        let Ok(mut held) = values.try_write() else {
            return;
        };
        let found = held.iter_mut().find(|entry| entry.mark == mark);
        if let Some(entry) = found {
            entry.value = value;
            return;
        }
        held.push(ItemValue { mark, value });
    }

    fn leave_value(self, mark: &str) {
        let mut values = self.item_values;
        let Ok(mut held) = values.try_write() else {
            return;
        };
        held.retain(|entry| entry.mark != mark);
    }

    /// Reads the items the page shows, in page order.
    fn read_items(self) {
        let prefix = format!("{}-", self.number);
        let mut items = self.items;
        spawn(async move {
            let read = read_page_items(ITEM_ATTRIBUTE, prefix).await;
            let Some(read) = read else {
                return;
            };
            let current = items.try_peek().map(|held| held.clone());
            let Ok(current) = current else {
                return;
            };
            if current == read {
                return;
            }
            items.set(read);
        });
    }

    /// The first drawn item that holds a chosen value.
    fn selected_index(self) -> Option<usize> {
        let chosen = self.values.read().clone();
        let items = self.items.read();
        let values = self.item_values.read();
        let holds_chosen = |item: &PageItem| {
            let found = values.iter().find(|entry| entry.mark == item.mark);
            found.is_some_and(|entry| chosen.contains(&entry.value))
        };
        items.iter().position(holds_chosen)
    }

    /// Highlights the item at `index`, unless it is highlighted already.
    fn highlight(self, index: Option<usize>) {
        let current = self.active.try_peek().map(|active| *active);
        let Ok(current) = current else {
            return;
        };
        if current == index {
            return;
        }
        let mut active = self.active;
        active.set(index);
    }

    /// Presses the highlighted item, as Base UI's `clickHighlightedItem`.
    fn press_active(self) {
        let active = *self.active.peek();
        let Some(index) = active else {
            return;
        };
        let id = self.item_id_now(index);
        let script = document::eval(CLICK_ID);
        let _ = script.send(id);
    }

    /// Moves the focus to the input.
    fn focus_input(self) {
        let input_id = self.input_id.peek().clone();
        let Some(input_id) = input_id else {
            return;
        };
        let script = document::eval(FOCUS_ID);
        let _ = script.send(input_id);
    }

    /// The ids of the parts around the input, which a press does not count
    /// as outside the popup.
    fn part_ids(self) -> Vec<String> {
        let parts = [
            (self.trigger_id)(),
            (self.chips_id)(),
            (self.group_id)(),
            (self.input_id)(),
        ];
        let mut ids = Vec::with_capacity(parts.len());
        for id in parts.into_iter().flatten() {
            ids.push(id);
        }
        ids
    }

    /// Whether the popup is in the page.
    fn is_mounted(self) -> bool {
        self.transition.is_mounted()
    }

    /// The id of the list.
    fn list_id(self) -> String {
        let id = (self.id)();
        format!("{id}{LIST_SUFFIX}")
    }

    fn list_id_now(self) -> String {
        let id = self.id.peek().clone();
        format!("{id}{LIST_SUFFIX}")
    }

    /// The id of a popup that holds the input, Base UI's
    /// `getComboboxPopupId`.
    fn popup_id(self) -> String {
        let id = (self.id)();
        format!("{id}{POPUP_SUFFIX}")
    }

    /// The id of the item at `index`, Base UI's `${id}-${index}`.
    fn item_id(self, index: usize) -> String {
        let id = (self.id)();
        format!("{id}-{index}")
    }

    fn item_id_now(self, index: usize) -> String {
        let id = self.id.peek().clone();
        format!("{id}-{index}")
    }

    /// Whether a value is chosen.
    fn has_value(self) -> bool {
        let values = self.values.read();
        !values.is_empty()
    }

    /// Whether the query keeps no item.
    fn is_list_empty(self) -> bool {
        let filtered = self.filtered.read();
        filtered.is_empty()
    }

    /// The part the focus goes back to: the input outside the popup, or
    /// the trigger.
    fn reference_id(self) -> Option<String> {
        let inside_popup = (self.input_inside_popup)();
        if inside_popup {
            return (self.trigger_id)();
        }
        (self.input_id)()
    }
}

/// What the parts of a combobox share.
#[derive(Clone, Copy)]
struct ComboboxContext {
    combobox: Combobox,
    navigation: ListNavigation,
}

/// The combobox of the part, which must be drawn inside a root.
fn use_combobox() -> ComboboxContext {
    let context = try_use_context::<ComboboxContext>();
    context.expect("a combobox part is drawn inside ComboboxRoot")
}

/// The items the query keeps, for a list drawn from them, as Base UI's
/// `Combobox.Collection`. Call it inside `ComboboxRoot`.
pub fn use_combobox_items() -> Memo<Vec<ItemLabel>> {
    let combobox = use_combobox().combobox;
    combobox.filtered
}

/// Base UI's `Combobox.Root`: holds the value, the text in the input and
/// the open state, filters `items` by the text, and gives its parts their
/// state.
#[component]
pub fn ComboboxRoot(
    /// Every item, with its label.
    #[props(default)]
    items: Vec<ItemLabel>,
    /// Whether several values can be chosen, drawn as chips.
    #[props(default)]
    multiple: bool,
    /// The chosen values, when the caller holds them.
    value: Option<Vec<String>>,
    /// The values chosen at first.
    #[props(default)]
    default_value: Vec<String>,
    on_value_change: Option<EventHandler<Vec<String>>>,
    on_input_value_change: Option<EventHandler<String>>,
    /// The input's text, when the caller holds it, as Base UI's
    /// `inputValue`.
    input_value: Option<String>,
    /// Whether the list is open, when the caller holds it.
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    id: Option<String>,
    /// The name the chosen values are sent under in a form.
    name: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    /// Whether the page behind the open list is locked.
    #[props(default)]
    modal: bool,
    /// Whether the arrow keys go from the last item back to the first.
    #[props(default = true)]
    loop_focus: bool,
    /// Whether the pointer highlights the item under it.
    #[props(default = true)]
    highlight_item_on_hover: bool,
    children: Element,
) -> Element {
    let field = FieldContext::use_around();
    let control_id = use_labelable_id(id);
    let field_disabled = field.is_some_and(FieldContext::is_disabled);
    let is_disabled = disabled || field_disabled;
    let initial_open = open.unwrap_or(default_open);
    let open_signal = use_signal(move || initial_open);
    let initial_values = value.clone().unwrap_or_else(|| default_value.clone());
    let given_input = input_value;
    let starting = starting_label(&items, &initial_values, multiple);
    let given_text = given_input.clone();
    let first_label = given_text.unwrap_or(starting);
    let values_signal = use_signal(move || initial_values);
    let labels = use_signal(|| items.clone());
    let input_value = use_signal(move || first_label);
    let close_query = use_signal(|| None::<String>);
    let query_changed = use_signal(|| false);
    let filtered = use_memo(move || {
        let is_open = open_signal();
        let closing = close_query();
        let text = input_value();
        let query = query_of(is_open, closing, &text);
        let changed = query_changed();
        let chosen = values_signal();
        let all = labels.read();
        let single_label = single_label_of(&all, &chosen, multiple, changed);
        filter_items(&all, &query, single_label.as_deref())
    });
    let is_open = open_signal();
    let transition = use_transition_status(is_open);
    let anchor = use_anchor();
    let positioner_id = use_id();
    let start_dismiss_id = use_id();
    let end_dismiss_id = use_id();
    let combobox = use_hook(move || Combobox {
        number: NEXT_COMBOBOX.fetch_add(1, Ordering::Relaxed),
        open: open_signal,
        controlled_open: CopyValue::new(false),
        on_open_change: CopyValue::new(None),
        values: values_signal,
        controlled_values: CopyValue::new(false),
        on_value_change: CopyValue::new(None),
        multiple,
        labels,
        filtered,
        input_value,
        on_input_value_change: CopyValue::new(None),
        close_query,
        query_changed,
        // No input outside the popup is in the page yet, as Base UI starts.
        input_inside_popup: Signal::new(true),
        modal,
        disabled: Signal::new(is_disabled),
        read_only,
        required,
        transition,
        open_method: Signal::new(None),
        closed_with: Signal::new(None),
        id: Signal::new(String::new()),
        anchor,
        input_id: Signal::new(None),
        trigger_id: Signal::new(None),
        group_id: Signal::new(None),
        chips_id: Signal::new(None),
        positioner_id: CopyValue::new(positioner_id),
        positioner_in_page: Signal::new(false),
        popup_in_page: Signal::new(false),
        start_dismiss_id: CopyValue::new(start_dismiss_id),
        end_dismiss_id: CopyValue::new(end_dismiss_id),
        items: Signal::new(Vec::new()),
        item_values: Signal::new(Vec::new()),
        item_changes: Signal::new(0),
        chips: Signal::new(Vec::new()),
        active: Signal::new(None),
        pressed_item: CopyValue::new(None),
        side: Signal::new(None),
        field,
    });
    follow_props(combobox, &control_id, items, is_disabled);
    follow_controlled(combobox, open, value);
    follow_input(combobox, given_input);
    let mut controlled_open = combobox.controlled_open;
    controlled_open.set(open.is_some());
    let mut on_open = combobox.on_open_change;
    on_open.set(on_open_change);
    let mut on_value = combobox.on_value_change;
    on_value.set(on_value_change);
    let mut on_input = combobox.on_input_value_change;
    on_input.set(on_input_value_change);
    let settings = ListOptions {
        loops: loop_focus,
        allows_escape: loop_focus,
        virtual_focus: true,
        ..ListOptions::default()
    };
    let options = navigation_options(combobox, settings, highlight_item_on_hover);
    let navigation = use_list_navigation(options);
    follow_combobox(combobox);
    let context = ComboboxContext {
        combobox,
        navigation,
    };
    use_context_provider(move || context);
    rsx! {
        {children}
        {hidden_input(combobox, name)}
    }
}

fn follow_props(combobox: Combobox, control_id: &str, items: Vec<ItemLabel>, is_disabled: bool) {
    let current_id = combobox.id.peek().clone();
    let id_changed = current_id != control_id;
    if id_changed {
        let mut id = combobox.id;
        id.set(control_id.to_string());
    }
    let labels_changed = *combobox.labels.peek() != items;
    if labels_changed {
        let mut labels = combobox.labels;
        labels.set(items);
    }
    let disabled_changed = *combobox.disabled.peek() != is_disabled;
    if disabled_changed {
        let mut disabled = combobox.disabled;
        disabled.set(is_disabled);
    }
}

fn follow_controlled(combobox: Combobox, open: Option<bool>, value: Option<Vec<String>>) {
    let mut controlled_values = combobox.controlled_values;
    controlled_values.set(value.is_some());
    // Effects run once the page has the render, and never on the server.
    let follow_open = use_reactive((&open,), move |(given,)| {
        let Some(given) = given else {
            return;
        };
        let current = *combobox.open.peek();
        if current == given {
            return;
        }
        let mut held = combobox.open;
        held.set(given);
    });
    use_effect(follow_open);
    let follow_value = use_reactive((&value,), move |(given,)| {
        let Some(given) = given else {
            return;
        };
        let current = combobox.values.peek().clone();
        if current == given {
            return;
        }
        let mut held = combobox.values;
        held.set(given);
    });
    use_effect(follow_value);
}

/// Puts the caller's text in the input whenever it changes, while the
/// caller holds it.
fn follow_input(combobox: Combobox, given_input: Option<String>) {
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&given_input,), move |(given,)| {
        let Some(given) = given else {
            return;
        };
        let current = combobox.input_value.peek().clone();
        if current == given {
            return;
        }
        let mut held = combobox.input_value;
        held.set(given);
    });
    use_effect(follow);
}

/// The input's first text: the label of a single chosen value.
fn starting_label(items: &[ItemLabel], values: &[String], multiple: bool) -> String {
    if multiple {
        return String::new();
    }
    let Some(value) = values.first() else {
        return String::new();
    };
    let found = items.iter().find(|item| &item.value == value);
    found.map_or_else(|| value.clone(), |item| item.label.clone())
}

/// The query the list filters by: the text, or the query kept while the
/// list closes.
fn query_of(is_open: bool, closing: Option<String>, text: &str) -> String {
    let keeps_closing = !is_open && closing.is_some();
    if keeps_closing {
        return closing.unwrap_or_default();
    }
    text.trim().to_string()
}

/// The label of a single chosen value, which keeps every item until the
/// user types.
fn single_label_of(
    items: &[ItemLabel],
    chosen: &[String],
    multiple: bool,
    query_changed: bool,
) -> Option<String> {
    let reads_label = !multiple && !query_changed;
    if !reads_label {
        return None;
    }
    let value = chosen.first()?;
    let item = items.iter().find(|item| &item.value == value)?;
    Some(item.label.clone())
}

fn filter_items(items: &[ItemLabel], query: &str, selected: Option<&str>) -> Vec<ItemLabel> {
    let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();
    let kept = filter_with_page_collator(&labels, query, selected);
    let mut filtered = Vec::with_capacity(kept.len());
    for index in kept {
        filtered.push(items[index].clone());
    }
    filtered
}

#[cfg(target_arch = "wasm32")]
fn filter_with_page_collator(labels: &[&str], query: &str, selected: Option<&str>) -> Vec<usize> {
    let Some(equal) = page_equal() else {
        return filter_indices(labels, query, selected, base_equal);
    };
    filter_indices(labels, query, selected, equal)
}

#[cfg(not(target_arch = "wasm32"))]
fn filter_with_page_collator(labels: &[&str], query: &str, selected: Option<&str>) -> Vec<usize> {
    filter_indices(labels, query, selected, base_equal)
}

/// Compares two texts as the page's `Intl.Collator` does with base
/// sensitivity and punctuation ignored, Base UI's default filter.
#[cfg(target_arch = "wasm32")]
fn page_equal() -> Option<impl Fn(&str, &str) -> bool> {
    let options = js_sys::Object::new();
    let sensitivity = js_sys::Reflect::set(&options, &"sensitivity".into(), &"base".into());
    let punctuation = js_sys::Reflect::set(&options, &"ignorePunctuation".into(), &true.into());
    let is_set = sensitivity.is_ok() && punctuation.is_ok();
    if !is_set {
        return None;
    }
    let collator = js_sys::Intl::Collator::new(&js_sys::Array::new(), &options);
    let compare = collator.compare();
    let equal = move |left: &str, right: &str| {
        let left = js_sys::JsString::from(left);
        let right = js_sys::JsString::from(right);
        let order = compare.call2(&collator, &left, &right);
        let order = order.ok().and_then(|order| order.as_f64());
        order == Some(0.0)
    };
    Some(equal)
}

fn navigation_options(
    combobox: Combobox,
    mut settings: ListOptions,
    highlights_on_hover: bool,
) -> ListNavigationOptions {
    let on_navigate = use_callback(move |index: Option<usize>| {
        let is_open = combobox.is_open_now();
        let ending = combobox.transition.ending_style().is_some();
        // The highlight stays while the list closes.
        let keeps = !is_open || ending;
        if keeps {
            return;
        }
        combobox.highlight(index);
    });
    let on_open = use_callback(move |()| {
        combobox.set_open(
            true,
            OpenChangeReason::ListNavigation,
            key_interaction(),
            false,
        );
    });
    let on_close = use_callback(move |close: ListClose| {
        let reason = list_close_reason(close);
        combobox.set_open(false, reason, key_interaction(), false);
    });
    let changed = (combobox.query_changed)();
    if changed {
        settings.opening_highlight = OpeningHighlight::Never;
    }
    // An input in the popup leaves the trigger as the list's reference, so
    // Home and End move the highlight, as Base UI's
    // `typeableComboboxReference`.
    let inside_popup = (combobox.input_inside_popup)();
    settings.typeable_trigger = !inside_popup;
    let items = list_items(combobox);
    ListNavigationOptions {
        open: combobox.is_open(),
        mounted: (combobox.popup_in_page)(),
        popup_id: None,
        trigger_id: (combobox.input_id)(),
        item_attribute: ITEM_ATTRIBUTE,
        items,
        active: (combobox.active)(),
        selected: combobox.selected_index(),
        settings,
        highlights_on_hover,
        resets_on_pointer_leave: true,
        disabled: (combobox.disabled)(),
        ..ListNavigationOptions::new(on_navigate, on_open, on_close)
    }
}

fn list_items(combobox: Combobox) -> Vec<ListItem> {
    let items = combobox.items.read();
    let mut list = Vec::with_capacity(items.len());
    for item in items.iter() {
        let entry = ListItem {
            mark: item.mark.clone(),
            hidden: item.hidden,
            disabled: item.disabled,
        };
        list.push(entry);
    }
    list
}

fn list_close_reason(close: ListClose) -> OpenChangeReason {
    match close {
        ListClose::Navigation => OpenChangeReason::ListNavigation,
        ListClose::FocusOut => OpenChangeReason::FocusOut,
    }
}

fn follow_combobox(combobox: Combobox) {
    let is_open = combobox.is_open();
    let is_disabled = (combobox.disabled)();
    let listens = is_open && !is_disabled;
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        let close_event = dismissal.event.close_event();
        let interaction = close_interaction(close_event, None);
        combobox.set_open(false, dismissal.reason, interaction, false);
    });
    let positioner_in_page = (combobox.positioner_in_page)();
    let popup_id = positioner_in_page.then(|| combobox.positioner_id.cloned());
    let events = OutsidePressEvents {
        mouse: PressMode::Sloppy,
        touch: PressMode::Intentional,
    };
    use_dismiss(DismissOptions {
        open: listens,
        popup_id,
        trigger_ids: combobox.part_ids(),
        outside_press_events: events,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    // The trap lives with the root, so it still reads how the list closed
    // once the popup has left the page and gives the focus back.
    let inside_popup = (combobox.input_inside_popup)();
    use_focus_trap(popup::trap_options(combobox, inside_popup));
    follow_field(combobox);
    // A closed list forgets what opened it. Effects run once the page has
    // the render, and never on the server.
    let forget = use_reactive((&is_open,), move |(is_open,)| {
        if is_open {
            return;
        }
        let mut open_method = combobox.open_method;
        open_method.set(None);
    });
    use_effect(forget);
    // A list out of the page forgets its highlight and its query, and the
    // input shows what the value says, as Base UI's
    // `handleUnmountCleanup`.
    let is_mounted = combobox.is_mounted();
    let mut was_mounted = use_hook(|| CopyValue::new(false));
    let leave = use_reactive((&is_mounted,), move |(is_mounted,)| {
        let had_mounted = was_mounted.cloned();
        was_mounted.set(is_mounted);
        let left = had_mounted && !is_mounted;
        if left {
            leave_page(combobox);
        }
    });
    use_effect(leave);
    // The items are read from the page each time one joins or leaves, and
    // as the list opens or closes.
    use_effect(move || {
        let _changes = (combobox.item_changes)();
        let _open = (combobox.open)();
        let _mounted = combobox.transition.is_mounted();
        let _filtered = (combobox.filtered)();
        combobox.read_items();
    });
}

fn leave_page(combobox: Combobox) {
    let mut query_changed = combobox.query_changed;
    query_changed.set(false);
    let mut close_query = combobox.close_query;
    close_query.set(None);
    combobox.highlight(None);
    let text = combobox.input_value.peek().clone();
    let selected_label = combobox.selected_label();
    let inside_popup = *combobox.input_inside_popup.peek();
    let closed = ClosedInput {
        multiple: combobox.multiple,
        inside_popup,
        text: &text,
        selected_label: &selected_label,
    };
    let Some(next) = input_after_close(closed) else {
        return;
    };
    combobox.set_input(next, false);
}

fn follow_field(combobox: Combobox) {
    let values = (combobox.values)();
    let follow = use_reactive((&values,), move |(values,)| {
        let Some(field) = combobox.field else {
            return;
        };
        let is_filled = !values.is_empty();
        field.set_filled(is_filled);
    });
    use_effect(follow);
    let mut previous = use_hook(|| CopyValue::new(None::<Vec<String>>));
    let change = use_reactive((&values,), move |(values,)| {
        let Some(field) = combobox.field else {
            return;
        };
        let last = previous.cloned();
        previous.set(Some(values.clone()));
        let Some(last) = last else {
            return;
        };
        if last == values {
            return;
        }
        let text = values.join(",");
        let is_dirty = field.is_dirty_value(&text);
        field.set_dirty(is_dirty);
        field.change(text);
    });
    use_effect(change);
}

/// Base UI's `Combobox.Value`: the labels of the chosen values, the
/// placeholder while none is chosen, or what `render` draws from the
/// values.
#[component]
pub fn ComboboxValue(
    #[props(into)] placeholder: Option<String>,
    render: Option<Callback<Vec<String>, Element>>,
) -> Element {
    let combobox = use_combobox().combobox;
    let values = (combobox.values)();
    if let Some(render) = render {
        return render.call(values);
    }
    let has_value = !values.is_empty();
    let shows_placeholder = !has_value && placeholder.is_some();
    if shows_placeholder {
        let shown = placeholder.unwrap_or_default();
        return rsx! { {shown} };
    }
    let _labels = combobox.labels.read();
    let mut labels = Vec::with_capacity(values.len());
    for value in &values {
        labels.push(combobox.label_of(value));
    }
    let joined = labels.join(", ");
    rsx! { {joined} }
}

/// The part a focus on the hidden input goes to.
fn focus_target_of(combobox: Combobox) -> Option<String> {
    let inside_popup = *combobox.input_inside_popup.peek();
    if inside_popup {
        return combobox.trigger_id.peek().clone();
    }
    combobox.input_id.peek().clone()
}

fn hidden_input(combobox: Combobox, name: Option<String>) -> Element {
    let multiple = combobox.multiple;
    let field_name = name.clone().filter(|_| !multiple);
    let is_named = field_name.is_some();
    let root_id = (combobox.id)();
    let id = (!is_named).then(|| format!("{root_id}{HIDDEN_INPUT_SUFFIX}"));
    let style = crate::checkable::hidden_input_style(is_named);
    let values = (combobox.values)();
    let first = values.first().cloned().unwrap_or_default();
    let mut value = String::new();
    if !multiple {
        value = first;
    }
    let has_values = !values.is_empty();
    let has_several = multiple && has_values;
    let required = combobox.required && !has_several;
    let is_disabled = (combobox.disabled)();
    let aria_invalid = shows_invalid(combobox.field, is_disabled).then_some(TRUE);
    let focus = move |_event: FocusEvent| {
        let target = focus_target_of(combobox);
        let Some(target) = target else {
            return;
        };
        let script = document::eval(FOCUS_ID);
        let _ = script.send(target);
    };
    let mounted_id = id.clone();
    let starting_value = value.clone();
    let mounted = move |_event: MountedEvent| {
        let Some(field) = combobox.field else {
            return;
        };
        let Some(control_id) = mounted_id.clone() else {
            return;
        };
        field.register_control(control_id, starting_value.clone());
    };
    use_drop(move || {
        if let Some(field) = combobox.field {
            field.forget_control();
        }
    });
    let shared_name = name.filter(|_| multiple);
    let mut named_values = Vec::new();
    if shared_name.is_some() {
        named_values = values;
    }
    rsx! {
        input {
            id,
            name: field_name,
            value,
            disabled: is_disabled,
            required,
            readonly: combobox.read_only,
            style,
            tabindex: -1,
            "aria-hidden": TRUE,
            "aria-invalid": aria_invalid,
            onmounted: mounted,
            onfocus: focus,
        }
        for value in named_values {
            input { r#type: "hidden", name: shared_name.clone(), value }
        }
    }
}

fn shows_invalid(field: Option<FieldContext>, is_disabled: bool) -> bool {
    let Some(field) = field else {
        return false;
    };
    let state = field.state();
    let is_invalid = state.valid == Some(false);
    is_invalid && !is_disabled
}
