use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const SCORES: [&str; 6] = ["0", "1", "2", "3", "4", "5"];

const SCORE_SEGMENT: &str = concat!(
    "relative flex h-8 flex-1 cursor-pointer items-center justify-center bg-card text-[13px] font-medium text-foreground tabular-nums shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 transition-[box-shadow,color] duration-150 ",
    "first:rounded-s-full last:rounded-e-full ",
    "has-data-checked:z-10 has-data-checked:text-primary-ink has-data-checked:ring-primary/45 ",
    "has-focus-visible:z-10 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

/// A joined scale from 0 to 5 with its two ends named below.
#[component]
pub fn Radio18() -> Element {
    let caption_id = use_id();
    rsx! {
        div { class: "flex w-full flex-col gap-3",
            span {
                id: "{caption_id}",
                class: "text-foreground text-[13px] leading-none font-medium",
                "How likely are you to recommend us?"
            }
            RadioGroup {
                aria_labelledby: "{caption_id}",
                class: "flex gap-0 -space-x-px",
                for score in SCORES.into_iter() {
                    label { key: "{score}", class: SCORE_SEGMENT,
                        RadioGroupItem { value: "{score}", class: "sr-only" }
                        "{score}"
                    }
                }
            }
            div { class: "text-muted-foreground flex justify-between text-xs",
                span { "Not likely" }
                span { "Very likely" }
            }
        }
    }
}
