//! The state and the keyboard of a list drawn inline: the focus stays on
//! the trigger, which names the highlighted row with
//! `aria-activedescendant`. The caller holds the open state and the
//! highlight, so a demonstration can drive them.

use dioxus::prelude::*;
use ndekoui_dioxus::dismiss::{DismissOptions, Dismissal, use_dismiss};
use ndekoui_dioxus::use_id;

use super::inline_listbox::{ListOption, next_highlight_of, option_id_of};

/// What drives the list.
#[derive(Clone, Copy, PartialEq)]
pub struct InlineListboxControl {
    pub options: &'static [ListOption],
    pub value: &'static str,
    pub on_value_change: Callback<&'static str>,
    pub open: bool,
    pub on_open_change: Callback<bool>,
    pub highlighted: Option<&'static str>,
    pub on_highlighted_change: Callback<Option<&'static str>>,
}

/// The list's state, read by its trigger and its rows.
#[derive(Clone, Copy)]
pub struct InlineListboxState {
    control: InlineListboxControl,
    list_id: Signal<String>,
    own_highlighted: Signal<Option<&'static str>>,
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
        self.list_id.cloned()
    }

    pub fn is_open(&self) -> bool {
        self.control.open
    }

    /// The highlighted row: the caller's, else the list's own.
    pub fn active_value(&self) -> Option<&'static str> {
        let own_highlighted = *self.own_highlighted.peek();
        self.control.highlighted.or(own_highlighted)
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
        self.control.on_open_change.call(next);
    }

    pub fn change_highlight(&self, next: Option<&'static str>) {
        let mut own_highlighted = self.own_highlighted;
        own_highlighted.set(next);
        self.control.on_highlighted_change.call(next);
    }

    pub fn close(&self) {
        self.change_open(false);
        self.change_highlight(None);
    }

    pub fn open_around(&self) {
        self.change_highlight(Some(self.control.value));
        self.change_open(true);
    }

    pub fn pick(&self, next: &'static str) {
        self.control.on_value_change.call(next);
        self.close();
    }

    pub fn handle_key(&self, event: &KeyboardEvent) {
        let key = event.key().to_string();
        let is_activation = is_activation_key(&key);
        let is_arrow = is_vertical_arrow(&key);
        if !self.control.open {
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
        let active = self.active_value();
        let current = active.unwrap_or(self.control.value);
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

/// The list's state; a press outside the element `root_id` closes it.
pub fn use_inline_listbox(
    control: InlineListboxControl,
    root_id: Option<String>,
) -> InlineListboxState {
    let id = use_id();
    let list_id = use_signal(|| id);
    let own_highlighted = use_signal(|| None);
    let state = InlineListboxState {
        control,
        list_id,
        own_highlighted,
    };
    let on_dismiss = use_callback(move |_dismissal: Dismissal| state.close());
    use_dismiss(DismissOptions {
        open: control.open,
        popup_id: root_id,
        escape_key: false,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    state
}
