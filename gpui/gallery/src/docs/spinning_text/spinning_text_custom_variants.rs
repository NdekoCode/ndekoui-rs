use ndekoui_gpui::motion::Look as LetterLook;
use ndekoui_gpui::motion::Transition;
use ndekoui_gpui::prelude::*;

use crate::components::core::spinning_text::{SpinningText, SpinningTextVariants};

const TURN: Transition = Transition::spring(6.0, 0.0);

const VARIANTS: SpinningTextVariants = SpinningTextVariants {
    hidden: LetterLook {
        opacity: Some(0.0),
        filter: Some("blur(4px)"),
        ..LetterLook::NONE
    },
    visible: LetterLook {
        opacity: Some(1.0),
        filter: Some("blur(0px)"),
        ..LetterLook::NONE
    },
    stagger: 0.03,
};

pub struct SpinningTextCustomVariants {
    key: Key,
}

component!(SpinningTextCustomVariants);
ndekoui_gpui::default_new!(SpinningTextCustomVariants);

#[allow(dead_code)]
impl SpinningTextCustomVariants {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpinningTextCustomVariants {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        SpinningText::new()
            .look(cn([
                Look::new().opacity(1.0),
                Look::new()
                    .text_color(theme().foreground)
                    .font_weight(FontWeight(450.0)),
            ]))
            .text("pre-order • pre-order • pre-order • ")
            .radius(5.5)
            .font_size(1.0)
            .transition(TURN)
            .variants(VARIANTS)
    }
}
