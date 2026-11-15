use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonVariant};

const LABEL: &str = "Start a project";

const LETTER_STAGGER_MS: i32 = 12;

const ROLL: &str = "transition-[translate] duration-300 ease-(--ease-out-strong) whitespace-pre";

fn letter_delay_of(index: i32) -> String {
    let delay = index * LETTER_STAGGER_MS;
    format!("transition-delay:{delay}ms")
}

/// Each letter rolls up on hover and its copy rolls in from below, one after
/// the other.
#[component]
pub fn Button57() -> Element {
    rsx! {
        Button { variant: ButtonVariant::Outline, aria_label: LABEL,
            span { aria_hidden: "true", class: "relative flex overflow-hidden",
                for (index, letter) in (0..).zip(LABEL.chars()) {
                    span { key: "{index}", class: "relative flex flex-col",
                        span {
                            class: cn(&[ROLL, "group-hover/button:-translate-y-full"]),
                            style: letter_delay_of(index),
                            "{letter}"
                        }
                        span {
                            class: cn(&[ROLL, "absolute inset-x-0 top-full group-hover/button:-translate-y-full"]),
                            style: letter_delay_of(index),
                            "{letter}"
                        }
                    }
                }
            }
        }
    }
}
