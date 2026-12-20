use dioxus::prelude::*;
use ndekoui_dioxus::character_limit::js_length;
use ndekoui_dioxus::use_id;

use self::parts::sliding_count::{SlidingCount, direction_of};
use crate::components::use_character_limit::{CharacterLimitOptions, use_character_limit};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;

const MAX_LENGTH: usize = 50;

const COUNTER: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 end-0 flex items-center pe-2.5 text-xs tabular-nums peer-disabled:opacity-50";

/// A headline field whose character count rolls up or down inside it.
#[component]
pub fn Input34() -> Element {
    let counter_id = use_id();
    let mut direction = use_signal(|| 1.0);
    let limit = use_character_limit(CharacterLimitOptions {
        max_length: MAX_LENGTH,
        ..Default::default()
    });
    let character_count = (limit.character_count)();
    let change_headline = move |event: FormEvent| {
        let next_length = js_length(&event.value());
        let previous = *limit.character_count.peek();
        direction.set(direction_of(previous, next_length));
        limit.handle_change(&event);
    };
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Headline" }
            div { class: "relative",
                Input {
                    class: "peer pe-14",
                    placeholder: "Say what your team ships",
                    value: "{limit.value}",
                    maxlength: MAX_LENGTH,
                    aria_describedby: "{counter_id}",
                    oninput: change_headline,
                }
                span { class: COUNTER, aria_hidden: "true",
                    span { class: "relative flex",
                        SlidingCount {
                            count: character_count,
                            direction: direction(),
                            class: "flex",
                        }
                    }
                    "/{MAX_LENGTH}"
                }
                span { id: "{counter_id}", class: "sr-only", role: "status",
                    "{character_count} of {MAX_LENGTH} characters used"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
