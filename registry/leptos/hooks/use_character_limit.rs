//! A text field with a length limit, as ndekoui's `useCharacterLimit`: the
//! text, its length, and a change handler that refuses a text past the
//! limit.

#![allow(dead_code, reason = "a project calls it where it draws one")]

use leptos::ev;
use leptos::prelude::*;

/// The limit and the starting text of a field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterLimitOptions {
    /// The most characters the field takes, counted as JavaScript counts a
    /// string's length.
    pub max_length: usize,
    /// The text the field starts with.
    pub initial_value: String,
}

/// The field's text and its length, with its change handler.
#[derive(Clone, Copy)]
pub struct CharacterLimit {
    /// The text.
    pub value: Signal<String>,
    /// How many characters the text holds.
    pub character_count: Signal<usize>,
    /// The most characters the field takes.
    pub max_length: usize,
    text: RwSignal<String>,
}

impl CharacterLimit {
    /// Takes the field's new text when it fits the limit. For the field's
    /// `on:input`.
    pub fn handle_change(&self, event: &ev::Event) {
        let next_value = event_target_value(event);
        let next_length = js_length(&next_value);
        let fits_limit = next_length <= self.max_length;
        if fits_limit {
            self.text.set(next_value);
        }
    }
}

/// A string's length as JavaScript counts it, in UTF-16 code units.
fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// A field limited to `options.max_length` characters.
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
