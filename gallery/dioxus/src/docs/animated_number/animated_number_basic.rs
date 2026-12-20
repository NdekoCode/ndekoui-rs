//! `app/docs/animated-number/animated-number-basic.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::StarIcon;
use ndekoui_dioxus::motion::SpringOptions;

use crate::components::core::animated_number::AnimatedNumber;

const STAR_COUNT: f64 = 2082.0;

#[component]
pub fn AnimatedNumberBasic() -> Element {
    let mut value = use_signal(|| 0.0);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || value.set(STAR_COUNT));

    rsx! {
        div { class: "text-foreground flex w-full items-center justify-center",
            StarIcon { class: "text-muted-foreground mr-2 size-4" }
            AnimatedNumber {
                class: "inline-flex items-center text-2xl font-medium",
                spring_options: SpringOptions::timed(2.0, 0.0),
                value: value(),
            }
        }
    }
}
