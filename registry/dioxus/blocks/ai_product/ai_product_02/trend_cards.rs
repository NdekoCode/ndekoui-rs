use dioxus::prelude::*;
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;

use super::data::{SPEND, TASKS_DONE, WEEK_DAYS};

const STAGGER_MS: usize = 60;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-5";

fn eased_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "transition-none";
    }
    "transition-transform duration-700 ease-(--ease-out-strong)"
}

fn tallest_of(values: &[f64]) -> f64 {
    let all = values.iter().copied();
    all.fold(f64::from(1), f64::max)
}

fn rolled_share_of(value: f64, tallest: f64, is_rolled: bool) -> f64 {
    if is_rolled {
        return value / tallest;
    }
    f64::from(0)
}

fn bar_style_of(value: f64, tallest: f64, is_rolled: bool, index: usize) -> String {
    let share = rolled_share_of(value, tallest, is_rolled);
    let scale = number_text(share);
    let delay = index * STAGGER_MS;
    format!("transform:scaleY({scale});transition-delay:{delay}ms")
}

fn bar_tone_of(is_today: bool) -> &'static str {
    if is_today {
        return "bg-primary";
    }
    "bg-primary/35"
}

fn bar_class_of(eased: &str, is_today: bool) -> String {
    let tone = bar_tone_of(is_today);
    cn(&["absolute inset-0 origin-bottom", eased, tone])
}

fn day_of(index: usize) -> &'static str {
    WEEK_DAYS[index]
}

fn cell_of(value: f64, unit: &str) -> String {
    let number = number_text(value);
    format!("{number} {unit}")
}

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

fn meter_style_of(share: f64, is_rolled: bool) -> String {
    let shown = shown_of(is_rolled, share);
    let open = f64::from(1) - shown;
    let remaining = open * f64::from(100);
    let length = number_text(remaining);
    format!("transform:translateX(-{length}%)")
}

/// The week as five bars, today's in full colour, with a table of the same
/// values for assistive technology. The bars rise from the floor the first
/// time the page is seen.
#[component]
fn MiniBars(
    values: &'static [f64],
    is_rolled: bool,
    caption: &'static str,
    unit: &'static str,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let eased = eased_of(should_reduce_motion());
    let tallest = tallest_of(values);
    let last_index = values.len().saturating_sub(1);
    rsx! {
        div { class: "relative flex flex-col gap-1.5",
            div { aria_hidden: "true", class: "flex h-16 items-stretch gap-1.5",
                for (index, value) in values.iter().enumerate() {
                    span {
                        key: "{day_of(index)}",
                        class: "bg-foreground/[0.04] relative flex-1 overflow-hidden rounded-[3px]",
                        span {
                            style: bar_style_of(*value, tallest, is_rolled, index),
                            class: bar_class_of(eased, index == last_index),
                        }
                    }
                }
            }
            div { aria_hidden: "true", class: "flex gap-1.5",
                for day in WEEK_DAYS.iter() {
                    span {
                        key: "{day}",
                        class: "text-muted-foreground flex-1 text-center text-[11px]",
                        "{day}"
                    }
                }
            }
            div { class: "sr-only",
                table {
                    caption { "{caption}" }
                    tbody {
                        for (index, value) in values.iter().enumerate() {
                            tr { key: "{day_of(index)}",
                                th { scope: "row", "{day_of(index)}" }
                                td { {cell_of(*value, unit)} }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The month's spend against the budget, as a figure, a meter and the week
/// by day.
#[component]
pub fn SpendCard(is_rolled: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let eased = eased_of(should_reduce_motion());
    let share = SPEND.used_usd / SPEND.budget_usd;
    let meter_style = meter_style_of(share, is_rolled);
    let meter_class = cn(&["bg-primary block h-full rounded-full", eased]);
    let budget = number_text(SPEND.budget_usd);
    let budget_line = format!("of ${budget} budget");
    let used_text = number_text(SPEND.used_usd);
    rsx! {
        section { aria_label: "Spend against budget", class: CARD,
            header { class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground text-[13px] font-medium", "Spend this month" }
                p { class: "flex items-baseline gap-2",
                    MotionNumber {
                        value: shown_of(is_rolled, SPEND.used_usd),
                        prefix: "$",
                        class: "text-2xl font-semibold",
                    }
                    span { class: "text-muted-foreground text-[13px] tabular-nums", "{budget_line}" }
                }
            }
            div {
                role: "meter",
                aria_label: "Budget used",
                aria_valuemin: "0",
                aria_valuemax: budget,
                aria_valuenow: used_text,
                class: "bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full",
                span { style: meter_style, class: meter_class }
            }
            MiniBars {
                values: SPEND.by_day,
                is_rolled,
                caption: "Dollars spent by day this week, illustrative",
                unit: "dollars",
            }
        }
    }
}

/// The tasks done this week, as a figure and the week by day.
#[component]
pub fn TasksCard(is_rolled: bool) -> Element {
    rsx! {
        section { aria_label: "Tasks done this week", class: CARD,
            header { class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground text-[13px] font-medium", "Tasks done this week" }
                p { class: "flex",
                    MotionNumber {
                        value: shown_of(is_rolled, TASKS_DONE.total),
                        class: "text-2xl font-semibold",
                    }
                }
            }
            MiniBars {
                values: TASKS_DONE.by_day,
                is_rolled,
                caption: "Tasks done by day this week, illustrative",
                unit: "tasks",
            }
        }
    }
}
