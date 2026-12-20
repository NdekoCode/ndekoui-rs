//! `app/docs/text-effect/text-effect-speed.tsx` of ndekoui.

use crate::components::core::text_effect::{TextEffect, TextEffectPreset};
use dioxus::prelude::*;

#[component]
pub fn TextEffectSpeed() -> Element {
    rsx! {
        TextEffect {
            text: "Animate your ideas with ndekoui.",
            preset: TextEffectPreset::FadeInBlur,
            speed_reveal: 1.1,
            speed_segment: 0.3,
        }
    }
}
