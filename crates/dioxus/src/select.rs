//! Base UI 1.9.0's Select for Dioxus: a root that holds the value and the
//! open state, a trigger that shows the value, a portal, a positioner, a
//! popup with its list, and the list's items, drawn with Base UI's
//! attributes.
//!
//! ```ignore
//! rsx! {
//!     SelectRoot { items: priorities, default_value: "medium",
//!         SelectTrigger {
//!             SelectValue { placeholder: "Pick a priority" }
//!             SelectIcon { "▼" }
//!         }
//!         SelectPortal {
//!             SelectPositioner { side_offset: 6.0,
//!                 SelectPopup {
//!                     SelectList {
//!                         SelectItem { value: "medium",
//!                             SelectItemText { "Medium" }
//!                         }
//!                     }
//!                 }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! A press on the trigger opens the list on the selected item. The arrow
//! keys, Home, End and typed characters move the highlight, which the
//! focus follows; a press or Enter picks the item and closes the list.
//! Typing on the closed trigger picks the matching item at once. A modal
//! select locks the page's scroll and lays a transparent layer over the
//! page, the trigger left uncovered, so a press outside closes it.
//!
//! Scripts read the page, since Dioxus desktop and mobile run Rust outside
//! the webview: the items carry a `data-ndekoui-select-item` mark, by
//! which a script reads their order and their text, and focuses them.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::list_navigation::{ListClose, ListOptions};
use ndekoui_core::popup::{CloseEvent, InteractionType, OpenChangeReason, close_interaction};
use ndekoui_core::select::{
    ReleaseGate, SELECTED_DELAY_MS, ScrollArrows, close_reaches_focus_manager, has_selected_value,
};
use ndekoui_core::typeahead::RESET_MS;
use serde::Deserialize;

use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::field::FieldContext;
use crate::focus_trap::{FocusOnOpen, FocusTrapOptions, RestoreFocus, use_focus_trap};
use crate::id::use_id;
use crate::labelable::use_labelable_id;
use crate::list_navigation::{
    ListItem, ListNavigation, ListNavigationOptions, use_list_navigation,
};
use crate::motion::{TransitionPresence, use_transition_status};
use crate::position::{Anchor, use_anchor};
use crate::scroll_lock::use_scroll_lock;
use crate::time::{now_ms, wait_ms};
use crate::typeahead::{TypeaheadEntry, TypeaheadKeys, TypeaheadOptions, use_typeahead};

mod item;
mod popup;
mod trigger;

pub use crate::menu::{MenuGroup as SelectGroup, MenuGroupLabel as SelectGroupLabel};
pub(crate) use item::SelectedIndicator;
pub use item::{SelectItem, SelectItemIndicator, SelectItemText};
pub use ndekoui_core::select::ItemLabel;
pub use popup::{
    SelectList, SelectPopup, SelectPortal, SelectPositioner, SelectScrollDownArrow,
    SelectScrollUpArrow,
};
pub use trigger::{SelectIcon, SelectTrigger, SelectValue};

/// The attribute that holds an item's mark.
const ITEM_ATTRIBUTE: &str = "data-ndekoui-select-item";

const LIST_SUFFIX: &str = "-list";

/// Sends the items whose mark attribute starts with a prefix, in page
/// order: their marks, their text, and whether they show and are
/// disabled. Base UI's Select reads the disabled state from the attributes
/// alone, so typing on the closed trigger reaches the hidden items.
const READ_ITEMS: &str = r#"
const [attribute, prefix] = await dioxus.recv();
function isVisible(element) {
  if (!element.isConnected) {
    return false;
  }
  const style = getComputedStyle(element);
  const hidden = style.visibility === "hidden" || style.visibility === "collapse";
  if (hidden) {
    return false;
  }
  if (typeof element.checkVisibility === "function") {
    return element.checkVisibility();
  }
  return style.display !== "none" && style.display !== "contents";
}
const items = document.querySelectorAll(`[${attribute}^="${prefix}"]`);
const facts = Array.from(items, (item) => {
  const ariaDisabled = item.getAttribute("aria-disabled") === "true";
  return {
    mark: item.getAttribute(attribute),
    label: item.textContent,
    hidden: !isVisible(item),
    disabled: ariaDisabled || item.hasAttribute("disabled"),
  };
});
dioxus.send(facts);
"#;

/// Focuses the trigger with its focus ring, as the hidden input hands its
/// focus on.
const FOCUS_TRIGGER: &str = r#"
const id = await dioxus.recv();
const trigger = document.getElementById(id);
if (trigger) {
  trigger.focus({ focusVisible: true });
}
"#;

/// The number of the next select, which its items' marks start with.
static NEXT_SELECT: AtomicU64 = AtomicU64::new(0);

/// An item of the list as the page shows it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub(crate) struct PageItem {
    /// The item's mark.
    pub(crate) mark: String,
    /// Its text.
    pub(crate) label: Option<String>,
    /// Whether the page hides it.
    pub(crate) hidden: bool,
    /// Whether it is disabled.
    pub(crate) disabled: bool,
}

/// Reads the items whose `attribute` starts with `prefix`, in page order.
pub(crate) async fn read_page_items(attribute: &str, prefix: String) -> Option<Vec<PageItem>> {
    let mut script = document::eval(READ_ITEMS);
    let _ = script.send((attribute, prefix));
    let read = script.recv::<Vec<PageItem>>().await;
    read.ok()
}

/// The value an item holds, by its mark.
#[derive(Clone, Debug, PartialEq)]
struct ItemValue {
    mark: String,
    value: String,
}

/// What an event that opens or closes the list says about itself.
#[derive(Clone, Copy, Debug, Default)]
struct EventFacts {
    /// The type of the event, as Floating UI's `openEvent` keeps it.
    kind: Option<&'static str>,
    /// What closed the list, when the event closes it.
    closed_with: Option<InteractionType>,
}

impl EventFacts {
    fn key() -> Self {
        Self {
            kind: Some("keydown"),
            closed_with: Some(InteractionType::Keyboard),
        }
    }

    fn focus_out() -> Self {
        Self {
            kind: Some("focusout"),
            closed_with: close_interaction(CloseEvent::Focus, None),
        }
    }

    /// A click, from the pointer `pointer_type`, or from a key when it is
    /// empty.
    fn click(kind: &'static str, pointer_type: &str) -> Self {
        let is_virtual = pointer_type.is_empty();
        let close_event = CloseEvent::Pointer {
            pointer_type,
            is_virtual,
        };
        Self {
            kind: Some(kind),
            closed_with: close_interaction(close_event, None),
        }
    }
}

/// The select's state, which its parts read and change.
#[derive(Clone, Copy)]
struct Select {
    /// The number the marks of the select's items start with.
    number: u64,
    open: Signal<bool>,
    /// Whether the caller controls the open state.
    controlled_open: CopyValue<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    value: Signal<Option<String>>,
    /// Whether the caller controls the value.
    controlled_value: CopyValue<bool>,
    on_value_change: CopyValue<Option<EventHandler<Option<String>>>>,
    /// The labels the trigger shows for the values.
    labels: Signal<Vec<ItemLabel>>,
    /// Draws the label of a value, for items whose labels are views.
    label_view: CopyValue<Option<Callback<String, Element>>>,
    modal: bool,
    disabled: Signal<bool>,
    read_only: bool,
    required: bool,
    transition: TransitionPresence,
    /// Whether the popup is in the page, hidden, while the trigger has the
    /// focus, so typing on the closed trigger finds the items: Base UI's
    /// `forceMount`.
    force_mount: Signal<bool>,
    open_method: Signal<Option<InteractionType>>,
    closed_with: Signal<Option<InteractionType>>,
    open_event: CopyValue<Option<&'static str>>,
    /// The select's id, which the hidden input and the list take theirs
    /// from, and the trigger unless it gives its own.
    id: Signal<String>,
    /// The trigger's id while it is in the page.
    shown_trigger_id: Signal<Option<String>>,
    /// The element the positioner anchors to: the trigger.
    anchor: Anchor,
    positioner_id: CopyValue<String>,
    positioner_in_page: Signal<bool>,
    popup_id: CopyValue<String>,
    popup_in_page: Signal<bool>,
    /// Whether the popup holds a `SelectList`.
    has_list: Signal<bool>,
    items: Signal<Vec<PageItem>>,
    values: Signal<Vec<ItemValue>>,
    /// The labels items were given for typing, by their marks, as Base
    /// UI's `label` prop of an item.
    given_labels: CopyValue<HashMap<String, String>>,
    item_changes: Signal<u64>,
    active: Signal<Option<usize>>,
    /// The item that keeps its tab stop after Tab or Shift+Tab took the
    /// focus out of the open list. Base UI's portal parks the tab stops
    /// as the focus leaves and gives them back on the next open, so the
    /// focus manager's first tab stop, and with it the highlight, can be
    /// this item. The first item focus of that open spends it.
    kept_tab_stop: Signal<Option<usize>>,
    typing: CopyValue<bool>,
    release: CopyValue<ReleaseGate>,
    /// When the list last opened, in milliseconds on the page's clock: a
    /// release reads it, as the gate's timer can resume late.
    opened_at: CopyValue<Option<f64>>,
    /// The pointer's last height on the screen during a drag, from which
    /// the drag's movement is measured.
    drag_screen_y: CopyValue<Option<f64>>,
    arrows: Signal<ScrollArrows>,
    arrow_count: Signal<u32>,
    /// The side of the trigger the popup went on, while it is placed.
    side: Signal<Option<&'static str>>,
    field: Option<FieldContext>,
}

impl Select {
    fn is_open(self) -> bool {
        (self.open)()
    }

    /// Whether the list has been open for `SELECTED_DELAY_MS`, read from
    /// the clock: the gate's timer resumes only once the page has run the
    /// popup's work, which in WebKit can come after a quick release.
    fn open_long_enough_now(self) -> bool {
        let Some(opened) = self.opened_at.cloned() else {
            return false;
        };
        let elapsed = now_ms() - opened;
        elapsed >= f64::from(SELECTED_DELAY_MS)
    }

    /// Dates the open from the press that made it, read when the press
    /// came in: the open itself waits for a frame, and WebKit can run that
    /// frame's work well after the press.
    fn date_open_from(self, pressed_at: f64) {
        let mut opened_at = self.opened_at;
        let is_opening = opened_at.peek().is_some();
        if !is_opening {
            return;
        }
        opened_at.set(Some(pressed_at));
    }

    fn is_open_now(self) -> bool {
        let open = self.open.try_peek().map(|open| *open);
        open.unwrap_or_default()
    }

    /// Opens or closes the list, as Base UI's `SelectRoot` sets its state.
    fn set_open(self, open: bool, reason: OpenChangeReason, facts: EventFacts) {
        let Ok(current) = self.open.try_peek().map(|open| *open) else {
            return;
        };
        if current == open {
            return;
        }
        let mut opened_at = self.opened_at;
        if open {
            opened_at.set(Some(now_ms()));
        } else {
            opened_at.set(None);
        }
        let handler = *self.on_open_change.peek();
        if let Some(handler) = handler {
            handler.call(open);
        }
        let open_event = facts.kind.filter(|_| open);
        let mut stored_event = self.open_event;
        stored_event.set(open_event);
        if !open {
            let reaches = close_reaches_focus_manager(reason);
            let recorded = facts.closed_with.filter(|_| reaches);
            let mut closed_with = self.closed_with;
            closed_with.set(recorded);
        }
        if !open {
            self.keep_tab_stop(reason);
        }
        let leaves =
            reason == OpenChangeReason::FocusOut || reason == OpenChangeReason::OutsidePress;
        let leaves_field = !open && leaves;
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

    /// Parks the highlighted item's tab stop as the focus leaves an
    /// element of the open popup, as Base UI's portal does on `focusout`.
    /// A `focusin` inside the popup right after drops it again: the focus
    /// only moved within.
    fn note_focus_leaving(self) {
        let is_open = self.is_open_now();
        if !is_open {
            return;
        }
        let active = *self.active.peek();
        let mut held = self.kept_tab_stop;
        held.set(active);
    }

    /// Keeps the highlighted item's tab stop when the focus leaves the
    /// open list, and drops it on any other close.
    fn keep_tab_stop(self, reason: OpenChangeReason) {
        let leaves_by_focus = reason == OpenChangeReason::FocusOut;
        let mut kept = None;
        if leaves_by_focus {
            let active = *self.active.peek();
            let parked = *self.kept_tab_stop.peek();
            kept = active.or(parked);
        }
        let mut held = self.kept_tab_stop;
        held.set(kept);
    }

    /// The item a new highlight lands on while the kept tab stop waits:
    /// the focus manager focuses the first tab stop in page order as the
    /// list opens, so the kept item wins over a later highlighted one and
    /// gives way to an earlier one, which it then stops competing with.
    fn first_tab_stop(self, index: Option<usize>) -> Option<usize> {
        let index = index?;
        let is_open = self.is_open_now();
        let kept = *self.kept_tab_stop.peek();
        let Some(kept) = kept.filter(|_| is_open) else {
            return Some(index);
        };
        let kept_comes_first = kept < index;
        if kept_comes_first {
            return Some(kept);
        }
        self.drop_tab_stop();
        Some(index)
    }

    /// Spends the kept tab stop once the focus comes into the open list.
    /// A focus that comes in while the list is closed, as the focus
    /// goes back after a close, leaves it for the next open.
    fn spend_tab_stop(self) {
        let is_open = self.is_open_now();
        if !is_open {
            return;
        }
        self.drop_tab_stop();
    }

    /// Whether a pointer opened the list, so the kept tab stop is one: a
    /// key open highlights its own item first, which then competes with
    /// the kept one in page order (see `first_tab_stop`).
    fn opened_by_pointer(self) -> bool {
        let method = (self.open_method)();
        let is_keyboard = method == Some(InteractionType::Keyboard);
        method.is_some() && !is_keyboard
    }

    /// Drops the kept tab stop.
    fn drop_tab_stop(self) {
        let has_kept = self.kept_tab_stop.peek().is_some();
        if has_kept {
            let mut held = self.kept_tab_stop;
            held.set(None);
        }
    }

    /// Picks `value`, as Base UI's `SelectRoot` sets its value.
    fn set_value(self, value: Option<String>) {
        let current = self.value.peek().clone();
        if current == value {
            return;
        }
        let handler = *self.on_value_change.peek();
        if let Some(handler) = handler {
            handler.call(value.clone());
        }
        let controlled = self.controlled_value.cloned();
        if controlled {
            return;
        }
        let mut held = self.value;
        held.set(value);
    }

    /// The field around the select learns that the focus left it.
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
        let value = self.value.peek().clone();
        field.commit(value.unwrap_or_default());
    }

    /// Whether the popup is in the page: open, closing, or hidden for the
    /// trigger's typing.
    fn is_drawn(self) -> bool {
        let is_mounted = self.transition.is_mounted();
        let is_forced = (self.force_mount)();
        is_mounted || is_forced
    }

    fn index_of(self, mark: &str) -> Option<usize> {
        let items = self.items.read();
        items.iter().position(|item| item.mark == mark)
    }

    fn index_of_now(self, mark: &str) -> Option<usize> {
        let items = self.items.peek();
        items.iter().position(|item| item.mark == mark)
    }

    /// The value of the item at `index`.
    fn value_at(self, index: usize) -> Option<String> {
        let items = self.items.peek();
        let mark = items.get(index)?.mark.clone();
        drop(items);
        let values = self.values.peek();
        let found = values.iter().find(|entry| entry.mark == mark)?;
        Some(found.value.clone())
    }

    /// Picks the item at `index` from the keyboard and closes the list, as
    /// a press on it would.
    fn commit_index(self, index: usize) {
        let items = self.items.peek();
        let is_item_disabled = items.get(index).is_some_and(|item| item.disabled);
        drop(items);
        let is_disabled = *self.disabled.peek();
        let locks = is_item_disabled || is_disabled || self.read_only;
        if locks {
            return;
        }
        let value = self.value_at(index);
        self.set_value(value);
        self.set_open(false, OpenChangeReason::ItemPress, EventFacts::key());
    }

    /// The item that holds the value, by its place among the items.
    fn selected_index(self) -> Option<usize> {
        let value = self.value.read().clone()?;
        let values = self.values.read();
        let found = values.iter().find(|entry| entry.value == value)?;
        let mark = found.mark.clone();
        drop(values);
        self.index_of(&mark)
    }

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

    fn item_mark(self, item: u64) -> String {
        let select = self.number;
        format!("{select}-{item}")
    }

    fn items_changed(self) {
        let mut changes = self.item_changes;
        let Ok(count) = changes.try_peek().map(|count| *count) else {
            return;
        };
        let _ = changes.try_write().map(|mut held| *held = count + 1);
    }

    /// Keeps the value the item of `mark` holds.
    fn join_value(self, mark: String, value: String) {
        let mut values = self.values;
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

    /// Gives the item `mark` the label typing matches, or takes it back.
    fn set_label(self, mark: &str, label: Option<String>) {
        let mut given_labels = self.given_labels;
        let Ok(mut held) = given_labels.try_write() else {
            return;
        };
        let Some(label) = label else {
            held.remove(mark);
            return;
        };
        held.insert(mark.to_string(), label);
    }

    fn leave_value(self, mark: &str) {
        let mut values = self.values;
        let Ok(mut held) = values.try_write() else {
            return;
        };
        held.retain(|entry| entry.mark != mark);
    }

    /// Reads the items from the page.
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

    /// The positioner's id once it is in the page, for the scripts.
    fn shown_positioner_id(self) -> Option<String> {
        let in_page = (self.positioner_in_page)();
        if !in_page {
            return None;
        }
        Some(self.positioner_id.cloned())
    }

    /// The popup's id once it is in the page, for the scripts.
    fn shown_popup_id(self) -> Option<String> {
        let in_page = (self.popup_in_page)();
        if !in_page {
            return None;
        }
        Some(self.popup_id.cloned())
    }

    /// The trigger's id once it is in the page, for the scripts.
    fn shown_trigger_id(self) -> Option<String> {
        (self.shown_trigger_id)()
    }

    /// The id of the list, Base UI's `${id}-list`.
    fn list_id(self) -> String {
        let id = (self.id)();
        format!("{id}{LIST_SUFFIX}")
    }

    /// The id of the element that scrolls: the list, or the popup.
    fn scroller_id(self) -> String {
        let has_list = *self.has_list.peek();
        if has_list {
            let id = self.id.peek().clone();
            return format!("{id}{LIST_SUFFIX}");
        }
        self.popup_id.cloned()
    }
}

/// What the parts of a select share.
#[derive(Clone, Copy)]
struct SelectContext {
    select: Select,
    navigation: ListNavigation,
    typeahead: TypeaheadKeys,
}

fn use_select() -> SelectContext {
    let context = try_use_context::<SelectContext>();
    context.expect("a select part is drawn inside SelectRoot")
}

/// Groups the parts of a select, as Base UI's `Select.Root`. It draws the
/// hidden `<input>` that carries the value in a form.
#[component]
pub fn SelectRoot(
    /// The trigger's id; inside a field, the field gives one.
    id: Option<String>,
    /// The selected value, for a select the caller controls.
    value: Option<Option<String>>,
    /// The value it starts with, for a select it controls itself.
    #[props(into)]
    default_value: Option<String>,
    /// Runs when the user picks a value.
    on_value_change: Option<EventHandler<Option<String>>>,
    /// Whether the list is open, for a select the caller controls.
    open: Option<bool>,
    /// Whether the list starts open, for a select it controls itself.
    #[props(default)]
    default_open: bool,
    /// Runs when the list opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// The labels the trigger shows for the values.
    #[props(default)]
    items: Vec<ItemLabel>,
    /// Draws the label the trigger shows for a value, for items whose
    /// labels are views rather than texts, as Base UI's `items` take any
    /// node.
    label_view: Option<Callback<String, Element>>,
    /// The name of the value in a form.
    name: Option<String>,
    /// Whether the select ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the user can browse the list but not change the value.
    #[props(default)]
    read_only: bool,
    /// Whether a form needs a value.
    #[props(default)]
    required: bool,
    /// Whether the open list locks the page's scroll and catches the
    /// presses outside it.
    #[props(default = true)]
    modal: bool,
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
    let initial_value = value.clone().unwrap_or_else(|| default_value.clone());
    let value_signal = use_signal(move || initial_value);
    let is_open = open_signal();
    let transition = use_transition_status(is_open);
    let anchor = use_anchor();
    let popup_id = use_id();
    let positioner_id = use_id();
    let select = use_hook(move || Select {
        number: NEXT_SELECT.fetch_add(1, Ordering::Relaxed),
        open: open_signal,
        controlled_open: CopyValue::new(false),
        on_open_change: CopyValue::new(None),
        value: value_signal,
        controlled_value: CopyValue::new(false),
        on_value_change: CopyValue::new(None),
        labels: Signal::new(Vec::new()),
        label_view: CopyValue::new(None),
        modal,
        disabled: Signal::new(is_disabled),
        read_only,
        required,
        transition,
        force_mount: Signal::new(false),
        open_method: Signal::new(None),
        closed_with: Signal::new(None),
        open_event: CopyValue::new(None),
        id: Signal::new(String::new()),
        shown_trigger_id: Signal::new(None),
        anchor,
        positioner_id: CopyValue::new(positioner_id),
        positioner_in_page: Signal::new(false),
        popup_id: CopyValue::new(popup_id),
        popup_in_page: Signal::new(false),
        has_list: Signal::new(false),
        items: Signal::new(Vec::new()),
        values: Signal::new(Vec::new()),
        given_labels: CopyValue::new(HashMap::new()),
        item_changes: Signal::new(0),
        active: Signal::new(None),
        kept_tab_stop: Signal::new(None),
        typing: CopyValue::new(false),
        release: CopyValue::new(ReleaseGate::default()),
        opened_at: CopyValue::new(None),
        drag_screen_y: CopyValue::new(None),
        arrows: Signal::new(ScrollArrows::default()),
        arrow_count: Signal::new(0),
        side: Signal::new(None),
        field,
    });
    follow_props(select, &control_id, items, is_disabled);
    follow_controlled(select, open, value);
    let mut controlled_open = select.controlled_open;
    controlled_open.set(open.is_some());
    let mut on_open = select.on_open_change;
    on_open.set(on_open_change);
    let mut on_value = select.on_value_change;
    on_value.set(on_value_change);
    let mut drawn_label = select.label_view;
    drawn_label.set(label_view);
    let navigation = use_list_navigation(navigation_options(select, highlight_item_on_hover));
    let typeahead = use_typeahead(typeahead_options(select));
    follow_select(select);
    let context = SelectContext {
        select,
        navigation,
        typeahead,
    };
    use_context_provider(move || context);
    rsx! {
        {children}
        {hidden_input(select, name)}
    }
}

/// Follows the props the caller may change at each render.
fn follow_props(select: Select, control_id: &str, items: Vec<ItemLabel>, is_disabled: bool) {
    let current_id = select.id.peek().clone();
    let id_changed = current_id != control_id;
    if id_changed {
        let mut id = select.id;
        id.set(control_id.to_string());
    }
    let labels_changed = *select.labels.peek() != items;
    if labels_changed {
        let mut labels = select.labels;
        labels.set(items);
    }
    let disabled_changed = *select.disabled.peek() != is_disabled;
    if disabled_changed {
        let mut disabled = select.disabled;
        disabled.set(is_disabled);
    }
}

/// Follows the open state and the value the caller controls.
fn follow_controlled(select: Select, open: Option<bool>, value: Option<Option<String>>) {
    let mut controlled_value = select.controlled_value;
    controlled_value.set(value.is_some());
    // Effects run once the page has the render, and never on the server.
    let follow_open = use_reactive((&open,), move |(given,)| {
        let Some(given) = given else {
            return;
        };
        let current = *select.open.peek();
        if current == given {
            return;
        }
        let mut held = select.open;
        held.set(given);
    });
    use_effect(follow_open);
    let follow_value = use_reactive((&value,), move |(given,)| {
        let Some(given) = given else {
            return;
        };
        let current = select.value.peek().clone();
        if current == given {
            return;
        }
        let mut held = select.value;
        held.set(given);
    });
    use_effect(follow_value);
}

/// The list navigation of a select's items, as Base UI's `SelectRoot`
/// sets up `useListNavigation`.
fn navigation_options(select: Select, highlights_on_hover: bool) -> ListNavigationOptions {
    let on_navigate = use_callback(move |index: Option<usize>| {
        let is_open = select.is_open_now();
        // The highlight stays while the list closes.
        let clears_closed = index.is_none() && !is_open;
        if clears_closed {
            return;
        }
        let index = select.first_tab_stop(index);
        select.highlight(index);
    });
    let on_open = use_callback(move |()| {
        select.set_open(true, OpenChangeReason::ListNavigation, EventFacts::key());
    });
    let on_close = use_callback(move |close: ListClose| {
        let reason = list_close_reason(close);
        select.set_open(false, reason, EventFacts::key());
    });
    let items = list_items(select);
    ListNavigationOptions {
        open: select.is_open(),
        mounted: (select.popup_in_page)(),
        popup_id: select.shown_popup_id(),
        trigger_id: select.shown_trigger_id(),
        item_attribute: ITEM_ATTRIBUTE,
        items,
        active: (select.active)(),
        selected: select.selected_index(),
        settings: ListOptions::default(),
        highlights_on_hover,
        resets_on_pointer_leave: true,
        disabled: (select.disabled)(),
        ..ListNavigationOptions::new(on_navigate, on_open, on_close)
    }
}

fn list_items(select: Select) -> Vec<ListItem> {
    let items = select.items.read();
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

/// The typeahead of a select's items, as Base UI's `SelectRoot` sets up
/// `useTypeahead`: on the open list it moves the highlight, on the closed
/// trigger it picks the item at once.
fn typeahead_options(select: Select) -> TypeaheadOptions {
    let on_match = use_callback(move |index: usize| {
        let is_open = select.is_open_now();
        if is_open {
            select.highlight(Some(index));
            return;
        }
        let value = select.value_at(index);
        select.set_value(value);
    });
    let on_typing = use_callback(move |typing: bool| {
        let mut held = select.typing;
        held.set(typing);
    });
    let items = typeahead_entries(select);
    let is_open = select.is_open();
    let is_disabled = (select.disabled)();
    // Typing on the closed trigger changes the value, which a read-only
    // select keeps.
    let locks_closed = !is_open && select.read_only;
    TypeaheadOptions {
        open: is_open,
        items,
        active: (select.active)(),
        selected: select.selected_index(),
        reset_ms: RESET_MS,
        disabled: is_disabled || locks_closed,
        on_match,
        on_typing: Some(on_typing),
    }
}

/// The items as the typeahead reads them: an item typing reaches is not
/// disabled, shown or not, as Base UI's `isElementDisabled` reads it.
fn typeahead_entries(select: Select) -> Vec<TypeaheadEntry> {
    let items = select.items.read();
    let given_labels = select.given_labels.read();
    let mut entries = Vec::with_capacity(items.len());
    for item in items.iter() {
        let given = given_labels.get(&item.mark).cloned();
        let label = given.or_else(|| item.label.clone());
        let entry = TypeaheadEntry {
            label,
            available: !item.disabled,
        };
        entries.push(entry);
    }
    entries
}

/// The dismissal, the focus, the scroll lock, the field and the state a
/// select keeps as it opens and closes.
fn follow_select(select: Select) {
    let is_open = select.is_open();
    let is_disabled = (select.disabled)();
    let listens = is_open && !is_disabled;
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        let close_event = dismissal.event.close_event();
        let closed_with = close_interaction(close_event, None);
        let facts = EventFacts {
            kind: None,
            closed_with,
        };
        select.set_open(false, dismissal.reason, facts);
    });
    let trigger_id = select.shown_trigger_id();
    let trigger_ids: Vec<String> = trigger_id.iter().cloned().collect();
    use_dismiss(DismissOptions {
        open: listens,
        popup_id: select.shown_positioner_id(),
        trigger_ids,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    let open_method = (select.open_method)();
    let is_touch_open = open_method == Some(InteractionType::Touch);
    let locks = is_open && select.modal && !is_touch_open;
    use_scroll_lock(locks);
    let on_focus_out = use_callback(move |()| {
        select.set_open(false, OpenChangeReason::FocusOut, EventFacts::focus_out());
    });
    use_focus_trap(FocusTrapOptions {
        open: is_open,
        mounted: select.transition.is_mounted(),
        popup_id: select.shown_popup_id(),
        trigger_id,
        opened_with: open_method,
        closed_with: (select.closed_with)(),
        initial_focus: FocusOnOpen::FirstTabbable,
        return_focus: true,
        restore_focus: RestoreFocus::Tabbable,
        close_on_focus_out: true,
        modal: false,
        on_focus_out: Some(on_focus_out),
        ..FocusTrapOptions::new()
    });
    follow_release_gate(select, is_open);
    follow_field(select);
    // A closed list forgets what opened it.
    let forget = use_reactive((&is_open,), move |(is_open,)| {
        if is_open {
            return;
        }
        let mut open_method = select.open_method;
        open_method.set(None);
    });
    use_effect(forget);
    // A list out of the page forgets its highlight and its arrows.
    let is_mounted = select.transition.is_mounted();
    let rest = use_reactive((&is_mounted,), move |(is_mounted,)| {
        if is_mounted {
            return;
        }
        select.highlight(None);
        let mut arrows = select.arrows;
        arrows.set(ScrollArrows::default());
    });
    use_effect(rest);
    // The items are read from the page each time one joins or leaves, and
    // as the list opens or closes: the popup drawn for the closed
    // trigger's typing hides them.
    use_effect(move || {
        let _changes = (select.item_changes)();
        let _open = (select.open)();
        let _mounted = select.transition.is_mounted();
        select.read_items();
    });
}

/// A release over an item picks it once the list has been open for a
/// moment, as Base UI's `SelectTrigger` arms its `selectionRef`.
fn follow_release_gate(select: Select, is_open: bool) {
    let mut runs = use_hook(|| CopyValue::new(0_u64));
    // Effects run once the page has the render, and never on the server.
    let arm = use_reactive((&is_open,), move |(is_open,)| {
        let run = runs.cloned() + 1;
        runs.set(run);
        let mut release = select.release;
        if !is_open {
            release.set(ReleaseGate::default());
            return;
        }
        spawn(async move {
            wait_ms(SELECTED_DELAY_MS.into()).await;
            let current = runs.try_peek().map(|count| *count);
            let is_current = current == Ok(run);
            if !is_current {
                return;
            }
            let _ = release.try_write().map(|mut gate| gate.open_long_enough());
        });
    });
    use_effect(arm);
}

/// The field around the select: it holds a value while one is picked, and
/// turns dirty and validates as the value changes.
fn follow_field(select: Select) {
    let value = (select.value)();
    let follow = use_reactive((&value,), move |(value,)| {
        let Some(field) = select.field else {
            return;
        };
        let is_filled = has_selected_value(value.as_deref());
        field.set_filled(is_filled);
    });
    use_effect(follow);
    let mut previous = use_hook(|| CopyValue::new(None::<Option<String>>));
    let change = use_reactive((&value,), move |(value,)| {
        let Some(field) = select.field else {
            return;
        };
        let last = previous.cloned();
        previous.set(Some(value.clone()));
        let Some(last) = last else {
            return;
        };
        if last == value {
            return;
        }
        let text = value.unwrap_or_default();
        let is_dirty = field.is_dirty_value(&text);
        field.set_dirty(is_dirty);
        field.change(text);
    });
    use_effect(change);
}

/// Whether the hidden input reads as invalid: its field failed validation
/// and the select takes input, as Base UI's `getValidationProps`.
fn shows_invalid(field: Option<FieldContext>, is_disabled: bool) -> bool {
    let Some(field) = field else {
        return false;
    };
    let state = field.state();
    let is_invalid = state.valid == Some(false);
    is_invalid && !is_disabled
}

/// The `<input>` that carries the value in a form, out of sight, as Base
/// UI's `SelectRoot` draws it: its focus goes to the trigger, and the
/// browser's autofill picks an item.
fn hidden_input(select: Select, name: Option<String>) -> Element {
    let has_name = name.is_some();
    let trigger_id = (select.id)();
    let id = (!has_name).then(|| format!("{trigger_id}-hidden-input"));
    let style = crate::checkable::hidden_input_style(has_name);
    let value = (select.value)();
    let shown = value.unwrap_or_default();
    let is_disabled = (select.disabled)();
    let aria_invalid = shows_invalid(select.field, is_disabled).then_some("true");
    let focus = move |_event: FocusEvent| {
        let shown_id = select.shown_trigger_id.peek().clone();
        let Some(id) = shown_id else {
            return;
        };
        let script = document::eval(FOCUS_TRIGGER);
        let _ = script.send(id);
    };
    let change = move |event: FormEvent| {
        let typed = event.value();
        let values = select.values.peek();
        let found = values.iter().any(|entry| entry.value == typed);
        drop(values);
        let picks = found && !select.read_only;
        if !picks {
            return;
        }
        select.set_value(Some(typed));
    };
    let mounted_id = id.clone();
    let starting_value = shown.clone();
    let mounted = move |_event: MountedEvent| {
        let Some(field) = select.field else {
            return;
        };
        let Some(control_id) = mounted_id.clone() else {
            return;
        };
        field.register_control(control_id, starting_value.clone());
    };
    use_drop(move || {
        if let Some(field) = select.field {
            field.forget_control();
        }
    });
    rsx! {
        input {
            id,
            name,
            value: shown,
            disabled: is_disabled,
            required: select.required,
            readonly: select.read_only,
            style,
            tabindex: -1,
            "aria-hidden": "true",
            "aria-invalid": aria_invalid,
            onmounted: mounted,
            onfocus: focus,
            onchange: change,
        }
    }
}
