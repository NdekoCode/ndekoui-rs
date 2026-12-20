//! `app/docs/animated-number/animated-number-in-view.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::SpringOptions;

use crate::components::core::animated_number::AnimatedNumber;

const TARGET_VALUE: f64 = 10_000.0;

fn value_of(is_seen: bool) -> f64 {
    if is_seen {
        return TARGET_VALUE;
    }
    0.0
}

#[component]
pub fn AnimatedNumberInView() -> Element {
    let mut is_seen = use_signal(|| false);
    let see = move |event: VisibleEvent| {
        let is_visible = event.is_intersecting().unwrap_or(false);
        let is_first_time = is_visible && !*is_seen.peek();
        if is_first_time {
            is_seen.set(true);
        }
    };

    rsx! {
        div { class: "flex w-full items-center justify-center", onvisible: see,
            AnimatedNumber {
                class: "text-foreground inline-flex items-center text-2xl font-medium",
                spring_options: SpringOptions::timed(10.0, 0.0),
                value: value_of(is_seen()),
            }
        }
    }
}
