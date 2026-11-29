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

// The parts land module by module: this goes once the last one is in.
#![allow(dead_code, unused_imports)]

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::combobox::{
    ClosedInput, base_equal, filter_indices, input_after_close, toggled, without_index,
};
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::list_navigation::{ListClose, ListOptions, OpeningHighlight};
use ndekoui_core::popup::{CloseEvent, InteractionType, OpenChangeReason, close_interaction};

pub use ndekoui_core::select::ItemLabel;

use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::field::FieldContext;
use crate::id::use_id;
use crate::labelable::use_labelable_id;
use crate::list_navigation::{
    ListItem, ListNavigation, ListNavigationOptions, use_list_navigation,
};
use crate::motion::{TransitionPresence, use_transition_status};
use crate::position::{Anchor, use_anchor};
use crate::select::{PageItem, read_page_items};

pub use crate::menu::{MenuGroup as ComboboxGroup, MenuGroupLabel as ComboboxGroupLabel};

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
            let mut closed_with = self.closed_with;
            closed_with.set(interaction);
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
