//! `app/docs/sliding-number/sliding-basic.tsx` of ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use crate::components::core::sliding_number::SlidingNumber;

const LAST_VALUE: f64 = 100.0;

const STEP_MS: u64 = 10;

#[component]
pub fn SlidingNumberBasic() -> Element {
    let mut value = use_signal(|| 0.0);
    use_cleanup_effect(move || {
        let current = value();
        if current == LAST_VALUE {
            return;
        }
        let timer = start_timeout(move || value.set(current + 1.0), STEP_MS);
        on_cleanup(move || timer.clear());
    });

    rsx! {
        div {
            class: "text-foreground leading-none",
            style: "font-size:24px;transform:none",
            div { class: "inline-flex items-center gap-1 tabular-nums",
                SlidingNumber { value: value() }
                "%"
            }
        }
    }
}
