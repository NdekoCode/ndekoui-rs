//! The state and the keyboard of a list drawn inline: the focus stays on
//! the trigger, which names the highlighted row with
//! `aria-activedescendant`. The caller holds the open state and the
//! highlight, so a demonstration can drive them.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::dismiss::{DismissOptions, use_dismiss};
use ndekoui_leptos::use_id;

use super::inline_listbox::{ListOption, next_highlight_of, option_id_of};

/// What drives the list.
#[derive(Clone, Copy)]
pub struct InlineListboxControl {
    pub options: &'static [ListOption],
    pub value: Signal<&'static str>,
    pub on_value_change: Callback<&'static str>,
    pub open: Signal<bool>,
    pub on_open_change: Callback<bool>,
    pub highlighted: Signal<Option<&'static str>>,
    pub on_highlighted_change: Callback<Option<&'static str>>,
}

/// The list's state, read by its trigger and its rows.
#[derive(Clone, Copy)]
pub struct InlineListboxState {
    control: InlineListboxControl,
    list_id: StoredValue<String>,
    own_highlighted: RwSignal<Option<&'static str>>,
}

fn id_when_open(is_open: bool, id: Option<String>) -> Option<String> {
    if is_open {
        return id;
    }
    None
}

fn is_activation_key(key: &str) -> bool {
    key == "Enter" || key == " "
}

fn is_vertical_arrow(key: &str) -> bool {
    key == "ArrowDown" || key == "ArrowUp"
}

impl InlineListboxState {
    pub fn list_id(&self) -> String {
        self.list_id.get_value()
    }

    pub fn is_open(&self) -> bool {
        self.control.open.get()
    }

    /// The highlighted row: the caller's, else the list's own.
    pub fn active_value(&self) -> Option<&'static str> {
        let highlighted = self.control.highlighted.get();
        highlighted.or_else(|| self.own_highlighted.get())
    }

    pub fn controls_id(&self) -> Option<String> {
        let list_id = self.list_id();
        id_when_open(self.is_open(), Some(list_id))
    }

    pub fn active_id(&self) -> Option<String> {
        let list_id = self.list_id();
        let active = self.active_value();
        let option_id = active.map(|value| option_id_of(&list_id, value));
        id_when_open(self.is_open(), option_id)
    }

    fn change_open(&self, next: bool) {
        self.control.on_open_change.run(next);
    }

    pub fn change_highlight(&self, next: Option<&'static str>) {
        self.own_highlighted.set(next);
        self.control.on_highlighted_change.run(next);
    }

    pub fn close(&self) {
        self.change_open(false);
        self.change_highlight(None);
    }

    pub fn open_around(&self) {
        let value = self.control.value.get_untracked();
        self.change_highlight(Some(value));
        self.change_open(true);
    }

    pub fn pick(&self, next: &'static str) {
        self.control.on_value_change.run(next);
        self.close();
    }

    pub fn handle_key(&self, event: &KeyboardEvent) {
        let key = event.key();
        let is_activation = is_activation_key(&key);
        let is_arrow = is_vertical_arrow(&key);
        let is_open = self.control.open.get_untracked();
        if !is_open {
            let opens_list = is_activation || is_arrow;
            if opens_list {
                event.prevent_default();
                self.open_around();
            }
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            self.close();
            return;
        }
        if key == "Tab" {
            self.close();
            return;
        }
        let value = self.control.value.get_untracked();
        let highlighted = self.control.highlighted.get_untracked();
        let own_highlighted = self.own_highlighted.get_untracked();
        let active = highlighted.or(own_highlighted);
        let current = active.unwrap_or(value);
        if is_activation {
            event.prevent_default();
            self.pick(current);
            return;
        }
        let next = next_highlight_of(self.control.options, Some(current), &key);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        self.change_highlight(Some(next));
    }
}

/// The list's state; a press outside `root` closes it.
pub fn use_inline_listbox(
    control: InlineListboxControl,
    root: Signal<Option<Element>, LocalStorage>,
) -> InlineListboxState {
    let state = InlineListboxState {
        control,
        list_id: StoredValue::new(use_id()),
        own_highlighted: RwSignal::new(None),
    };
    let on_dismiss = Callback::new(move |_| state.close());
    use_dismiss(DismissOptions {
        open: control.open,
        popup: root,
        escape_key: Signal::stored(false),
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    state
}
