use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::list_navigation::{ListClose, ListOptions};
use ndekoui_core::popup::{InteractionType, OpenChangeReason};
use ndekoui_core::select::{
    ReleaseGate, SELECTED_DELAY_MS, ScrollArrows, close_reaches_focus_manager, has_selected_value,
};
use ndekoui_core::typeahead::RESET_MS;
use web_sys::{Element, Event, HtmlInputElement};

pub use ndekoui_core::select::ItemLabel;

use crate::checkable::hidden_input_style;
use crate::dialog::closing_interaction;
use crate::dismiss::{DismissOptions, use_dismiss};
use crate::field::FieldContext;
use crate::labelable::use_labelable_id;
use crate::list_navigation::{ListNavigation, ListNavigationOptions, use_list_navigation};
use crate::menu::{holds, page_order};
use crate::motion::{TransitionPresence, use_transition_status};
use crate::typeahead::{ItemReach, TypeaheadKeys, TypeaheadOptions, use_typeahead};

mod item;
mod popup;
mod trigger;

pub use crate::menu::{MenuGroup as SelectGroup, MenuGroupLabel as SelectGroupLabel};
pub(crate) use item::SelectedIndicator;
pub use item::{SelectItem, SelectItemIndicator, SelectItemText};
pub use popup::{
    SelectList, SelectPopup, SelectPortal, SelectPositioner, SelectScrollDownArrow,
    SelectScrollUpArrow,
};
pub use trigger::{SelectIcon, SelectTrigger, SelectValue};

const TRUE: &str = "true";
const HIDDEN_INPUT_SUFFIX: &str = "-hidden-input";
const LIST_SUFFIX: &str = "-list";

type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

#[derive(Clone)]
struct ItemEntry {
    number: u64,
    element: Element,
    value: String,
}

#[derive(Clone, Copy)]
struct Select {
    open: Signal<bool>,
    own_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    value: Signal<Option<String>>,
    own_value: RwSignal<Option<String>>,
    on_value_change: Option<Callback<Option<String>>>,
    labels: Signal<Vec<ItemLabel>>,
    label_view: Option<Callback<String, AnyView>>,
    modal: bool,
    disabled: Signal<bool>,
    read_only: bool,
    required: bool,
    transition: TransitionPresence,
    force_mount: RwSignal<bool>,
    open_method: RwSignal<Option<InteractionType>>,
    closed_with: RwSignal<Option<InteractionType>>,
    open_event: StoredValue<Option<String>>,
    id: Signal<String>,
    trigger: ElementSignal,
    positioner: ElementSignal,
    popup: ElementSignal,
    list: ElementSignal,
    items: RwSignal<Vec<ItemEntry>, LocalStorage>,
    item_elements: Signal<Vec<Element>, LocalStorage>,
    active: RwSignal<Option<usize>>,
    kept_tab_stop: RwSignal<Option<usize>>,
    selected: Memo<Option<usize>>,
    typing: StoredValue<bool>,
    release: StoredValue<ReleaseGate>,
    arrows: RwSignal<ScrollArrows>,
    arrow_count: RwSignal<u32>,
    side: RwSignal<Option<&'static str>>,
    field: Option<FieldContext>,
}

impl Select {
    fn set_open(self, open: bool, reason: OpenChangeReason, event: Option<Event>) {
        let Some(current) = self.open.try_get_untracked() else {
            return;
        };
        if current == open {
            return;
        }
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(open);
        }
        let opening_event = event.as_ref().map(Event::type_);
        let open_event = opening_event.filter(|_| open);
        self.open_event.set_value(open_event);
        if !open {
            let reaches = close_reaches_focus_manager(reason);
            let closed_with = closing_interaction(event.as_ref());
            let recorded = closed_with.filter(|_| reaches);
            self.closed_with.set(recorded);
        }
        if !open {
            self.keep_tab_stop(reason);
        }
        self.own_open.set(open);
        let leaves =
            reason == OpenChangeReason::FocusOut || reason == OpenChangeReason::OutsidePress;
        let leaves_field = !open && leaves;
        if leaves_field {
            self.blur_field();
        }
    }

    fn note_focus_leaving(self, event: &web_sys::FocusEvent) {
        let is_open = self.open.get_untracked();
        if !is_open {
            return;
        }
        let next = event.related_target();
        let next = next.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(next) = next else {
            return;
        };
        let popup = self.popup.get_untracked();
        let stays_inside = holds(popup.as_ref(), &next);
        if stays_inside {
            return;
        }
        let active = self.active.get_untracked();
        self.kept_tab_stop.set(active);
    }

    fn keep_tab_stop(self, reason: OpenChangeReason) {
        let leaves_by_focus = reason == OpenChangeReason::FocusOut;
        let mut kept = None;
        if leaves_by_focus {
            let active = self.active.get_untracked();
            let parked = self.kept_tab_stop.get_untracked();
            kept = active.or(parked);
        }
        self.kept_tab_stop.set(kept);
    }

    fn first_tab_stop(self, index: Option<usize>) -> Option<usize> {
        let index = index?;
        let is_open = self.open.get_untracked();
        let kept = self.kept_tab_stop.get_untracked();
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
        let is_open = self.open.get_untracked();
        if !is_open {
            return;
        }
        self.drop_tab_stop();
    }

    fn opened_by_pointer(self) -> bool {
        let method = self.open_method.get();
        let is_keyboard = method == Some(InteractionType::Keyboard);
        method.is_some() && !is_keyboard
    }

    fn drop_tab_stop(self) {
        let has_kept = self.kept_tab_stop.get_untracked().is_some();
        if has_kept {
            self.kept_tab_stop.set(None);
        }
    }

    fn set_value(self, value: Option<String>) {
        let current = self.value.get_untracked();
        if current == value {
            return;
        }
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.run(value.clone());
        }
        self.own_value.set(value);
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
        let value = self.value.get_untracked();
        field.commit(value.unwrap_or_default());
    }

    fn join_item(self, entry: ItemEntry) {
        self.items.update(|entries| {
            entries.retain(|held| held.number != entry.number);
            entries.push(entry);
            entries.sort_by(|first, second| page_order(&first.element, &second.element));
        });
    }

    fn leave_item(self, number: u64) {
        self.items.try_update(|entries| {
            entries.retain(|held| held.number != number);
        });
    }

    fn index_of(self, number: u64) -> Option<usize> {
        self.items
            .with(|entries| entries.iter().position(|entry| entry.number == number))
    }

    fn value_at(self, index: usize) -> Option<String> {
        self.items.with_untracked(|entries| {
            let entry = entries.get(index)?;
            Some(entry.value.clone())
        })
    }

    fn highlight(self, index: Option<usize>) {
        let current = self.active.get_untracked();
        if current == index {
            return;
        }
        self.active.set(index);
    }

    fn is_drawn(self) -> bool {
        let is_mounted = self.transition.is_mounted();
        let is_forced = self.force_mount.get();
        is_mounted || is_forced
    }

    fn opening_event(self) -> Option<String> {
        let event = self.open_event.try_get_value();
        event.flatten()
    }

    fn list_id(self) -> String {
        let id = self.id.get();
        format!("{id}{LIST_SUFFIX}")
    }
}

#[derive(Clone, Copy)]
struct SelectContext {
    select: Select,
    navigation: ListNavigation,
    typeahead: TypeaheadKeys,
}

fn use_select() -> SelectContext {
    let context = use_context::<SelectContext>();
    context.expect("a select part is drawn inside SelectRoot")
}

#[component]
pub fn SelectRoot(
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<Option<String>>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Option<String>>>,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] items: Signal<Vec<ItemLabel>>,
    #[prop(into, optional)] label_view: Option<Callback<String, AnyView>>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] read_only: bool,
    #[prop(optional)] required: bool,
    #[prop(optional, default = true)] modal: bool,
    #[prop(optional, default = true)] highlight_item_on_hover: bool,
    children: Children,
) -> impl IntoView {
    let field = FieldContext::around();
    let control_id = use_labelable_id(id);
    let own_open = RwSignal::new(default_open);
    let open = Signal::derive(move || {
        let given = open.get();
        given.unwrap_or_else(|| own_open.get())
    });
    let own_value = RwSignal::new(default_value);
    let value = Signal::derive(move || {
        let given = value.get();
        given.unwrap_or_else(|| own_value.get())
    });
    let disabled = Signal::derive(move || {
        let own = disabled.get();
        let from_field = field.is_some_and(FieldContext::is_disabled);
        own || from_field
    });
    let transition = use_transition_status(open);
    let entries: RwSignal<Vec<ItemEntry>, LocalStorage> = RwSignal::new_local(Vec::new());
    let item_elements = Signal::derive_local(move || {
        entries.with(|held| {
            let elements = held.iter().map(|entry| entry.element.clone());
            elements.collect()
        })
    });
    let selected = Memo::new(move |_| {
        let current = value.get()?;
        entries.with(|held| held.iter().position(|entry| entry.value == current))
    });
    let select = Select {
        open,
        own_open,
        on_open_change,
        value,
        own_value,
        on_value_change,
        labels: items,
        label_view,
        modal,
        disabled,
        read_only,
        required,
        transition,
        force_mount: RwSignal::new(false),
        open_method: RwSignal::new(None),
        closed_with: RwSignal::new(None),
        open_event: StoredValue::new(None),
        id: control_id,
        trigger: RwSignal::new_local(None),
        positioner: RwSignal::new_local(None),
        popup: RwSignal::new_local(None),
        list: RwSignal::new_local(None),
        items: entries,
        item_elements,
        active: RwSignal::new(None),
        kept_tab_stop: RwSignal::new(None),
        selected,
        typing: StoredValue::new(false),
        release: StoredValue::new(ReleaseGate::default()),
        arrows: RwSignal::new(ScrollArrows::default()),
        arrow_count: RwSignal::new(0),
        side: RwSignal::new(None),
        field,
    };
    let navigation = use_list_navigation(navigation_options(select, highlight_item_on_hover));
    let typeahead = use_typeahead(typeahead_options(select));
    follow_select(select);
    let context = SelectContext {
        select,
        navigation,
        typeahead,
    };
    view! {
        <Provider value=context>
            {children()}
            <HiddenInput select=select name=name/>
        </Provider>
    }
}

fn navigation_options(select: Select, highlights_on_hover: bool) -> ListNavigationOptions {
    let on_navigate = Callback::new(move |(index, _event): (Option<usize>, Option<Event>)| {
        let is_open = select.open.get_untracked();
        let clears_closed = index.is_none() && !is_open;
        if clears_closed {
            return;
        }
        let index = select.first_tab_stop(index);
        select.highlight(index);
    });
    let on_open = Callback::new(move |event: Event| {
        select.set_open(true, OpenChangeReason::ListNavigation, Some(event));
    });
    let on_close = Callback::new(move |(close, event): (ListClose, Event)| {
        let reason = list_close_reason(close);
        select.set_open(false, reason, Some(event));
    });
    ListNavigationOptions {
        open: select.open,
        popup: select.popup.into(),
        trigger: select.trigger.into(),
        items: select.item_elements,
        active: select.active.into(),
        selected: select.selected.into(),
        settings: Signal::stored(ListOptions::default()),
        highlights_on_hover: Signal::stored(highlights_on_hover),
        resets_on_pointer_leave: Signal::stored(true),
        disabled: select.disabled,
        on_navigate,
        on_open,
        on_close,
        return_focus: select.trigger.into(),
    }
}

fn list_close_reason(close: ListClose) -> OpenChangeReason {
    match close {
        ListClose::Navigation => OpenChangeReason::ListNavigation,
        ListClose::FocusOut => OpenChangeReason::FocusOut,
    }
}

fn typeahead_options(select: Select) -> TypeaheadOptions {
    let on_match = Callback::new(move |(index, _event): (usize, Event)| {
        let is_open = select.open.get_untracked();
        if is_open {
            select.highlight(Some(index));
            return;
        }
        let value = select.value_at(index);
        select.set_value(value);
    });
    let on_typing = Callback::new(move |typing: bool| {
        select.typing.set_value(typing);
    });
    let disabled = Signal::derive(move || {
        let is_disabled = select.disabled.get();
        let is_open = select.open.get();
        let locks_closed = !is_open && select.read_only;
        is_disabled || locks_closed
    });
    TypeaheadOptions {
        open: select.open,
        items: select.item_elements,
        active: select.active.into(),
        selected: select.selected.into(),
        reset_ms: RESET_MS,
        disabled,
        trigger: select.trigger.into(),
        popup: select.positioner.into(),
        on_match,
        on_typing: Some(on_typing),
        reach: ItemReach::Enabled,
    }
}

fn follow_select(select: Select) {
    let listens = Signal::derive(move || {
        let is_open = select.open.get();
        let is_disabled = select.disabled.get();
        is_open && !is_disabled
    });
    let is_trigger = Callback::new(move |element: Element| {
        let trigger = select.trigger.get_untracked();
        holds(trigger.as_ref(), &element)
    });
    let on_dismiss = Callback::new(move |(reason, event): (OpenChangeReason, Event)| {
        select.set_open(false, reason, Some(event));
    });
    use_dismiss(DismissOptions {
        open: listens,
        popup: select.positioner.into(),
        is_trigger: Some(is_trigger),
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    follow_release_gate(select);
    follow_field(select);
    Effect::new(move |_| {
        let is_open = select.open.get();
        if is_open {
            return;
        }
        select.open_method.set(None);
    });
    Effect::new(move |_| {
        let is_mounted = select.transition.is_mounted();
        if is_mounted {
            return;
        }
        select.highlight(None);
        select.arrows.set(ScrollArrows::default());
    });
}

fn follow_release_gate(select: Select) {
    let timer: StoredValue<Option<TimeoutHandle>> = StoredValue::new(None);
    let clear = move || {
        let handle = timer.try_update_value(Option::take);
        let Some(Some(handle)) = handle else {
            return;
        };
        handle.clear();
    };
    Effect::new(move |_| {
        let is_open = select.open.get();
        clear();
        if !is_open {
            select.release.set_value(ReleaseGate::default());
            return;
        }
        let delay = std::time::Duration::from_millis(SELECTED_DELAY_MS.into());
        let started = set_timeout_with_handle(
            move || {
                let _ = select
                    .release
                    .try_update_value(ReleaseGate::open_long_enough);
            },
            delay,
        );
        timer.set_value(started.ok());
    });
    on_cleanup(clear);
}

fn follow_field(select: Select) {
    let Some(field) = select.field else {
        return;
    };
    Effect::new(move |_| {
        let value = select.value.get();
        let is_filled = has_selected_value(value.as_deref());
        field.set_filled(is_filled);
    });
    Effect::new(move |previous: Option<Option<String>>| {
        let value = select.value.get();
        let Some(previous) = previous else {
            return value;
        };
        if previous == value {
            return value;
        }
        let text = value.clone().unwrap_or_default();
        let is_dirty = field.is_dirty_value(&text);
        field.set_dirty(is_dirty);
        field.change(text);
        value
    });
}

#[component]
fn HiddenInput(select: Select, name: MaybeProp<String>) -> impl IntoView {
    let node = NodeRef::<leptos::html::Input>::new();
    let has_name = move || name.get().is_some();
    let id = move || {
        let named = has_name();
        if named {
            return None;
        }
        let id = select.id.get();
        Some(format!("{id}{HIDDEN_INPUT_SUFFIX}"))
    };
    let style = move || {
        let named = has_name();
        hidden_input_style(named)
    };
    let value = move || {
        let value = select.value.get();
        value.unwrap_or_default()
    };
    let aria_invalid = move || {
        let field = select.field?;
        let is_disabled = select.disabled.get();
        let state = field.state();
        let is_invalid = state.valid == Some(false);
        let shows_invalid = is_invalid && !is_disabled;
        shows_invalid.then_some(TRUE)
    };
    let focus = move |_| {
        let trigger = select.trigger.get_untracked();
        let Some(trigger) = trigger else {
            return;
        };
        let Some(trigger) = trigger.dyn_ref::<web_sys::HtmlElement>() else {
            return;
        };
        let _ = trigger.focus();
    };
    let change = move |event: leptos::ev::Event| {
        let typed = event_target_value(&event);
        let found = select
            .items
            .with_untracked(|entries| entries.iter().any(|entry| entry.value == typed));
        let locks = select.read_only;
        let picks = found && !locks;
        if !picks {
            return;
        }
        select.set_value(Some(typed));
    };
    if let Some(field) = select.field {
        Effect::new(move |_| {
            let Some(input) = node.get() else {
                return;
            };
            let input: HtmlInputElement = input;
            field.register_control(input);
        });
        on_cleanup(move || field.forget_control());
    }
    view! {
        <input
            node_ref=node
            id=id
            name=move || name.get()
            value=value
            disabled=move || select.disabled.get()
            required=select.required
            readonly=select.read_only
            style=style
            tabindex=-1
            aria-hidden=TRUE
            aria-invalid=aria_invalid
            on:focus=focus
            on:change=change
        />
    }
}
