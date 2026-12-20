//! `app/docs/text-effect/text-effect-exit.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::motion::Look;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectVariants};

const TOGGLE_MS: u64 = 2000;

#[component]
pub fn TextEffectWithExit() -> Element {
    let mut trigger = use_signal(|| true);
    use_cleanup_effect(move || {
        let timer = start_interval(move || trigger.toggle(), TOGGLE_MS);
        on_cleanup(move || timer.clear());
    });
    let variants = TextEffectVariants {
        hidden: vec![Look {
            opacity: Some(0.0),
            filter: Some("blur(10px) brightness(0%)"),
            y: Some(0.0),
            ..Look::NONE
        }],
        visible: Look {
            opacity: Some(1.0),
            filter: Some("blur(0px) brightness(100%)"),
            y: Some(0.0),
            ..Look::NONE
        },
        exit: Look {
            opacity: Some(0.0),
            filter: Some("blur(10px) brightness(0%)"),
            y: Some(-30.0),
            ..Look::NONE
        },
        stagger: Some(0.01),
        ..TextEffectVariants::default()
    };

    rsx! {
        TextEffect {
            text: "Animate your ideas with ndekoui",
            class: "inline-flex",
            per: TextEffectPer::Char,
            variants,
            trigger: trigger(),
        }
    }
}
