//! `app/docs/text-effect/text-effect-exit.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::motion::Look;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectVariants};

const TOGGLE_MS: u64 = 2000;

#[component]
pub fn TextEffectWithExit() -> impl IntoView {
    let trigger = RwSignal::new(true);
    Effect::new(move |_| {
        let timer = start_interval(move || trigger.update(|shown| *shown = !*shown), TOGGLE_MS);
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

    view! { <TextEffect text="Animate your ideas with ndekoui" class="inline-flex" per=TextEffectPer::Char variants=variants trigger=trigger /> }
}
