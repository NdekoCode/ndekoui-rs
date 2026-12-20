//! `app/docs/spinning-text/spinning-text-custom-variants.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Look, Transition};

use crate::components::core::spinning_text::{SpinningText, SpinningTextVariants};

const TURN: Transition = Transition::spring(6.0, 0.0);

const VARIANTS: SpinningTextVariants = SpinningTextVariants {
    hidden: Look {
        opacity: Some(0.0),
        filter: Some("blur(4px)"),
        ..Look::NONE
    },
    visible: Look {
        opacity: Some(1.0),
        filter: Some("blur(0px)"),
        ..Look::NONE
    },
    stagger: 0.03,
};

#[component]
pub fn SpinningTextCustomVariants() -> Element {
    rsx! {
        SpinningText {
            text: "pre-order • pre-order • pre-order • ",
            radius: 5.5,
            font_size: 1.0,
            style: "opacity:1",
            transition: TURN,
            variants: VARIANTS,
            class: "text-foreground font-[450]",
        }
    }
}
