//! `app/docs/text-roll/text-roll-custom-transition-delay.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, Look, Transition};

use crate::components::core::text_roll::{TextRoll, TextRollFace, TextRollVariants};

const VARIANTS: TextRollVariants = TextRollVariants {
    enter: TextRollFace {
        initial: Look {
            y: Some(0.0),
            ..Look::NONE
        },
        animate: Look {
            y: Some(40.0),
            ..Look::NONE
        },
    },
    exit: TextRollFace {
        initial: Look {
            y: Some(-40.0),
            ..Look::NONE
        },
        animate: Look {
            y: Some(0.0),
            ..Look::NONE
        },
    },
};

const TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.175, 0.885, 0.32, 1.1));

#[component]
pub fn TextRollCustomTransitionDelay() -> impl IntoView {
    view! {
        <TextRoll
            text="ndekoui"
            class="text-foreground overflow-clip text-4xl"
            variants=VARIANTS
            duration=0.3
            get_enter_delay=|index: usize| index as f64 * 0.05
            get_exit_delay=|index: usize| index as f64 * 0.05 + 0.05
            transition=TRANSITION
        />
    }
}
