use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::timer_ring::TimerRing;

const RING_SECONDS: f64 = 5.0;

#[component]
pub fn TimerRingDemo() -> Element {
    let mut round = use_signal(|| 1_u32);
    let restart = move |_| round += 1;

    rsx! {
        Button { variant: ButtonVariant::Outline, onclick: restart,
            "Start again"
            for current in [round()] {
                TimerRing {
                    key: "{current}",
                    share: 0.0,
                    from: 1.0,
                    seconds: RING_SECONDS,
                    class: "text-primary",
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        TimerRingDemo {}
    }
}
