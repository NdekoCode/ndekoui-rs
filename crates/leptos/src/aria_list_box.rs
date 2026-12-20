use std::time::Duration;

use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::event::on;
use leptos::wasm_bindgen::JsCast;
pub use ndekoui_core::aria_list_box::SelectionMode;
use ndekoui_core::aria_list_box::{
    ListOption, ListSelection, first_key, is_search_key, key_for_search, last_key, list_key,
    move_extends, moved_key,
};
use web_sys::{HtmlElement, Node};

use crate::aria_interactions::{
    PressOptions, PressPointer, is_mac, use_aria_id, use_focus_ring, use_hover, use_press,
};

const TRUE: &str = "true";

const LIST_BOX_CLASS: &str = "react-aria-ListBox";
const ITEM_CLASS: &str = "react-aria-ListBoxItem";
const SECTION_CLASS: &str = "react-aria-ListBoxSection";
const HEADER_CLASS: &str = "react-aria-Header";
const SEPARATOR_CLASS: &str = "react-aria-Separator";

const SEARCH_RESET: Duration = Duration::from_millis(1000);

fn flag(is_set: bool) -> Option<&'static str> {
    is_set.then_some(TRUE)
}

fn class_or(class: MaybeProp<String>, fallback: &str) -> String {
    let given = class.get();
    given.unwrap_or_else(|| fallback.to_string())
}

fn option_id(list_id: &str, key: &str) -> String {
    format!("{list_id}-option-{key}")
}

fn is_control_pressed(event: &ev::KeyboardEvent) -> bool {
    if is_mac() {
        return event.meta_key();
    }
    event.ctrl_key()
}

#[derive(Clone, Copy)]
struct ListBoxState {
    id: StoredValue<String>,
    collection_id: StoredValue<String>,
    options: StoredValue<Vec<ListOption>>,
    selection: RwSignal<ListSelection>,
    focused: RwSignal<Option<String>>,
    search: StoredValue<String>,
    search_timer: StoredValue<Option<TimeoutHandle>>,
    is_mounted: RwSignal<bool>,
}

impl ListBoxState {
    fn focus_key(&self, key: String) {
        let list_id = self.id.get_value();
        let id = option_id(&list_id, &key);
        self.focused.set(Some(key));
        let element = document().get_element_by_id(&id);
        let element = element.and_then(|element| element.dyn_into::<HtmlElement>().ok());
        if let Some(element) = element {
            let _ = element.focus();
        }
    }

    fn select(&self, key: &str, shift: bool) {
        let options = self.options.get_value();
        self.selection
            .update(|selection| selection.select(&options, key, shift));
    }

    fn type_search(&self, character: &str) {
        let mut search = self.search.get_value();
        search.push_str(character);
        let options = self.options.get_value();
        let focused = self.focused.get_untracked();
        let from_focused = key_for_search(&options, focused.as_deref(), &search);
        let found = from_focused.or_else(|| key_for_search(&options, None, &search));
        self.search.set_value(search);
        if let Some(found) = found {
            self.focus_key(found);
        }
        let previous = self.search_timer.get_value();
        if let Some(previous) = previous {
            previous.clear();
        }
        let search = self.search;
        let reset = move || search.set_value(String::new());
        let timer = set_timeout_with_handle(reset, SEARCH_RESET).ok();
        self.search_timer.set_value(timer);
    }

    fn pending_id(&self, id: &str) -> Option<String> {
        let is_mounted = self.is_mounted.get();
        let is_pending = !is_mounted;
        is_pending.then(|| id.to_string())
    }
}

fn entry_key(state: &ListBoxState, event: &ev::FocusEvent) -> Option<String> {
    let focused = state.focused.get_untracked();
    if focused.is_some() {
        return focused;
    }
    let options = state.options.get_value();
    let selection = state.selection.get_untracked();
    let comes_from_after = comes_from_after(event);
    if comes_from_after {
        let last_selected = selection.last_selected(&options);
        return last_selected.or_else(|| last_key(&options));
    }
    let first_selected = selection.first_selected(&options);
    first_selected.or_else(|| first_key(&options))
}

fn comes_from_after(event: &ev::FocusEvent) -> bool {
    let list = event
        .current_target()
        .and_then(|target| target.dyn_into::<Node>().ok());
    let related = event
        .related_target()
        .and_then(|target| target.dyn_into::<Node>().ok());
    let (Some(list), Some(related)) = (list, related) else {
        return false;
    };
    let position = list.compare_document_position(&related);
    position & Node::DOCUMENT_POSITION_FOLLOWING != 0
}

fn list_tab_index(focused: Option<&str>) -> &'static str {
    if focused.is_some() {
        return "-1";
    }
    "0"
}

#[component]
pub fn ListBox(
    #[prop(into, optional)] aria_labelledby: Option<String>,
    #[prop(optional)] selection_mode: SelectionMode,
    #[prop(optional)] default_selected_keys: Vec<&'static str>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let keys = default_selected_keys.iter().map(|key| key.to_string());
    let selection = ListSelection::new(selection_mode, keys.collect());
    let state = ListBoxState {
        id: StoredValue::new(use_aria_id()),
        collection_id: StoredValue::new(use_aria_id()),
        options: StoredValue::new(Vec::new()),
        selection: RwSignal::new(selection),
        focused: RwSignal::new(None),
        search: StoredValue::new(String::new()),
        search_timer: StoredValue::new(None),
        is_mounted: RwSignal::new(false),
    };
    Effect::new(move |_| state.is_mounted.set(true));
    let ring = use_focus_ring();
    let is_multiple = selection_mode == SelectionMode::Multiple;
    let multiselectable = is_multiple.then_some(TRUE);
    let focus = move |event: ev::FocusEvent| {
        ring.focus();
        let key = entry_key(&state, &event);
        if let Some(key) = key {
            state.focus_key(key);
        }
    };
    let key_down = move |event: ev::KeyboardEvent| list_key_down(&state, &event);
    let tab_index = move || {
        state
            .focused
            .with(|focused| list_tab_index(focused.as_deref()))
    };
    view! {
        <template></template>
        <span data-focus-scope-start="true" hidden=""></span>
        <div
            class=move || class_or(class, LIST_BOX_CLASS)
            data-rac=""
            aria-labelledby=aria_labelledby
            aria-multiselectable=multiselectable
            role="listbox"
            aria-orientation="vertical"
            id=state.id.get_value()
            tabindex=tab_index
            data-collection=state.collection_id.get_value()
            data-layout="stack"
            data-orientation="vertical"
            data-focused=move || flag(ring.is_focused())
            data-focus-visible=move || flag(ring.is_focus_visible())
            on:focus=focus
            on:blur=move |_| ring.blur()
            on:keydown=key_down
        >
            <Provider value=state>{children()}</Provider>
        </div>
        <span data-focus-scope-end="true" hidden=""></span>
    }
}

fn list_key_down(state: &ListBoxState, event: &ev::KeyboardEvent) {
    let key = event.key();
    let shift = event.shift_key();
    let control = is_control_pressed(event);
    let mode = state.selection.with_untracked(ListSelection::mode);
    let options = state.options.get_value();
    let action = list_key(&key);
    if let Some(action) = action {
        event.prevent_default();
        let focused = state.focused.get_untracked();
        let moved = moved_key(&options, focused.as_deref(), action);
        let Some(moved) = moved else {
            return;
        };
        let extends = move_extends(action, shift, control, mode);
        state.focus_key(moved.clone());
        if extends {
            state
                .selection
                .update(|selection| selection.extend(&options, &moved));
        }
        return;
    }
    let is_escape = key == "Escape";
    if is_escape {
        let has_selection = state
            .selection
            .with_untracked(|selection| !selection.is_empty());
        if has_selection {
            event.prevent_default();
            event.stop_propagation();
            state.selection.update(ListSelection::clear);
        }
        return;
    }
    let is_letter_a = key.eq_ignore_ascii_case("a");
    let is_multiple = mode == SelectionMode::Multiple;
    let selects_all = is_letter_a && control && is_multiple;
    if selects_all {
        event.prevent_default();
        state
            .selection
            .update(|selection| selection.select_all(&options));
        return;
    }
    let has_modifier = event.ctrl_key() || event.meta_key();
    let alt = event.alt_key();
    let searches = is_search_key(&key, has_modifier || alt);
    if searches {
        state.type_search(&key);
    }
}

fn tab_index_of(is_disabled: bool, is_focused: bool) -> Option<&'static str> {
    if is_disabled {
        return None;
    }
    if is_focused {
        return Some("0");
    }
    Some("-1")
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

#[component]
pub fn ListBoxItem<F, V>(
    #[prop(into)] id: String,
    #[prop(into, optional)] text_value: Option<String>,
    #[prop(optional)] is_disabled: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: F,
) -> impl IntoView
where
    F: Fn(Signal<bool>) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let state = expect_context::<ListBoxState>();
    let text = text_value.unwrap_or_default();
    let option = ListOption {
        key: id.clone(),
        text,
        is_disabled,
    };
    state.options.update_value(|options| options.push(option));
    let key = StoredValue::new(id);
    let list_id = state.id.get_value();
    let element_id = option_id(&list_id, &key.get_value());
    let label_id = use_aria_id();
    let description_id = use_aria_id();
    let mode = state.selection.with_untracked(ListSelection::mode);
    let is_selected = Signal::derive(move || {
        let key = key.get_value();
        state
            .selection
            .with(|selection| selection.is_selected(&key))
    });
    let is_focused_key = move || {
        let key = key.get_value();
        state
            .focused
            .with(|focused| focused.as_deref() == Some(key.as_str()))
    };
    let disabled = Signal::stored(is_disabled);
    let ring = use_focus_ring();
    let hover = use_hover(disabled);
    let shift = StoredValue::new(false);
    let select = move || state.select(&key.get_value(), shift.get_value());
    let press_start = Callback::new(move |pointer: PressPointer| {
        let is_keyboard = pointer == PressPointer::Keyboard;
        if is_keyboard {
            select();
        }
    });
    let press_up = Callback::new(move |pointer: PressPointer| {
        let is_mouse = pointer == PressPointer::Mouse;
        if is_mouse {
            select();
        }
    });
    let press_end = Callback::new(move |pointer: PressPointer| {
        let is_keyboard = pointer == PressPointer::Keyboard;
        let is_mouse = pointer == PressPointer::Mouse;
        let selects = !is_keyboard && !is_mouse;
        if selects {
            select();
        }
    });
    let press = use_press(PressOptions {
        is_disabled: disabled,
        on_press_start: Some(press_start),
        on_press_up: Some(press_up),
        on_press: Some(press_end),
        ..PressOptions::default()
    });
    let focus = move |_: ev::FocusEvent| {
        ring.focus();
        state.focused.set(Some(key.get_value()));
    };
    let pointer_down = move |event: ev::PointerEvent| {
        shift.set_value(event.shift_key());
        press.pointer_down(&event);
    };
    let key_down = move |event: ev::KeyboardEvent| {
        shift.set_value(event.shift_key());
        press.key_down(&event);
    };
    let enter = move |event: ev::PointerEvent| {
        press.pointer_enter(&event);
        hover.pointer_enter(&event);
    };
    let leave = move |event: ev::PointerEvent| {
        press.pointer_leave(&event);
        hover.pointer_leave(&event);
    };
    let pressable = (!is_disabled).then_some(TRUE);
    let item = view! {
        <div
            class=move || class_or(class, ITEM_CLASS)
            data-rac=""
            role="option"
            aria-disabled=flag(is_disabled)
            aria-selected=move || bool_text(is_selected.get())
            aria-labelledby=move || state.pending_id(&label_id)
            aria-describedby=move || state.pending_id(&description_id)
            tabindex=move || tab_index_of(is_disabled, is_focused_key())
            data-collection=state.collection_id.get_value()
            data-key=key.get_value()
            data-react-aria-pressable=pressable
            id=element_id
            data-selected=move || flag(is_selected.get())
            data-disabled=flag(is_disabled)
            data-selection-mode=mode.as_str()
            data-hovered=move || flag(hover.is_hovered())
            data-focused=move || flag(ring.is_focused())
            data-focus-visible=move || flag(ring.is_focus_visible())
            data-pressed=move || flag(press.is_pressed())
        >
            {children(is_selected)}
        </div>
    };
    item.add_any_attr((
        on(ev::focus, focus),
        on(ev::blur, move |_| ring.blur()),
        on(ev::pointerdown, pointer_down),
        on(ev::pointerup, move |event| press.pointer_up(&event)),
        on(ev::pointerenter, enter),
        on(ev::pointerleave, leave),
        on(ev::mousedown, move |event| press.mouse_down(&event)),
        on(ev::click, move |event| press.click(&event)),
        on(ev::keydown, key_down),
        on(ev::dragstart, move |_| press.drag_start()),
    ))
}

#[derive(Clone)]
struct SectionHeading(String);

#[component]
pub fn ListBoxSection(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let heading_id = use_aria_id();
    let labelled_by = heading_id.clone();
    view! {
        <section
            class=move || class_or(class, SECTION_CLASS)
            data-rac=""
            role="group"
            aria-labelledby=labelled_by
        >
            <Provider value=SectionHeading(heading_id)>{children()}</Provider>
        </section>
    }
}

#[component]
pub fn Header(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let heading = expect_context::<SectionHeading>();
    view! {
        <header class=move || class_or(class, HEADER_CLASS) id=heading.0 role="presentation">
            {children()}
        </header>
    }
}

#[component]
pub fn Separator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    view! { <div role="separator" class=move || class_or(class, SEPARATOR_CLASS)></div> }
}
