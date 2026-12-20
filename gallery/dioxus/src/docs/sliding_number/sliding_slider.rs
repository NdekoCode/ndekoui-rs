//! `app/docs/sliding-number/sliding-slider.tsx` of ndekoui.

use crate::components::core::sliding_number::SlidingNumber;
use dioxus::prelude::*;

#[component]
pub fn SlidingNumberWithSlider() -> Element {
    let mut value = use_signal(|| 100.0);
    let slide = move |event: FormEvent| {
        let written = event.value();
        if let Ok(next) = written.parse::<f64>() {
            value.set(next);
        }
    };

    rsx! {
        div { class: "flex flex-col items-start gap-0",
            div { class: "text-muted-foreground flex items-center gap-2 text-[13px]",
                "Current ARR:"
            }
            div { class: "text-foreground inline-flex items-center gap-1 leading-none tabular-nums",
                "$"
                SlidingNumber { value: value() }
            }
            input {
                r#type: "range",
                "aria-label": "Current ARR",
                min: "500",
                max: "100000",
                step: "50",
                value: "{value}",
                oninput: slide,
                class: "accent-primary mt-2",
            }
        }
    }
}
