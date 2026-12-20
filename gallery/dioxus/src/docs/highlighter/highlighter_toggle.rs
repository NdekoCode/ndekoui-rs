//! The edits that show and hide of ndekoui's Highlighter page, as
//! `app/docs/highlighter/highlighter-toggle.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterAction, HighlighterTone};
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn button_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide the edits";
    }
    "Show the edits"
}

#[component]
pub fn HighlighterToggle() -> Element {
    let mut is_shown = use_signal(|| false);
    let shown = is_shown();

    rsx! {
        div { class: "flex max-w-sm flex-col items-start gap-5",
            p { class: "text-foreground text-base leading-relaxed",
                "The launch moves from "
                Highlighter {
                    action: HighlighterAction::Strike,
                    tone: HighlighterTone::Destructive,
                    show: shown,
                    "Thursday"
                }
                " to "
                Highlighter { action: HighlighterAction::Box, show: shown, delay: 0.3, "Friday at 10:00" }
                ", after the pricing review."
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                aria_pressed: "{shown}",
                onclick: move |_| is_shown.toggle(),
                WordRoll { text: button_label_of(shown) }
            }
        }
    }
}
