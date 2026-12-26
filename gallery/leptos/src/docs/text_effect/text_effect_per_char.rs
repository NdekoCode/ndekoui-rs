use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectPreset};
use leptos::prelude::*;

#[component]
pub fn TextEffectPerChar() -> impl IntoView {
    view! {
    <TextEffect text="Animate your ideas with ndekoui" per=TextEffectPer::Char preset=TextEffectPreset::Fade />
        }
}
