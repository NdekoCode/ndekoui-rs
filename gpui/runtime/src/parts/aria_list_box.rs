//! A list of options that stays on the page: one or several are chosen in it.

use gpui::{Bounds, ClickEvent, FocusHandle, KeyDownEvent, Pixels, Role, ScrollHandle, canvas};
pub use ndekoui_core::aria_list_box::*;

use crate::control;
use crate::control::{FocusEvents, use_focus_events, use_focus_handle};
use crate::drawing::Roots;
use crate::keyboard::web_key;
use crate::layer::bring_into_view;
use crate::prelude::*;
use crate::time::wait_ms;

const SEARCH_RESET_MS: u64 = 1000;

type RenderOption = Callback<bool, Roots>;

#[derive(Clone)]
struct Entry {
    option: ListOption,
    focus: FocusHandle,
}

/// Provided by the list to its options.
#[derive(Clone, Copy)]
struct ListBoxScope {
    entries: CopyValue<Vec<Entry>>,
    selection: Signal<ListSelection>,
    focused: Signal<Option<String>>,
    scroll: CopyValue<ScrollHandle>,
    /// The option that the keys have reached, until the list has scrolled to it.
    reached: CopyValue<Option<String>>,
    search: CopyValue<String>,
    search_count: CopyValue<u64>,
}

impl ListBoxScope {
    fn join(self, entry: Entry) {
        let mut entries = self.entries.write();
        let place = entries
            .iter()
            .position(|known| known.option.key == entry.option.key);
        match place {
            Some(place) => entries[place] = entry,
            None => entries.push(entry),
        }
    }

    fn leave(self, key: &str) {
        if let Ok(mut entries) = self.entries.try_write() {
            entries.retain(|entry| entry.option.key != key);
        }
    }

    fn options(self) -> Vec<ListOption> {
        let entries = self.entries.peek();
        let options = entries.iter().map(|entry| entry.option.clone());
        options.collect()
    }

    fn entry_key(self) -> Option<String> {
        let focused = self.focused.peek().clone();
        if focused.is_some() {
            return focused;
        }
        let options = self.options();
        let first_selected = self.selection.peek().first_selected(&options);
        first_selected.or_else(|| first_key(&options))
    }

    fn focus_key(self, key: String) {
        let entries = self.entries.peek();
        let entry = entries.iter().find(|entry| entry.option.key == key);
        let focus = entry.map(|entry| entry.focus.clone());
        drop(entries);
        self.focused.set(Some(key.clone()));
        self.reached.set(Some(key));
        if let Some(focus) = focus {
            control::focus(&focus);
        }
    }

    fn select(self, key: &str, extends: bool) {
        let options = self.options();
        self.selection
            .with_mut(|selection| selection.select(&options, key, extends));
    }

    fn type_search(self, character: &str) {
        let mut search = self.search.peek().clone();
        search.push_str(character);
        let options = self.options();
        let focused = self.focused.peek().clone();
        let from_focused = key_for_search(&options, focused.as_deref(), &search);
        let found = from_focused.or_else(|| key_for_search(&options, None, &search));
        self.search.set(search);
        if let Some(found) = found {
            self.focus_key(found);
        }
        let run = self.search_count.get() + 1;
        self.search_count.set(run);
        spawn(async move {
            wait_ms(SEARCH_RESET_MS).await;
            let current = self.search_count.try_peek().map(|count| *count);
            let is_current = current == Ok(run);
            if is_current {
                self.search.set(String::new());
            }
        });
    }

    fn press_key(self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let key = web_key(&event.keystroke);
        let modifiers = event.keystroke.modifiers;
        let control = modifiers.secondary(cx);
        let mode = self.selection.peek().mode();
        let options = self.options();
        if let Some(action) = list_key(&key) {
            window.prevent_default();
            cx.stop_propagation();
            let focused = self.focused.peek().clone();
            let Some(moved) = moved_key(&options, focused.as_deref(), action) else {
                return;
            };
            self.focus_key(moved.clone());
            if move_extends(action, modifiers.shift, control, mode) {
                self.selection
                    .with_mut(|selection| selection.extend(&options, &moved));
            }
            return;
        }
        if key == "Escape" {
            let has_selection = !self.selection.peek().is_empty();
            if has_selection {
                window.prevent_default();
                cx.stop_propagation();
                self.selection.with_mut(|selection| selection.clear());
            }
            return;
        }
        let is_letter_a = key.eq_ignore_ascii_case("a");
        let is_multiple = mode == SelectionMode::Multiple;
        let selects_all = is_letter_a && control && is_multiple;
        if selects_all {
            window.prevent_default();
            self.selection
                .with_mut(|selection| selection.select_all(&options));
            return;
        }
        let has_modifier = modifiers.control || modifiers.platform || modifiers.alt;
        if is_search_key(&key, has_modifier) {
            self.type_search(&key);
        }
    }

    fn reveal(self, key: &str, bounds: Bounds<Pixels>, window: &Window) {
        let is_reached = self.reached.peek().as_deref() == Some(key);
        if !is_reached {
            return;
        }
        self.reached.set(None);
        bring_into_view(&self.scroll.get(), bounds, window);
    }
}

control! {
    ListBox as "list-box" {
        props {
            selection_mode: SelectionMode = SelectionMode::default(),
            default_selected_keys: Vec<&'static str> = Vec::new(),
        }
    }
}

impl RenderOnce for ListBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = self.selection_mode;
        let selected_keys = self.default_selected_keys;
        let scope = ListBoxScope {
            entries: use_hook(window, cx, || CopyValue::new(Vec::new())),
            selection: use_signal(window, cx, || {
                let keys = selected_keys.iter().map(ToString::to_string);
                ListSelection::new(mode, keys.collect())
            }),
            focused: use_signal(window, cx, || None),
            scroll: use_hook(window, cx, || CopyValue::new(ScrollHandle::new())),
            reached: use_hook(window, cx, || CopyValue::new(None)),
            search: use_hook(window, cx, || CopyValue::new(String::new())),
            search_count: use_hook(window, cx, || CopyValue::new(0)),
        };
        let held_focus = use_focus_handle(window, cx);
        let events = FocusEvents {
            on_focus: Some(Callback::new(move |()| {
                if let Some(key) = scope.entry_key() {
                    scope.focus_key(key);
                }
            })),
            on_blur: None,
            on_mounted: None,
        };
        use_focus_events(window, cx, &held_focus, events);
        // Once an option has had the focus, Tab goes back to it and not to the list.
        let is_stop = scope.focused.get().is_none();
        let focus = self.attributes.focus_of(window, cx, &held_focus, is_stop);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::ListBox);
        let list = attributes
            .draw(self.look)
            .data("orientation=vertical", true)
            .track_focus(&focus)
            .track_scroll(&scope.scroll.get())
            .on_key_down(move |event, window, cx| scope.press_key(event, window, cx))
            .children(self.children);
        provide(scope, list)
    }
}

control! {
    /// `render` draws the option, and hears whether it is chosen. Its `id` is its key.
    ListBoxItem as "list-box-item" {
        props { is_disabled: bool = false }
        options { render: RenderOption }
        texts { text_value }
    }
}

impl RenderOnce for ListBoxItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<ListBoxScope>(window, cx);
        let key = self.attributes.name().unwrap_or_default().to_string();
        let held_focus = use_focus_handle(window, cx);
        let is_hovered = use_signal(window, cx, || false);
        let text = self.text_value.unwrap_or_default();
        scope.join(Entry {
            option: ListOption {
                key: key.clone(),
                text: text.to_string(),
                is_disabled: self.is_disabled,
            },
            focus: held_focus.clone(),
        });
        let left_key = key.clone();
        use_drop(window, cx, move || scope.leave(&left_key));
        let focused_key = key.clone();
        let events = FocusEvents {
            on_focus: Some(Callback::new(move |()| {
                scope.focused.set(Some(focused_key.clone()));
            })),
            on_blur: None,
            on_mounted: None,
        };
        use_focus_events(window, cx, &held_focus, events);

        let is_enabled = !self.is_disabled;
        let is_selected = scope.selection.read().is_selected(&key);
        let is_stop = scope.focused.get().as_deref() == Some(key.as_str());
        let is_focused = held_focus.is_focused(window);
        let is_focus_visible = is_focused && window.last_input_was_keyboard();
        let focus = self
            .attributes
            .focus_of(window, cx, &held_focus, is_stop && is_enabled);
        let drawn = self.render.map(|render| render.call(is_selected));
        let content = drawn.into_iter().flatten();
        let probed_key = key.clone();
        let probe = canvas(
            move |bounds, window, _| scope.reveal(&probed_key, bounds, window),
            |_, (), _, _| {},
        );
        let pressed_key = key.clone();
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::ListBoxOption);
        attributes.set_default_label(Some(text));
        attributes
            .draw(cn([Look::new().relative(), self.look]))
            .aria_selected(is_selected)
            .data("selected", is_selected)
            .data("aria-selected", is_selected)
            .data("disabled", self.is_disabled)
            .data("hovered", is_enabled && is_hovered.get())
            .data("focused", is_focused)
            .data("focus-visible", is_focus_visible)
            .when(is_enabled, |option| {
                option
                    .track_focus(&focus)
                    .on_hover(move |is_over, _, _| is_hovered.set(*is_over))
                    .on_click(move |event: &ClickEvent, _, _| {
                        let is_key = matches!(event, ClickEvent::Keyboard(_));
                        if !is_key {
                            scope.select(&pressed_key, event.modifiers().shift);
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        let pressed = event.keystroke.key.as_str();
                        let is_press = pressed == "enter" || pressed == "space";
                        if is_press {
                            window.prevent_default();
                            cx.stop_propagation();
                            scope.select(&key, event.keystroke.modifiers.shift);
                        }
                    })
            })
            .child(probe.absolute().inset(px(0.0)))
            .children(content)
    }
}

control! { ListBoxSection as "list-box-section" {} }

impl RenderOnce for ListBoxSection {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Group);
        attributes.draw(self.look).children(self.children)
    }
}

control! { Header as "list-box-header" {} }

impl RenderOnce for Header {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes.draw(self.look).children(self.children)
    }
}

control! { Separator as "list-box-separator" {} }

impl RenderOnce for Separator {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Splitter);
        attributes.draw(self.look)
    }
}
