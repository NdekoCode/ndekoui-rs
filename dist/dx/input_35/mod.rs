use dioxus::prelude::*;
use ndekoui_dioxus::character_limit::js_length;

use self::parts::sliding_count::{SlidingCount, direction_of};
use crate::components::use_character_limit::{CharacterLimitOptions, use_character_limit};
use crate::components::field::{Field, FieldDescription, FieldLabel};
use crate::components::input::Input;

const MAX_LENGTH: usize = 8;

fn character_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "character";
    }
    "characters"
}

/// A short code field that counts down the characters left below it.
#[component]
pub fn Input35() -> Element {
    let mut direction = use_signal(|| -1.0);
    let limit = use_character_limit(CharacterLimitOptions {
        max_length: MAX_LENGTH,
        ..Default::default()
    });
    let character_count = (limit.character_count)();
    let characters_left = MAX_LENGTH.saturating_sub(character_count);
    let character_word = character_word_of(characters_left);
    let change_code = move |event: FormEvent| {
        let next_length = js_length(&event.value());
        let next_left = MAX_LENGTH.saturating_sub(next_length);
        let previous_count = *limit.character_count.peek();
        let previous = MAX_LENGTH.saturating_sub(previous_count);
        direction.set(direction_of(previous, next_left));
        limit.handle_change(&event);
    };
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Promo code" }
            Input {
                placeholder: "SPRING24",
                value: "{limit.value}",
                maxlength: MAX_LENGTH,
                oninput: change_code,
            }
            FieldDescription {
                span { class: "flex items-center gap-1", aria_hidden: "true",
                    span { class: "relative flex tabular-nums",
                        SlidingCount {
                            count: characters_left,
                            direction: direction(),
                            class: "flex",
                        }
                    }
                    "{character_word} left"
                }
                span { class: "sr-only", role: "status", "{characters_left} {character_word} left" }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
