use ndekoui_gpui::html;
use ndekoui_gpui::icons::HeadphonesIcon;
use ndekoui_gpui::motion::{SpringOptions, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::text_loop::{TextLoop, TextLoopVariants};

const SPRING: Transition = Transition::Spring(SpringOptions::physical(150.0, 19.0, 1.2));

const FROM_BELOW: TextLoopVariants = TextLoopVariants {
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
        y: Some(20.0),
        ..Target::NONE
    },
};

const FROM_ABOVE: TextLoopVariants = TextLoopVariants {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        y: Some(-20.0),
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

fn variants_of(index: usize) -> TextLoopVariants {
    if index == 0 {
        return FROM_BELOW;
    }
    FROM_ABOVE
}

pub struct TextLoopOnIndexChange {
    key: Key,
}

component!(TextLoopOnIndexChange);
ndekoui_gpui::default_new!(TextLoopOnIndexChange);

#[allow(dead_code)]
impl TextLoopOnIndexChange {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextLoopOnIndexChange {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let variants = use_signal(window, cx, || FROM_BELOW);
        let items = vec![
            html::inline()
                .child(HeadphonesIcon::new().look(Look::new().mr_1().size_3()))
                .child("Morning tide・The Harbor Lane Trio")
                .into_any_element(),
            div().child("La Trinité, Martinique").into_any_element(),
        ];
        let turn = move |index: usize| variants.set(variants_of(index));

        TextLoop::new()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .text_sm()
                    .line_height(rems(1.25)),
            )
            .items(items)
            .transition(SPRING)
            .interval(2.5)
            .on_index_change(turn)
            .variants(variants())
    }
}
