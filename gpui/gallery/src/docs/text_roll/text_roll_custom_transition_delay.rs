use ndekoui_gpui::motion::Look as LetterLook;
use ndekoui_gpui::motion::{CubicBezier, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::text_roll::{TextRoll, TextRollFace, TextRollVariants};

const VARIANTS: TextRollVariants = TextRollVariants {
    enter: TextRollFace {
        initial: LetterLook {
            y: Some(0.0),
            ..LetterLook::NONE
        },
        animate: LetterLook {
            y: Some(40.0),
            ..LetterLook::NONE
        },
    },
    exit: TextRollFace {
        initial: LetterLook {
            y: Some(-40.0),
            ..LetterLook::NONE
        },
        animate: LetterLook {
            y: Some(0.0),
            ..LetterLook::NONE
        },
    },
};

const TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.175, 0.885, 0.32, 1.1));

pub struct TextRollCustomTransitionDelay {
    key: Key,
}

component!(TextRollCustomTransitionDelay);
ndekoui_gpui::default_new!(TextRollCustomTransitionDelay);

#[allow(dead_code)]
impl TextRollCustomTransitionDelay {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextRollCustomTransitionDelay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextRoll::new()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .overflow_hidden()
                    .text_size(rems(2.25))
                    .line_height(rems(2.5)),
            )
            .text("ndekoui")
            .variants(VARIANTS)
            .duration(0.3)
            .get_enter_delay(|index: usize| index as f64 * 0.05)
            .get_exit_delay(|index: usize| index as f64 * 0.05 + 0.05)
            .transition(TRANSITION)
    }
}
