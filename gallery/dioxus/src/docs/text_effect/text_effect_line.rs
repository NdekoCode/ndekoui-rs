//! `app/docs/text-effect/text-effect-line.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::Look;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectVariants};

const TEXT: &str = "now live on ndekoui!\nnow live on ndekoui!\nnow live on ndekoui!";

#[component]
pub fn TextEffectPerLine() -> Element {
    let variants = TextEffectVariants {
        hidden: vec![Look {
            opacity: Some(0.0),
            y: Some(40.0),
            ..Look::NONE
        }],
        visible: Look {
            opacity: Some(1.0),
            y: Some(0.0),
            ..Look::NONE
        },

        stagger: Some(0.2),
        ..TextEffectVariants::default()
    };

    rsx! {
        TextEffect {
            text: TEXT,
            per: TextEffectPer::Line,
            segment_wrapper_class: "overflow-hidden block",
            variants,
        }
    }
}
