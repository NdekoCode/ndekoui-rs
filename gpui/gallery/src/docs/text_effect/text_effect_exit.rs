use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::motion::Look as LetterLook;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_effect::{TextEffect, TextEffectPer, TextEffectVariants};

const TOGGLE_MS: u64 = 2000;

pub struct TextEffectWithExit {
    key: Key,
}

component!(TextEffectWithExit);
ndekoui_gpui::default_new!(TextEffectWithExit);

#[allow(dead_code)]
impl TextEffectWithExit {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffectWithExit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let trigger = use_signal(window, cx, || true);
        use_cleanup_effect(window, cx, move || {
            let timer = start_interval(move || trigger.toggle(), TOGGLE_MS);
            on_cleanup(move || timer.clear());
        });
        let variants = TextEffectVariants {
            hidden: vec![LetterLook {
                opacity: Some(0.0),
                filter: Some("blur(10px) brightness(0%)"),
                y: Some(0.0),
                ..LetterLook::NONE
            }],
            visible: LetterLook {
                opacity: Some(1.0),
                filter: Some("blur(0px) brightness(100%)"),
                y: Some(0.0),
                ..LetterLook::NONE
            },
            exit: LetterLook {
                opacity: Some(0.0),
                filter: Some("blur(10px) brightness(0%)"),
                y: Some(-30.0),
                ..LetterLook::NONE
            },
            stagger: Some(0.01),
            ..TextEffectVariants::default()
        };

        TextEffect::new()
            .look(Look::new().flex())
            .text("Animate your ideas with ndekoui")
            .per(TextEffectPer::Char)
            .variants(variants)
            .trigger(trigger())
    }
}
