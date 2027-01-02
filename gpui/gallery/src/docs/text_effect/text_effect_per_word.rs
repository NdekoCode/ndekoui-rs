use ndekoui_gpui::prelude::*;

use crate::components::core::text_effect::{
    TextEffect, TextEffectAs, TextEffectPer, TextEffectPreset,
};

pub struct TextEffectPerWord {
    key: Key,
}

component!(TextEffectPerWord);
ndekoui_gpui::default_new!(TextEffectPerWord);

#[allow(dead_code)]
impl TextEffectPerWord {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectPerWord {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextEffect::new()
            .text("Animate your ideas with ndekoui")
            .per(TextEffectPer::Word)
            .r#as(TextEffectAs::H3)
            .preset(TextEffectPreset::Blur)
    }
}
