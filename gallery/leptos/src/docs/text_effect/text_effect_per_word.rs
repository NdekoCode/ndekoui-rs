//! `app/docs/text-effect/text-effect-per-word.tsx` of ndekoui.

use crate::components::core::text_effect::{
    TextEffect, TextEffectAs, TextEffectPer, TextEffectPreset,
};
use leptos::prelude::*;

#[component]
pub fn TextEffectPerWord() -> impl IntoView {
    view! {
    <TextEffect text="Animate your ideas with ndekoui" per=TextEffectPer::Word r#as=TextEffectAs::H3 preset=TextEffectPreset::Blur />
        }
}
