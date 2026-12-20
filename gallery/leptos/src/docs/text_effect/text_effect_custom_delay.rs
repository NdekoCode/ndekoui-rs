//! `app/docs/text-effect/text-effect-custom-delay.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::motion::Look;

use crate::components::core::text_effect::{
    TextEffect, TextEffectPer, TextEffectPreset, TextEffectVariants,
};

#[component]
pub fn TextEffectWithCustomDelay() -> impl IntoView {
    let variants = TextEffectVariants {
        hidden: vec![Look {
            opacity: Some(0.0),
            rotate_x: Some(90.0),
            y: Some(10.0),
            ..Look::NONE
        }],
        visible: Look {
            opacity: Some(1.0),
            rotate_x: Some(0.0),
            y: Some(0.0),
            ..Look::NONE
        },

        stagger: Some(0.05),
        ..TextEffectVariants::default()
    };

    view! {
        <div class="flex flex-col space-y-0">
            <TextEffect text="Animate your ideas" per=TextEffectPer::Char delay=0.5 variants=variants />
            <TextEffect text="with" per=TextEffectPer::Char delay=1.5 />
            <TextEffect text="(and delay!)" per=TextEffectPer::Char delay=2.5 class="pt-12 text-xs" preset=TextEffectPreset::Blur />
        </div>
    }
}
