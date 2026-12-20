//! `app/docs/text-effect/text-effect-preset.tsx` of ndekoui.

use crate::components::core::text_effect::{
    TextEffect, TextEffectAs, TextEffectPer, TextEffectPreset,
};
use dioxus::prelude::*;

#[component]
pub fn TextEffectWithPreset() -> Element {
    rsx! {
        TextEffect {
            text: "Animate your ideas with ndekoui",
            per: TextEffectPer::Word,
            r#as: TextEffectAs::H3,
            preset: TextEffectPreset::Slide,
        }
    }
}
