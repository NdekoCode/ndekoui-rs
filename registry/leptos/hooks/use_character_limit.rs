#![allow(dead_code, reason = "a project calls it where it draws one")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::character_limit::{fits_limit, js_length};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterLimitOptions {
    pub max_length: usize,
    pub initial_value: String,
}

#[derive(Clone, Copy)]
pub struct CharacterLimit {
    pub value: Signal<String>,
    pub character_count: Signal<usize>,
    pub max_length: usize,
    text: RwSignal<String>,
}

impl CharacterLimit {
    pub fn handle_change(&self, event: &ev::Event) {
        let next_value = event_target_value(event);
        let fits = fits_limit(&next_value, self.max_length);
        if fits {
            self.text.set(next_value);
        }
    }
}

pub fn use_character_limit(options: CharacterLimitOptions) -> CharacterLimit {
    let text = RwSignal::new(options.initial_value);
    let character_count = Signal::derive(move || text.with(|value| js_length(value)));
    CharacterLimit {
        value: text.into(),
        character_count,
        max_length: options.max_length,
        text,
    }
}
