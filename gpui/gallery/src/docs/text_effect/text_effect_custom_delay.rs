use ndekoui_gpui::motion::Look as LetterLook;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_effect::{
    TextEffect, TextEffectPer, TextEffectPreset, TextEffectVariants,
};

pub struct TextEffectWithCustomDelay {
    key: Key,
}

component!(TextEffectWithCustomDelay);
ndekoui_gpui::default_new!(TextEffectWithCustomDelay);

#[allow(dead_code)]
impl TextEffectWithCustomDelay {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectWithCustomDelay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let variants = TextEffectVariants {
            hidden: vec![LetterLook {
                opacity: Some(0.0),
                rotate_x: Some(90.0),
                y: Some(10.0),
                ..LetterLook::NONE
            }],
            visible: LetterLook {
                opacity: Some(1.0),
                rotate_x: Some(0.0),
                y: Some(0.0),
                ..LetterLook::NONE
            },
            stagger: Some(0.05),
            ..TextEffectVariants::default()
        };

        div()
            .look(Look::new().flex().flex_col().gap_y_0())
            .child(
                TextEffect::new()
                    .text("Animate your ideas")
                    .per(TextEffectPer::Char)
                    .delay(0.5)
                    .variants(variants),
            )
            .child(
                TextEffect::new()
                    .text("with")
                    .per(TextEffectPer::Char)
                    .delay(1.5),
            )
            .child(
                TextEffect::new()
                    .look(Look::new().pt_12().text_xs().line_height(rems(1.0)))
                    .text("(and delay!)")
                    .per(TextEffectPer::Char)
                    .delay(2.5)
                    .preset(TextEffectPreset::Blur),
            )
    }
}
