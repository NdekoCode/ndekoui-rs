//! The letter tile demo, as `app/kit/_demos/ai-live.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::letter_tile::LetterTile;

/// A lettered choice of the demo.
#[derive(Clone, Copy)]
struct Choice {
    letter: &'static str,
    text: &'static str,
}

const CHOICES: [Choice; 3] = [
    Choice {
        letter: "A",
        text: "Ship on Friday",
    },
    Choice {
        letter: "B",
        text: "Ship after the review",
    },
    Choice {
        letter: "C",
        text: "Hold the release",
    },
];

/// Three lettered choices.
#[component]
pub fn LetterTileDemo() -> Element {
    rsx! {
        ul { class: "flex flex-col gap-2 text-[13px]",
            for choice in CHOICES {
                li { key: "{choice.letter}", class: "flex items-center gap-2",
                    LetterTile { initial: choice.letter }
                    "{choice.text}"
                }
            }
        }
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        LetterTileDemo {}
    }
}
