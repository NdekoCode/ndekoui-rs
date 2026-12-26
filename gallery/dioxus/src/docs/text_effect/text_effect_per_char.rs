use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectPreset};
use dioxus::prelude::*;

#[component]
pub fn TextEffectPerChar() -> Element {
    rsx! {
        TextEffect {
            text: "Animate your ideas with ndekoui",
            per: TextEffectPer::Char,
            preset: TextEffectPreset::Fade,
        }
    }
}
