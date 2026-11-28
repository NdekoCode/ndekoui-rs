//! A text field with a length limit, as ndekoui's `useCharacterLimit`: the
//! text, its length, and a change handler that refuses a text past the
//! limit.

#![allow(dead_code, reason = "a project calls it where it draws one")]

use dioxus::prelude::*;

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
#[derive(Clone, Copy, PartialEq)]
pub struct CharacterLimit {
    /// The text.
    pub value: Signal<String>,
    /// How many characters the text holds.
    pub character_count: Memo<usize>,
    /// The most characters the field takes.
    pub max_length: usize,
}

impl CharacterLimit {
    /// Takes the field's new text when it fits the limit. For the field's
    /// `oninput`.
    pub fn handle_change(&self, event: &FormEvent) {
        let next_value = event.value();
        let next_length = js_length(&next_value);
        let fits_limit = next_length <= self.max_length;
        if fits_limit {
            let mut value = self.value;
            value.set(next_value);
        }
    }
}

/// A string's length as JavaScript counts it, in UTF-16 code units.
fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// A field limited to `options.max_length` characters.
pub fn use_character_limit(options: CharacterLimitOptions) -> CharacterLimit {
    let value = use_signal(|| options.initial_value.clone());
    let character_count = use_memo(move || js_length(&value.read()));
    CharacterLimit {
        value,
        character_count,
        max_length: options.max_length,
    }
}
