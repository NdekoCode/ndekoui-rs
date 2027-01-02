use ndekoui_gpui::motion::{SpringOptions, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::text_loop::{TextLoop, TextLoopVariants};

const SPRING: Transition = Transition::Spring(SpringOptions::physical(900.0, 80.0, 10.0));

const TURN: TextLoopVariants = TextLoopVariants {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        y: Some(20.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        y: Some(-20.0),
        ..Target::NONE
    },
};

pub struct TextLoopCustomVariantsTransition {
    key: Key,
}

component!(TextLoopCustomVariantsTransition);
ndekoui_gpui::default_new!(TextLoopCustomVariantsTransition);

#[allow(dead_code)]
impl TextLoopCustomVariantsTransition {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextLoopCustomVariantsTransition {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = vec![
            div().child("Founders").into_any_element(),
            div().child("Developers").into_any_element(),
            div().child("Designers").into_any_element(),
            div().child("Design Engineers").into_any_element(),
        ];

        div()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .flex()
                    .text_sm()
                    .line_height(rems(1.25))
                    .whitespace_normal(),
            )
            .child("Beautiful templates for ")
            .child(
                TextLoop::new()
                    .look(Look::new().overflow_y_hidden())
                    .items(items)
                    .transition(SPRING)
                    .variants(TURN),
            )
    }
}
