//! `app/docs/text-loop/text-loop-custom-variants-transition.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{SpringOptions, Target, Transition};

use crate::components::core::text_loop::{TextLoop, TextLoopVariants};

const SPRING: Transition = Transition::Spring(SpringOptions::physical(900.0, 80.0, 10.0));

/// An item turns in from below and away above.
const TURN: TextLoopVariants = TextLoopVariants {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        css: &[("transform", "translateY(20px) rotateX(90deg)")],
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
        css: &[("transform", "translateY(-20px) rotateX(-90deg)")],
        ..Target::NONE
    },
};

#[component]
pub fn TextLoopCustomVariantsTransition() -> Element {
    let items = vec![
        rsx! { span { "Founders" } },
        rsx! { span { "Developers" } },
        rsx! { span { "Designers" } },
        rsx! { span { "Design Engineers" } },
    ];

    rsx! {
        p { class: "text-foreground inline-flex text-sm whitespace-pre-wrap",
            "Beautiful templates for "
            TextLoop {
                items,
                class: "overflow-y-clip",
                transition: SPRING,
                variants: TURN,
            }
        }
    }
}
