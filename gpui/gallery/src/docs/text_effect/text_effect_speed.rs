use ndekoui_gpui::prelude::*;

use crate::components::core::text_effect::{TextEffect, TextEffectPreset};

pub struct TextEffectSpeed {
    key: Key,
}

component!(TextEffectSpeed);
ndekoui_gpui::default_new!(TextEffectSpeed);

#[allow(dead_code)]
impl TextEffectSpeed {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectSpeed {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextEffect::new()
            .text("Animate your ideas with ndekoui.")
            .preset(TextEffectPreset::FadeInBlur)
            .speed_reveal(1.1)
            .speed_segment(0.3)
    }
}
