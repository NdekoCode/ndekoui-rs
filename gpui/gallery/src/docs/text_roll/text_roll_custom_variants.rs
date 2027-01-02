use ndekoui_gpui::motion::Look as LetterLook;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_roll::{TextRoll, TextRollFace, TextRollVariants};

const VARIANTS: TextRollVariants = TextRollVariants {
    enter: TextRollFace {
        initial: LetterLook {
            rotate_x: Some(0.0),
            filter: Some("blur(0px)"),
            ..LetterLook::NONE
        },
        animate: LetterLook {
            rotate_x: Some(90.0),
            filter: Some("blur(2px)"),
            ..LetterLook::NONE
        },
    },
    exit: TextRollFace {
        initial: LetterLook {
            rotate_x: Some(90.0),
            filter: Some("blur(2px)"),
            ..LetterLook::NONE
        },
        animate: LetterLook {
            rotate_x: Some(0.0),
            filter: Some("blur(0px)"),
            ..LetterLook::NONE
        },
    },
};

pub struct TextRollCustomVariants {
    key: Key,
}

component!(TextRollCustomVariants);
ndekoui_gpui::default_new!(TextRollCustomVariants);

#[allow(dead_code)]
impl TextRollCustomVariants {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextRollCustomVariants {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextRoll::new()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .text_size(rems(2.25))
                    .line_height(rems(2.5)),
            )
            .text("ndekoui")
            .variants(VARIANTS)
    }
}
