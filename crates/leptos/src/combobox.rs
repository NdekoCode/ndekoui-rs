//! Base UI 1.9.0's Combobox for Leptos: an input that filters a list of
//! items, with a root that holds the value, the text and the open state,
//! the parts around the input (a group, a trigger, a clear button, chips),
//! a portal, a positioner, a popup with its list, and the list's items,
//! drawn with Base UI's attributes.
//!
//! ```ignore
//! view! {
//!     <ComboboxRoot items=projects>
//!         <ComboboxInput placeholder="Search projects"/>
//!         <ComboboxPortal>
//!             <ComboboxPositioner side_offset=6.0>
//!                 <ComboboxPopup>
//!                     <ComboboxEmpty>"No project matches."</ComboboxEmpty>
//!                     <ComboboxList each=Callback::new(|item: ItemLabel| {
//!                         view! { <ComboboxItem value=item.value>{item.label}</ComboboxItem> }
//!                             .into_any()
//!                     })/>
//!                 </ComboboxPopup>
//!             </ComboboxPositioner>
//!         </ComboboxPortal>
//!     </ComboboxRoot>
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

use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::combobox::{
    ClosedInput, base_equal, filter_indices, input_after_close, toggled, without_index,
};
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::list_navigation::{ListClose, ListOptions, OpeningHighlight};
use ndekoui_core::popup::{InteractionType, OpenChangeReason};
use web_sys::{Element, Event, HtmlElement, HtmlInputElement};

pub use ndekoui_core::select::ItemLabel;

use crate::checkable::hidden_input_style;
use crate::dialog::closing_interaction;
use crate::dismiss::{DismissOptions, use_dismiss};
use crate::field::FieldContext;
use crate::labelable::use_labelable_id;
use crate::list_navigation::{ListNavigation, ListNavigationOptions, use_list_navigation};
use crate::menu::{holds, page_order};
use crate::motion::{TransitionPresence, use_transition_status};

pub use crate::menu::{MenuGroup as ComboboxGroup, MenuGroupLabel as ComboboxGroupLabel};

const TRUE: &str = "true";
const LIST_SUFFIX: &str = "-list";
const POPUP_SUFFIX: &str = "-popup";
const HIDDEN_INPUT_SUFFIX: &str = "-hidden-input";

/// An element a part loads into the combobox's state.
type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

/// An element the combobox keeps in page order: an item or a chip.
#[derive(Clone)]
struct Entry {
    number: u64,
    element: Element,
    value: String,
}

/// The combobox's state, which its parts read and change.
#[derive(Clone, Copy)]
struct Combobox {
    /// Whether the list is open.
    open: Signal<bool>,
    /// The open state the combobox keeps when the caller does not control
    /// it.
    own_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    /// The chosen values: one at most unless `multiple`.
    values: Signal<Vec<String>>,
    /// The values the combobox keeps when the caller does not control them.
    own_values: RwSignal<Vec<String>>,
    on_value_change: Option<Callback<Vec<String>>>,
    multiple: bool,
    /// Every item, with its label.
    items: Signal<Vec<ItemLabel>>,
    /// The items the query keeps.
    filtered: Memo<Vec<ItemLabel>>,
    /// The text in the input.
    input_value: RwSignal<String>,
    on_input_value_change: Option<Callback<String>>,
    /// The query the list keeps while it closes, Base UI's `closeQuery`.
    close_query: RwSignal<Option<String>>,
    /// Whether the user typed since the list opened, which stops a single
    /// value's label from keeping every item.
    query_changed: RwSignal<bool>,
    /// Whether the input is drawn inside the popup: a trigger drawn like a
    /// select's then opens the list.
    input_inside_popup: RwSignal<bool>,
    modal: bool,
    disabled: Signal<bool>,
    read_only: bool,
    required: bool,
    transition: TransitionPresence,
    /// What opened the list.
    open_method: RwSignal<Option<InteractionType>>,
    /// What closed the list.
    closed_with: RwSignal<Option<InteractionType>>,
    /// The root's id: the input outside the popup, or the trigger, takes
    /// it, and the other ids follow it.
    id: Signal<String>,
    trigger: ElementSignal,
    input: ElementSignal,
    input_group: ElementSignal,
    chips_container: ElementSignal,
    clear: ElementSignal,
    positioner: ElementSignal,
    popup: ElementSignal,
    list: ElementSignal,
    /// The hidden dismiss buttons before the input and after the popup.
    start_dismiss: ElementSignal,
    end_dismiss: ElementSignal,
    items_drawn: RwSignal<Vec<Entry>, LocalStorage>,
    item_elements: Signal<Vec<Element>, LocalStorage>,
    chips: RwSignal<Vec<Entry>, LocalStorage>,
    /// The highlighted item, by its place among the drawn items.
    active: RwSignal<Option<usize>>,
    /// The first drawn item that holds a chosen value.
    selected: Memo<Option<usize>>,
    /// The item a press started on, so its release does not pick it twice.
    pressed_item: StoredValue<Option<Element>, LocalStorage>,
    /// The side of the anchor the popup went on, while it is placed.
    side: RwSignal<Option<&'static str>>,
    field: Option<FieldContext>,
}

impl Combobox {
    /// Opens or closes the list, as Base UI's `AriaCombobox` sets its
    /// state. `typed` tells an opening that comes from typing.
    fn set_open(self, open: bool, reason: OpenChangeReason, event: Option<Event>, typed: bool) {
        let Some(current) = self.open.try_get_untracked() else {
            return;
        };
        if current == open {
            return;
        }
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(open);
        }
        let interaction = closing_interaction(event.as_ref());
        let was_closing = self.close_query.get_untracked().is_some();
        let reopens = open && was_closing;
        if reopens {
            self.reopen(typed);
        }
        let closes_after_typing = !open && self.query_changed.get_untracked();
        if closes_after_typing {
            self.keep_query_while_closing();
        }
        if open {
            self.open_method.set(interaction);
        } else {
            self.closed_with.set(interaction);
        }
        self.own_open.set(open);
        let leaves =
            reason == OpenChangeReason::FocusOut || reason == OpenChangeReason::OutsidePress;
        let inside_popup = self.input_inside_popup.get_untracked();
        let leaves_field = !open && leaves && inside_popup;
        if leaves_field {
            self.blur_field();
        }
    }

    /// The list opens again while it closes, as Base UI's
    /// `handleInterruptedReopen`.
    fn reopen(self, typed: bool) {
        let text = self.input_value.get_untracked();
        let close_query = self.close_query.get_untracked().unwrap_or_default();
        let inside_popup = self.input_inside_popup.get_untracked();
        let has_text = !text.is_empty();
        let names_query = text.trim() == close_query;
        let names_label = text == self.selected_label();
        let names_closing = names_query || names_label;
        let clears = !typed && inside_popup && has_text && names_closing;
        let is_single_label = !self.multiple && !inside_popup && names_label;
        let forgets = clears || !has_text || is_single_label;
        if !typed && forgets {
            self.query_changed.set(false);
        }
        self.close_query.set(None);
        if clears {
            self.set_input(String::new(), false);
        }
    }

    /// The list keeps its query while it closes after the user typed.
    fn keep_query_while_closing(self) {
        let text = self.input_value.get_untracked();
        let query = text.trim().to_string();
        let is_empty = query.is_empty();
        self.close_query.set(Some(query));
        if !self.multiple {
            if is_empty {
                self.query_changed.set(false);
            }
            return;
        }
        let inside_popup = self.input_inside_popup.get_untracked();
        if inside_popup {
            self.highlight(None);
            return;
        }
        self.set_input(String::new(), false);
    }

    /// Takes `text` into the input. `typed` tells text the user typed,
    /// which lets the query filter a single value's list.
    fn set_input(self, text: String, typed: bool) {
        let current = self.input_value.get_untracked();
        if typed {
            let is_open = self.open.get_untracked();
            let was_closing = self.close_query.get_untracked().is_some();
            if is_open && was_closing {
                self.close_query.set(None);
            }
            let has_query = !text.trim().is_empty();
            if has_query {
                self.query_changed.set(true);
            }
            self.scroll_list_to_top();
        }
        if current == text {
            return;
        }
        if let Some(on_input_value_change) = self.on_input_value_change {
            on_input_value_change.run(text.clone());
        }
        self.input_value.set(text);
    }

    /// A new query shows the list from its top, as Base UI scrolls the
    /// list's scrolling ancestor inside the popup.
    fn scroll_list_to_top(self) {
        let Some(popup) = self.popup.get_untracked() else {
            return;
        };
        let Some(list) = self.list.get_untracked() else {
            return;
        };
        let mut current = Some(list);
        while let Some(element) = current {
            let is_inside = popup.contains(Some(element.as_ref()));
            if !is_inside {
                return;
            }
            let scrolls = element.scroll_height() > element.client_height();
            if scrolls {
                element.set_scroll_top(0);
                return;
            }
            current = element.parent_element();
        }
    }

    /// Chooses `values`, as Base UI's `setSelectedValue`: the input of a
    /// combobox with one value outside the popup shows its label.
    fn set_values(self, values: Vec<String>) {
        let current = self.values.get_untracked();
        if current == values {
            return;
        }
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.run(values.clone());
        }
        self.own_values.set(values);
        let inside_popup = self.input_inside_popup.get_untracked();
        let fills_input = !self.multiple && !inside_popup;
        if fills_input {
            let label = self.selected_label();
            self.set_input(label, false);
        }
    }

    /// A press on the item that holds `value`, as Base UI's
    /// `handleSelection`.
    fn pick(self, value: String, event: Option<Event>) {
        if !self.multiple {
            self.set_values(vec![value]);
            self.set_open(false, OpenChangeReason::ItemPress, event, false);
            return;
        }
        let current = self.values.get_untracked();
        let next = toggled(&current, &value);
        self.set_values(next);
        let was_filtering = self.input_text_trimmed_is_set();
        if !was_filtering {
            return;
        }
        let inside_popup = self.input_inside_popup.get_untracked();
        if inside_popup {
            self.set_input(String::new(), false);
            return;
        }
        self.set_open(false, OpenChangeReason::ItemPress, event, false);
    }

    /// Whether the input holds text beyond spaces.
    fn input_text_trimmed_is_set(self) -> bool {
        let Some(input) = self.input_element() else {
            return false;
        };
        let text = input.value();
        !text.trim().is_empty()
    }

    /// Takes the value at `index` out, as a chip's removal.
    fn remove_value_at(self, index: usize) {
        let current = self.values.get_untracked();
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
        let found = self.items.with_untracked(|items| {
            let item = items.iter().find(|item| item.value == value)?;
            Some(item.label.clone())
        });
        found.unwrap_or_else(|| value.to_string())
    }

    /// The label of the chosen value of a combobox with one value, or an
    /// empty text.
    fn selected_label(self) -> String {
        if self.multiple {
            return String::new();
        }
        let values = self.values.get_untracked();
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
        let values = self.values.get_untracked();
        let joined = values.join(",");
        field.commit(joined);
    }

    /// Adds an item, or takes its new element or value, and keeps the page
    /// order.
    fn join_item(self, entry: Entry) {
        join_entry(self.items_drawn, entry);
    }

    fn leave_item(self, number: u64) {
        leave_entry(self.items_drawn, number);
    }

    /// The place of an item among the drawn items.
    fn index_of(self, number: u64) -> Option<usize> {
        self.items_drawn
            .with(|entries| entries.iter().position(|entry| entry.number == number))
    }

    /// Highlights the item at `index`, unless it is highlighted already.
    fn highlight(self, index: Option<usize>) {
        let current = self.active.get_untracked();
        if current == index {
            return;
        }
        self.active.set(index);
    }

    /// Presses the highlighted item, as Base UI's `clickHighlightedItem`.
    fn press_active(self) {
        let Some(index) = self.active.get_untracked() else {
            return;
        };
        let element = self.items_drawn.with_untracked(|entries| {
            let entry = entries.get(index)?;
            Some(entry.element.clone())
        });
        let Some(element) = element else {
            return;
        };
        let Some(element) = element.dyn_ref::<HtmlElement>() else {
            return;
        };
        element.click();
    }

    /// The input's element, when it is in the page.
    fn input_element(self) -> Option<HtmlInputElement> {
        let input = self.input.get_untracked()?;
        input.dyn_into::<HtmlInputElement>().ok()
    }

    /// Moves the focus to the input.
    fn focus_input(self) {
        let Some(input) = self.input_element() else {
            return;
        };
        let _ = input.focus();
    }

    /// Whether `element` belongs to the parts around the input, which a
    /// press does not count as outside the popup.
    fn holds_part(self, element: &Element) -> bool {
        let trigger = self.trigger.get_untracked();
        let clear = self.clear.get_untracked();
        let chips = self.chips_container.get_untracked();
        let group = self.input_group.get_untracked();
        let input = self.input.get_untracked();
        let in_trigger = holds(trigger.as_ref(), element);
        let in_clear = holds(clear.as_ref(), element);
        let in_chips = holds(chips.as_ref(), element);
        let in_group = holds(group.as_ref(), element);
        let in_input = holds(input.as_ref(), element);
        in_trigger || in_clear || in_chips || in_group || in_input
    }

    /// Whether the popup is in the page.
    fn is_mounted(self) -> bool {
        self.transition.is_mounted()
    }

    /// The id of the list.
    fn list_id(self) -> String {
        let id = self.id.get();
        format!("{id}{LIST_SUFFIX}")
    }

    /// The id of a popup that holds the input, Base UI's
    /// `getComboboxPopupId`.
    fn popup_id(self) -> String {
        let id = self.id.get();
        format!("{id}{POPUP_SUFFIX}")
    }

    /// The id of the item at `index`, Base UI's `${id}-${index}`.
    fn item_id(self, index: usize) -> String {
        let id = self.id.get();
        format!("{id}-{index}")
    }

    /// Whether a value is chosen.
    fn has_value(self) -> bool {
        self.values.with(|values| !values.is_empty())
    }

    /// Whether the query keeps no item.
    fn is_list_empty(self) -> bool {
        self.filtered.with(Vec::is_empty)
    }
}

/// Adds `entry` to `entries`, or takes its new element or value, and keeps
/// the page order.
fn join_entry(entries: RwSignal<Vec<Entry>, LocalStorage>, entry: Entry) {
    entries.update(|held| {
        held.retain(|kept| kept.number != entry.number);
        held.push(entry);
        held.sort_by(|first, second| page_order(&first.element, &second.element));
    });
}

fn leave_entry(entries: RwSignal<Vec<Entry>, LocalStorage>, number: u64) {
    entries.try_update(|held| {
        held.retain(|kept| kept.number != number);
    });
}

/// What the parts of a combobox share.
#[derive(Clone, Copy)]
struct ComboboxContext {
    combobox: Combobox,
    navigation: ListNavigation,
}

/// The combobox of the part, which must be drawn inside a root.
fn use_combobox() -> ComboboxContext {
    let context = use_context::<ComboboxContext>();
    context.expect("a combobox part is drawn inside ComboboxRoot")
}

/// The items the query keeps, for a list drawn from them, as Base UI's
/// `Combobox.Collection`. Call it inside `ComboboxRoot`.
pub fn use_combobox_items() -> Signal<Vec<ItemLabel>> {
    let combobox = use_combobox().combobox;
    combobox.filtered.into()
}
