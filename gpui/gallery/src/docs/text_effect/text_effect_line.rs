use ndekoui_gpui::motion::Look as LetterLook;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectVariants};

const TEXT: &str = "now live on ndekoui!\nnow live on ndekoui!\nnow live on ndekoui!";

pub struct TextEffectPerLine {
    key: Key,
}

component!(TextEffectPerLine);
ndekoui_gpui::default_new!(TextEffectPerLine);

#[allow(dead_code)]
impl TextEffectPerLine {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectPerLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let variants = TextEffectVariants {
            hidden: vec![LetterLook {
                opacity: Some(0.0),
                y: Some(40.0),
                ..LetterLook::NONE
            }],
            visible: LetterLook {
                opacity: Some(1.0),
                y: Some(0.0),
                ..LetterLook::NONE
            },
            stagger: Some(0.2),
            ..TextEffectVariants::default()
        };

        TextEffect::new()
            .text(TEXT)
            .per(TextEffectPer::Line)
            .segment_wrapper_look(Look::new().overflow_hidden().block())
            .variants(variants)
    }
}
