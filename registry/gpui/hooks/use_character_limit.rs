#![allow(dead_code, reason = "a project calls it where it draws one")]

use ndekoui_gpui::character_limit::{fits_limit, js_length};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterLimitOptions {
    pub max_length: usize,
    pub initial_value: String,
}

#[derive(Clone, Copy, PartialEq)]
pub struct CharacterLimit {
    pub value: Signal<String>,
    pub character_count: Memo<usize>,
    pub max_length: usize,
}

impl CharacterLimit {
    pub fn handle_change(&self, event: &FormEvent) {
        let next_value = &event.value();
        let fits = fits_limit(next_value, self.max_length);
        if fits {
            self.value.set(next_value.to_string());
        }
    }
}

#[track_caller]
pub fn use_character_limit(
    window: &mut Window,
    cx: &mut App,
    options: CharacterLimitOptions,
) -> CharacterLimit {
    let value = use_signal(window, cx, || options.initial_value);
    let character_count = use_memo(window, cx, move || js_length(&value.read()));
    CharacterLimit {
        value,
        character_count,
        max_length: options.max_length,
    }
}
