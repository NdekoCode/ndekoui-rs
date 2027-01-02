use ndekoui_gpui::prelude::*;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectPreset};

pub struct TextEffectPerChar {
    key: Key,
}

component!(TextEffectPerChar);
ndekoui_gpui::default_new!(TextEffectPerChar);

#[allow(dead_code)]
impl TextEffectPerChar {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectPerChar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextEffect::new()
            .text("Animate your ideas with ndekoui")
            .per(TextEffectPer::Char)
            .preset(TextEffectPreset::Fade)
    }
}
