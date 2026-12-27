use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonVariant};

const LABEL: &str = "Start a project";

// NOTE: letters of these scripts join or stack, so each one alone in its own box loses its shape.
fn is_joined_script(letter: char) -> bool {
    let code = u32::from(letter);
    let is_arabic_to_myanmar = (0x0600..=0x109F).contains(&code);
    let is_khmer_to_mongolian = (0x1780..=0x18AF).contains(&code);
    let is_arabic_form_a = (0xFB50..=0xFDFF).contains(&code);
    let is_arabic_form_b = (0xFE70..=0xFEFF).contains(&code);
    let is_from_asia = is_arabic_to_myanmar || is_khmer_to_mongolian;
    let is_arabic_form = is_arabic_form_a || is_arabic_form_b;
    is_from_asia || is_arabic_form
}

fn rolling_pieces_of(label: &str) -> Vec<String> {
    let is_joined = label.chars().any(is_joined_script);
    if is_joined {
        return vec![label.to_string()];
    }
    label.chars().map(String::from).collect()
}

const LETTER_STAGGER_MS: i32 = 12;

const ROLL: &str = "transition-[translate] duration-300 ease-(--ease-out-strong) whitespace-pre";

fn letter_delay_of(index: i32) -> String {
    let delay = index * LETTER_STAGGER_MS;
    format!("transition-delay:{delay}ms")
}

#[component]
pub fn Button57() -> Element {
    let pieces = rolling_pieces_of(LABEL);
    rsx! {
        Button { variant: ButtonVariant::Outline, aria_label: LABEL,
            span { aria_hidden: "true", dir: "auto", class: "relative flex overflow-hidden",
                for (index, letter) in (0..).zip(pieces) {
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
