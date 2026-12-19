use dioxus::prelude::*;
use ndekoui_dioxus::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

use super::data::TODAY;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

/// One figure of the day: its label over its number.
#[component]
fn Figure(label: &'static str, children: Element) -> Element {
    rsx! {
        li { class: "bg-foreground/[0.03] flex min-w-0 flex-col gap-1 rounded-xl p-4",
            p { class: "text-muted-foreground truncate text-[13px]", "{label}" }
            p { class: "flex text-2xl font-semibold", {children} }
        }
    }
}

/// The day's runs, finished tasks, agents waiting and spend. The counts roll
/// up from zero the first time the page is seen.
#[component]
pub fn Figures(is_rolled: bool, waiting: f64) -> Element {
    rsx! {
        ul {
            aria_label: "Today",
            class: "grid grid-cols-2 gap-3 @3xl:grid-cols-4",
            Figure { label: "Runs today",
                MotionNumber { value: shown_of(is_rolled, TODAY.runs) }
            }
            Figure { label: "Tasks finished",
                MotionNumber { value: shown_of(is_rolled, TODAY.finished) }
            }
            Figure { label: "Waiting on you",
                MotionNumber { value: waiting }
            }
            Figure { label: "Spent today",
                MotionNumber {
                    value: shown_of(is_rolled, TODAY.spent_usd),
                    prefix: "$",
                    format: MONEY,
                }
            }
        }
    }
}
