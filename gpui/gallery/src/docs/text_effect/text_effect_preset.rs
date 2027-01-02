use ndekoui_gpui::prelude::*;

use crate::components::core::text_effect::{
    TextEffect, TextEffectAs, TextEffectPer, TextEffectPreset,
};

pub struct TextEffectWithPreset {
    key: Key,
}

component!(TextEffectWithPreset);
ndekoui_gpui::default_new!(TextEffectWithPreset);

#[allow(dead_code)]
impl TextEffectWithPreset {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectWithPreset {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextEffect::new()
            .text("Animate your ideas with ndekoui")
            .per(TextEffectPer::Word)
            .r#as(TextEffectAs::H3)
            .preset(TextEffectPreset::Slide)
    }
}
