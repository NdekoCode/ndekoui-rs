#![allow(dead_code, reason = "a project calls it where it draws one")]

use dioxus::prelude::*;
use ndekoui_dioxus::character_limit::{fits_limit, js_length};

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
        let next_value = event.value();
        let fits = fits_limit(&next_value, self.max_length);
        if fits {
            let mut value = self.value;
            value.set(next_value);
        }
    }
}

pub fn use_character_limit(options: CharacterLimitOptions) -> CharacterLimit {
    let value = use_signal(|| options.initial_value.clone());
    let character_count = use_memo(move || js_length(&value.read()));
    CharacterLimit {
        value,
        character_count,
        max_length: options.max_length,
    }
}
