//! `app/docs/text-roll/text-roll-custom-variants.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::Look;

use crate::components::core::text_roll::{TextRoll, TextRollFace, TextRollVariants};

const VARIANTS: TextRollVariants = TextRollVariants {
    enter: TextRollFace {
        initial: Look {
            rotate_x: Some(0.0),
            filter: Some("blur(0px)"),
            ..Look::NONE
        },
        animate: Look {
            rotate_x: Some(90.0),
            filter: Some("blur(2px)"),
            ..Look::NONE
        },
    },
    exit: TextRollFace {
        initial: Look {
            rotate_x: Some(90.0),
            filter: Some("blur(2px)"),
            ..Look::NONE
        },
        animate: Look {
            rotate_x: Some(0.0),
            filter: Some("blur(0px)"),
            ..Look::NONE
        },
    },
};

#[component]
pub fn TextRollCustomVariants() -> Element {
    rsx! {
        TextRoll {
            text: "ndekoui",
            class: "text-foreground text-4xl",
            variants: VARIANTS,
        }
    }
}
