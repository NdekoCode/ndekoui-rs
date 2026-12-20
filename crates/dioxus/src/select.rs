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

const ITEM_ATTRIBUTE: &str = "data-ndekoui-select-item";

const LIST_SUFFIX: &str = "-list";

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

const FOCUS_TRIGGER: &str = r#"
const id = await dioxus.recv();
const trigger = document.getElementById(id);
if (trigger) {
  trigger.focus({ focusVisible: true });
}
"#;

static NEXT_SELECT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub(crate) struct PageItem {
    pub(crate) mark: String,
    pub(crate) label: Option<String>,
    pub(crate) hidden: bool,
    pub(crate) disabled: bool,
}

pub(crate) async fn read_page_items(attribute: &str, prefix: String) -> Option<Vec<PageItem>> {
    let mut script = document::eval(READ_ITEMS);
    let _ = script.send((attribute, prefix));
    let read = script.recv::<Vec<PageItem>>().await;
    read.ok()
}

#[derive(Clone, Debug, PartialEq)]
struct ItemValue {
    mark: String,
    value: String,
}

#[derive(Clone, Copy, Debug, Default)]
struct EventFacts {
    kind: Option<&'static str>,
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

#[derive(Clone, Copy)]
struct Select {
    number: u64,
    open: Signal<bool>,
    controlled_open: CopyValue<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    value: Signal<Option<String>>,
    controlled_value: CopyValue<bool>,
    on_value_change: CopyValue<Option<EventHandler<Option<String>>>>,
    labels: Signal<Vec<ItemLabel>>,
    label_view: CopyValue<Option<Callback<String, Element>>>,
    modal: bool,
    disabled: Signal<bool>,
    read_only: bool,
    required: bool,
    transition: TransitionPresence,
    force_mount: Signal<bool>,
    open_method: Signal<Option<InteractionType>>,
    closed_with: Signal<Option<InteractionType>>,
    open_event: CopyValue<Option<&'static str>>,
    id: Signal<String>,
    shown_trigger_id: Signal<Option<String>>,
    anchor: Anchor,
    positioner_id: CopyValue<String>,
    positioner_in_page: Signal<bool>,
    popup_id: CopyValue<String>,
    popup_in_page: Signal<bool>,
    has_list: Signal<bool>,
    items: Signal<Vec<PageItem>>,
    values: Signal<Vec<ItemValue>>,
    given_labels: CopyValue<HashMap<String, String>>,
    item_changes: Signal<u64>,
    active: Signal<Option<usize>>,
    kept_tab_stop: Signal<Option<usize>>,
    typing: CopyValue<bool>,
    release: CopyValue<ReleaseGate>,
    opened_at: CopyValue<Option<f64>>,
    drag_screen_y: CopyValue<Option<f64>>,
    arrows: Signal<ScrollArrows>,
    arrow_count: Signal<u32>,
    side: Signal<Option<&'static str>>,
    field: Option<FieldContext>,
}

impl Select {
    fn is_open(self) -> bool {
        (self.open)()
    }

    fn open_long_enough_now(self) -> bool {
        let Some(opened) = self.opened_at.cloned() else {
            return false;
        };
        let elapsed = now_ms() - opened;
        elapsed >= f64::from(SELECTED_DELAY_MS)
    }

    // NOTE: WebKit can run the opening frame's work well after the press.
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

    fn note_focus_leaving(self) {
        let is_open = self.is_open_now();
        if !is_open {
            return;
        }
        let active = *self.active.peek();
        let mut held = self.kept_tab_stop;
        held.set(active);
    }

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

    fn spend_tab_stop(self) {
        let is_open = self.is_open_now();
        if !is_open {
            return;
        }
        self.drop_tab_stop();
    }

    fn opened_by_pointer(self) -> bool {
        let method = (self.open_method)();
        let is_keyboard = method == Some(InteractionType::Keyboard);
        method.is_some() && !is_keyboard
    }

    fn drop_tab_stop(self) {
        let has_kept = self.kept_tab_stop.peek().is_some();
        if has_kept {
            let mut held = self.kept_tab_stop;
            held.set(None);
        }
    }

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

    fn value_at(self, index: usize) -> Option<String> {
        let items = self.items.peek();
        let mark = items.get(index)?.mark.clone();
        drop(items);
        let values = self.values.peek();
        let found = values.iter().find(|entry| entry.mark == mark)?;
        Some(found.value.clone())
    }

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

    fn shown_positioner_id(self) -> Option<String> {
        let in_page = (self.positioner_in_page)();
        if !in_page {
            return None;
        }
        Some(self.positioner_id.cloned())
    }

    fn shown_popup_id(self) -> Option<String> {
        let in_page = (self.popup_in_page)();
        if !in_page {
            return None;
        }
        Some(self.popup_id.cloned())
    }

    fn shown_trigger_id(self) -> Option<String> {
        (self.shown_trigger_id)()
    }

    fn list_id(self) -> String {
        let id = (self.id)();
        format!("{id}{LIST_SUFFIX}")
    }

    fn scroller_id(self) -> String {
        let has_list = *self.has_list.peek();
        if has_list {
            let id = self.id.peek().clone();
            return format!("{id}{LIST_SUFFIX}");
        }
        self.popup_id.cloned()
    }
}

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

#[component]
pub fn SelectRoot(
    id: Option<String>,
    value: Option<Option<String>>,
    #[props(into)] default_value: Option<String>,
    on_value_change: Option<EventHandler<Option<String>>>,
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] items: Vec<ItemLabel>,
    label_view: Option<Callback<String, Element>>,
    name: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(default = true)] modal: bool,
    #[props(default = true)] highlight_item_on_hover: bool,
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

fn follow_controlled(select: Select, open: Option<bool>, value: Option<Option<String>>) {
    let mut controlled_value = select.controlled_value;
    controlled_value.set(value.is_some());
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

fn navigation_options(select: Select, highlights_on_hover: bool) -> ListNavigationOptions {
    let on_navigate = use_callback(move |index: Option<usize>| {
        let is_open = select.is_open_now();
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
    let forget = use_reactive((&is_open,), move |(is_open,)| {
        if is_open {
            return;
        }
        let mut open_method = select.open_method;
        open_method.set(None);
    });
    use_effect(forget);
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
    use_effect(move || {
        let _changes = (select.item_changes)();
        let _open = (select.open)();
        let _mounted = select.transition.is_mounted();
        select.read_items();
    });
}

fn follow_release_gate(select: Select, is_open: bool) {
    let mut runs = use_hook(|| CopyValue::new(0_u64));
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

fn shows_invalid(field: Option<FieldContext>, is_disabled: bool) -> bool {
    let Some(field) = field else {
        return false;
    };
    let state = field.state();
    let is_invalid = state.valid == Some(false);
    is_invalid && !is_disabled
}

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
