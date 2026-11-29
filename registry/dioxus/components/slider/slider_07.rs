use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MAX_MONTHS: i32 = 12;

const LABEL_EVERY: i32 = 2;

const TICKS: [usize; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

fn is_labelled_tick(tick: i32) -> bool {
    let remainder = tick % LABEL_EVERY;
    remainder == 0
}

/// `class` when `is_set`, else nothing, as `is_set && class` gives `cn`.
fn class_when(is_set: bool, class: &'static str) -> &'static str {
    if is_set {
        return class;
    }
    ""
}

/// A tick for every month and a number on every other one.
#[component]
pub fn Slider07() -> Element {
    let default_value = vec![5.0];
    let max_months_value = f64::from(MAX_MONTHS);
    let thumb_labels = vec!["Retention in months".to_string()];
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Label { "Retention in months" }
            div { class: "flex flex-col gap-1.5",
                Slider {
                    default_value,
                    max: max_months_value,
                    thumb_labels,
                }
                span {
                    class: "text-muted-foreground flex w-full items-start justify-between text-xs font-medium tabular-nums",
                    aria_hidden: "true",
                    {
                        TICKS
                            .into_iter()
                            .map(|tick| {
                                let is_labelled = is_labelled_tick(tick as i32);
                                rsx! {
                                    span { key: "{tick}", class: "flex w-0 flex-col items-center gap-1.5",
                                        span { class: cn(&["bg-muted-foreground/60 h-1 w-px", class_when(!is_labelled, "h-0.5")]) }
                                        if is_labelled {
                                            span { "{tick}" }
                                        }
                                    }
                                }
                            })
                    }
                }
            }
        }
    }
}
