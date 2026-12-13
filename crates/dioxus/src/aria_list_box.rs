//! React Aria Components' `ListBox` for Dioxus: a list of options the user
//! selects, one or many. The arrow keys, Home, End, Page Up and Page Down
//! move the focus between the enabled options, typed letters find one,
//! Space, Enter and presses select, Shift extends a multiple selection,
//! Control (or Command) with A selects every option and Escape clears the
//! selection. Sections group the options under a header, and separators
//! sit between them.
//!
//! ```ignore
//! use dioxus::prelude::*;
//! use ndekoui_dioxus::aria_list_box::{ListBox, ListBoxItem, SelectionMode};
//!
//! rsx! {
//!     ListBox { selection_mode: SelectionMode::Multiple, default_selected_keys: vec!["vue"],
//!         ListBoxItem { id: "react", text_value: "React",
//!             render: move |is_selected: bool| rsx! { "React" if is_selected { " (selected)" } },
//!         }
//!     }
//! }
//! ```
//!
//! Ported from `react-aria-components` 1.22.1 (`ListBox`, `ListBoxItem`,
//! `ListBoxSection`, `Header`, `Separator`) and `react-aria` 3.53.1
//! (`useListBox`, `useOption`, `useListBoxSection`,
//! `useSelectableCollection`, `useSelectableItem`, `useTypeSelect`), Apache
//! License 2.0, Copyright 2020 Adobe.

use dioxus::prelude::*;
pub use ndekoui_core::aria_list_box::SelectionMode;
use ndekoui_core::aria_list_box::{
    ListOption, ListSelection, first_key, is_search_key, key_for_search, list_key, move_extends,
    moved_key,
};

use crate::aria_interactions::{
    PressOptions, PressPointer, focus_into_view, is_mac, shown_mark, use_aria_id, use_aria_mark,
    use_focus_ring, use_hover, use_press,
};
use crate::time::wait_ms;

/// What a `data-*` or `aria-*` attribute that is set holds.
const TRUE: &str = "true";

/// The parts' classes when the caller gives none.
const LIST_BOX_CLASS: &str = "react-aria-ListBox";
const ITEM_CLASS: &str = "react-aria-ListBoxItem";
const SECTION_CLASS: &str = "react-aria-ListBoxSection";
const HEADER_CLASS: &str = "react-aria-Header";
const SEPARATOR_CLASS: &str = "react-aria-Separator";

/// How long a typed search lasts after its last key, in milliseconds.
const SEARCH_RESET_MS: u64 = 1000;

/// `Some("true")` when `is_set`, for a `data-*` attribute.
fn flag(is_set: bool) -> Option<&'static str> {
    is_set.then_some(TRUE)
}

/// The caller's class, or `fallback` when it gives none.
fn class_or(class: Option<String>, fallback: &str) -> String {
    class.unwrap_or_else(|| fallback.to_string())
}

/// An option's id: the list's, then the option's key (`getItemId`).
fn option_id(list_id: &str, key: &str) -> String {
    format!("{list_id}-option-{key}")
}

/// Whether Control, or Command on Apple's systems, is held
/// (`isCtrlKeyPressed`).
fn is_control_pressed(ctrl: bool, meta: bool) -> bool {
    if is_mac() {
        return meta;
    }
    ctrl
}

/// What a list box shares with its options.
#[derive(Clone, Copy, PartialEq)]
struct ListBoxState {
    id: CopyValue<String>,
    collection_id: CopyValue<String>,
    options: CopyValue<Vec<ListOption>>,
    /// Each option's key and the mark its element carries.
    marks: CopyValue<Vec<(String, String)>>,
    selection: Signal<ListSelection>,
    focused: Signal<Option<String>>,
    search: CopyValue<String>,
    /// Counts the searches typed, so only the last one's pause clears it.
    search_count: CopyValue<u64>,
    is_mounted: Signal<bool>,
}

impl ListBoxState {
    /// Focuses the option of `key`, and keeps it as the focused one.
    fn focus_key(&self, key: String) {
        let marks = self.marks.peek();
        let found = marks.iter().find(|(option_key, _)| *option_key == key);
        let mark = found.map(|(_, mark)| mark.clone());
        drop(marks);
        let mut focused = self.focused;
        focused.set(Some(key));
        if let Some(mark) = mark {
            focus_into_view(&mark);
        }
    }

    /// Selects or lets go `key` from a press, extending with Shift.
    fn select(&self, key: &str, shift: bool) {
        let options = self.options.cloned();
        let mut selection = self.selection;
        selection.write().select(&options, key, shift);
    }

    /// Adds `character` to the typed search and focuses the option it
    /// finds, from the focused one on, else from the first.
    fn type_search(&self, character: &str) {
        let mut search = self.search.cloned();
        search.push_str(character);
        let options = self.options.cloned();
        let focused = self.focused.cloned();
        let from_focused = key_for_search(&options, focused.as_deref(), &search);
        let found = from_focused.or_else(|| key_for_search(&options, None, &search));
        let mut stored = self.search;
        stored.set(search);
        if let Some(found) = found {
            self.focus_key(found);
        }
        let mut count = self.search_count;
        let run = count.cloned() + 1;
        count.set(run);
        let state = *self;
        spawn(async move {
            wait_ms(SEARCH_RESET_MS).await;
            let current = state.search_count.try_peek().map(|count| *count);
            let is_current = current == Ok(run);
            if !is_current {
                return;
            }
            let mut stored = state.search;
            stored.set(String::new());
        });
    }

    /// The ids `useSlotId` gives an option's label or description: kept
    /// until the list is mounted, then dropped, as no element carries them.
    fn pending_id(&self, id: &str) -> Option<String> {
        let is_mounted = (self.is_mounted)();
        let is_pending = !is_mounted;
        is_pending.then(|| id.to_string())
    }
}

/// The key the focus takes as the list itself is focused: the focused one,
/// else the first selected or enabled one.
fn entry_key(state: &ListBoxState) -> Option<String> {
    let focused = state.focused.cloned();
    if focused.is_some() {
        return focused;
    }
    let options = state.options.cloned();
    let selection = state.selection.peek();
    let first_selected = selection.first_selected(&options);
    first_selected.or_else(|| first_key(&options))
}

/// The `tabindex` of the list: in the Tab order until an option holds the
/// focus.
fn list_tab_index(focused: Option<&str>) -> &'static str {
    if focused.is_some() {
        return "-1";
    }
    "0"
}

/// A list of options to select (`ListBox`): its [`ListBoxItem`]s, and the
/// [`ListBoxSection`]s and [`Separator`]s between them, go in `children`.
#[component]
pub fn ListBox(
    /// The id of the element that names the list (`aria-labelledby`).
    #[props(into)]
    aria_labelledby: Option<String>,
    /// How many options the list keeps selected (`selectionMode`).
    #[props(default)]
    selection_mode: SelectionMode,
    /// The keys selected at first (`defaultSelectedKeys`).
    #[props(default)]
    default_selected_keys: Vec<&'static str>,
    /// The list's class; `react-aria-ListBox` when left out.
    #[props(into)]
    class: Option<String>,
    /// The options.
    children: Element,
) -> Element {
    let id = use_aria_id();
    let collection_id = use_aria_id();
    let selection = use_signal(|| {
        let keys = default_selected_keys.iter().map(|key| key.to_string());
        ListSelection::new(selection_mode, keys.collect())
    });
    let focused = use_signal(|| None::<String>);
    let mut is_mounted = use_signal(|| false);
    use_effect(move || is_mounted.set(true));
    let state = use_hook(|| ListBoxState {
        id: CopyValue::new(id),
        collection_id: CopyValue::new(collection_id),
        options: CopyValue::new(Vec::new()),
        marks: CopyValue::new(Vec::new()),
        selection,
        focused,
        search: CopyValue::new(String::new()),
        search_count: CopyValue::new(0),
        is_mounted,
    });
    use_context_provider(|| state);
    let ring = use_focus_ring();
    let is_multiple = selection_mode == SelectionMode::Multiple;
    let multiselectable = is_multiple.then_some(TRUE);
    let focus = move |_: FocusEvent| {
        ring.focus();
        let key = entry_key(&state);
        if let Some(key) = key {
            state.focus_key(key);
        }
    };
    let tab_index = list_tab_index(focused.read().as_deref());
    rsx! {
        template {}
        span { "data-focus-scope-start": TRUE, hidden: true }
        div {
            class: class_or(class, LIST_BOX_CLASS),
            "data-rac": "",
            aria_labelledby,
            "aria-multiselectable": multiselectable,
            role: "listbox",
            "aria-orientation": "vertical",
            id: state.id.cloned(),
            tabindex: tab_index,
            "data-collection": state.collection_id.cloned(),
            "data-layout": "stack",
            "data-orientation": "vertical",
            "data-focused": flag(ring.is_focused()),
            "data-focus-visible": flag(ring.is_focus_visible()),
            onfocus: focus,
            onblur: move |_| ring.blur(),
            onkeydown: move |event: KeyboardEvent| list_key_down(&state, &event),
            {children}
        }
        span { "data-focus-scope-end": TRUE, hidden: true }
    }
}

/// The list's keys: moves, Escape, select all, and the typed search.
fn list_key_down(state: &ListBoxState, event: &KeyboardEvent) {
    let key = event.key().to_string();
    let modifiers = event.modifiers();
    let shift = modifiers.shift();
    let ctrl = modifiers.ctrl();
    let meta = modifiers.meta();
    let control = is_control_pressed(ctrl, meta);
    let mode = state.selection.peek().mode();
    let options = state.options.cloned();
    let action = list_key(&key);
    if let Some(action) = action {
        event.prevent_default();
        let focused = state.focused.cloned();
        let moved = moved_key(&options, focused.as_deref(), action);
        let Some(moved) = moved else {
            return;
        };
        let extends = move_extends(action, shift, control, mode);
        state.focus_key(moved.clone());
        if extends {
            let mut selection = state.selection;
            selection.write().extend(&options, &moved);
        }
        return;
    }
    let is_escape = key == "Escape";
    if is_escape {
        let has_selection = !state.selection.peek().is_empty();
        if has_selection {
            event.prevent_default();
            event.stop_propagation();
            let mut selection = state.selection;
            selection.write().clear();
        }
        return;
    }
    let is_letter_a = key.eq_ignore_ascii_case("a");
    let is_multiple = mode == SelectionMode::Multiple;
    let selects_all = is_letter_a && control && is_multiple;
    if selects_all {
        event.prevent_default();
        let mut selection = state.selection;
        selection.write().select_all(&options);
        return;
    }
    let has_modifier = ctrl || meta;
    let alt = modifiers.alt();
    let searches = is_search_key(&key, has_modifier || alt);
    if searches {
        state.type_search(&key);
    }
}

/// The `tabindex` of an option: none when disabled, `0` for the focused
/// one.
fn tab_index_of(is_disabled: bool, is_focused: bool) -> Option<&'static str> {
    if is_disabled {
        return None;
    }
    if is_focused {
        return Some("0");
    }
    Some("-1")
}

/// `"true"` or `"false"`, for `aria-selected`.
fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

/// An option of the list (`ListBoxItem`). `render` draws its content from
/// whether it is selected, as React's render function takes `isSelected`.
#[component]
pub fn ListBoxItem(
    /// The option's key (`id`).
    #[props(into)]
    id: String,
    /// The text the typed search reads (`textValue`).
    #[props(into)]
    text_value: Option<String>,
    /// The option can be neither focused nor selected.
    #[props(default)]
    is_disabled: bool,
    /// The option's class; `react-aria-ListBoxItem` when left out.
    #[props(into)]
    class: Option<String>,
    /// Draws the option's content from whether it is selected.
    render: Callback<bool, Element>,
) -> Element {
    let state = use_context::<ListBoxState>();
    let label_id = use_aria_id();
    let description_id = use_aria_id();
    let mark = use_aria_mark();
    let mark_value = mark.value();
    let key = use_hook(|| {
        let text = text_value.clone().unwrap_or_default();
        let option = ListOption {
            key: id.clone(),
            text,
            is_disabled,
        };
        let mut options = state.options;
        options.write().push(option);
        let mut marks = state.marks;
        marks.write().push((id.clone(), mark_value));
        CopyValue::new(id.clone())
    });
    let ring = use_focus_ring();
    let hover = use_hover(&mark, is_disabled);
    let shift = use_hook(|| CopyValue::new(false));
    let select = move || state.select(&key.cloned(), shift.cloned());
    let press_start = use_callback(move |pointer: PressPointer| {
        let is_keyboard = pointer == PressPointer::Keyboard;
        if is_keyboard {
            select();
        }
    });
    let press_up = use_callback(move |pointer: PressPointer| {
        let is_mouse = pointer == PressPointer::Mouse;
        if is_mouse {
            select();
        }
    });
    let press_end = use_callback(move |pointer: PressPointer| {
        let is_keyboard = pointer == PressPointer::Keyboard;
        let is_mouse = pointer == PressPointer::Mouse;
        let selects = !is_keyboard && !is_mouse;
        if selects {
            select();
        }
    });
    let press = use_press(
        &mark,
        PressOptions {
            is_disabled,
            on_press_start: Some(press_start),
            on_press_up: Some(press_up),
            on_press: Some(press_end),
            ..PressOptions::default()
        },
    );
    let list_id = state.id.cloned();
    let element_id = option_id(&list_id, &key.cloned());
    let is_selected = state.selection.read().is_selected(&key.cloned());
    let focused = state.focused.read().clone();
    let is_focused_key = focused.as_deref() == Some(key.cloned().as_str());
    let mode = state.selection.peek().mode();
    let is_mounted = (state.is_mounted)();
    let item_mark = shown_mark(&mark, is_mounted);
    let pressable = (!is_disabled).then_some(TRUE);
    let mut keep_shift = shift;
    rsx! {
        div {
            class: class_or(class, ITEM_CLASS),
            "data-rac": "",
            role: "option",
            "aria-disabled": flag(is_disabled),
            "aria-selected": bool_text(is_selected),
            aria_labelledby: state.pending_id(&label_id),
            aria_describedby: state.pending_id(&description_id),
            tabindex: tab_index_of(is_disabled, is_focused_key),
            "data-collection": state.collection_id.cloned(),
            "data-key": key.cloned(),
            "data-react-aria-pressable": pressable,
            id: element_id,
            "data-selected": flag(is_selected),
            "data-disabled": flag(is_disabled),
            "data-selection-mode": mode.as_str(),
            "data-hovered": flag(hover.is_hovered()),
            "data-focused": flag(ring.is_focused()),
            "data-focus-visible": flag(ring.is_focus_visible()),
            "data-pressed": flag(press.is_pressed()),
            "data-ndekoui-aria": item_mark,
            onfocus: move |_| {
                ring.focus();
                let mut focused = state.focused;
                focused.set(Some(key.cloned()));
            },
            onblur: move |_| ring.blur(),
            onpointerdown: move |event: PointerEvent| keep_shift.set(event.modifiers().shift()),
            onkeydown: move |event: KeyboardEvent| keep_shift.set(event.modifiers().shift()),
            {render.call(is_selected)}
        }
    }
}

/// The id a section's header carries, which names the section.
#[derive(Clone, PartialEq)]
struct SectionHeading(String);

/// A group of options under a [`Header`] (`ListBoxSection`).
#[component]
pub fn ListBoxSection(
    /// The section's class; `react-aria-ListBoxSection` when left out.
    #[props(into)]
    class: Option<String>,
    /// The header and the options.
    children: Element,
) -> Element {
    let heading_id = use_aria_id();
    let provided = heading_id.clone();
    use_context_provider(|| SectionHeading(provided));
    rsx! {
        section {
            class: class_or(class, SECTION_CLASS),
            "data-rac": "",
            role: "group",
            aria_labelledby: heading_id,
            {children}
        }
    }
}

/// The title of a [`ListBoxSection`] (`Header`).
#[component]
pub fn Header(
    /// The header's class; `react-aria-Header` when left out.
    #[props(into)]
    class: Option<String>,
    /// The title.
    children: Element,
) -> Element {
    let heading = use_context::<SectionHeading>();
    rsx! {
        header { class: class_or(class, HEADER_CLASS), id: heading.0, role: "presentation", {children} }
    }
}

/// A line between the options or the sections of a list (`Separator`).
#[component]
pub fn Separator(
    /// The separator's class; `react-aria-Separator` when left out.
    #[props(into)]
    class: Option<String>,
) -> Element {
    rsx! {
        div { role: "separator", class: class_or(class, SEPARATOR_CLASS) }
    }
}
