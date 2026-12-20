//! `app/docs/animated-number/animated-number-counter.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};
use ndekoui_dioxus::motion::SpringOptions;

use crate::components::core::animated_number::AnimatedNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const STEP: f64 = 100.0;

#[component]
pub fn AnimatedNumberCounter() -> Element {
    let mut value = use_signal(|| 1000.0);

    rsx! {
        div { class: "text-foreground flex w-full items-center justify-center space-x-3",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::IconSm,
                aria_label: "Decrease by 100",
                onclick: move |_| value -= STEP,
                MinusIcon {}
            }
            AnimatedNumber {
                class: "inline-flex min-w-[5ch] items-center justify-center text-2xl font-medium",
                spring_options: SpringOptions::timed(1.0, 0.0),
                value: value(),
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::IconSm,
                aria_label: "Increase by 100",
                onclick: move |_| value += STEP,
                PlusIcon {}
            }
        }
    }
}
