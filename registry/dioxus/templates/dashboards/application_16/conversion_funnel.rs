use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::NumberFormatOptions;

use crate::components::core::motion_number::MotionNumber;

use super::chart_card::ChartCard;
use super::data::STAGES;
use super::format::{COUNT_FORMAT, percent_of};
use super::period_data::PeriodData;

/// The narrowest a bar gets, so the last stage stays a bar and not a line.
const MIN_SHARE: f64 = 0.16;

const PRECISE_PERCENT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

/// The first three stages are the primary colour, fading as the funnel narrows. The last one
/// is a customer won.
const BAR_FILL: [&str; 4] = [
    "bg-primary/90",
    "bg-primary/72",
    "bg-primary/54",
    "bg-success/80",
];

const BAR: &str = "absolute inset-0 transition-[clip-path] duration-500 ease-(--ease-out-strong)";

const RATE: &str = "text-muted-foreground hidden w-9 justify-end text-xs @sm/card:inline-flex";

/// Counts fall faster than a person can read bars, so a bar is as wide as the square root of
/// its count.
fn width_share_of(count: f64, first: f64) -> f64 {
    if first == 0.0 {
        return MIN_SHARE;
    }
    let ratio = count / first;
    let share = ratio.sqrt();
    share.max(MIN_SHARE)
}

fn inset_of(share: f64) -> String {
    let side = (1.0 - share) / 2.0 * 100.0;
    format!("inset(0 {side:.2}% 0 {side:.2}% round 6px)")
}

fn bar_style_of(share: f64) -> String {
    let clip = inset_of(share);
    format!("clip-path:{clip}")
}

fn move_on_of(count: f64, before: f64) -> f64 {
    if before == 0.0 {
        return 0.0;
    }
    let share = count / before;
    percent_of(share)
}

fn invisible_if(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "invisible";
    }
    ""
}

/// One stage of the funnel, as its bar and its figures.
struct StageRow {
    label: &'static str,
    count: f64,
    bar_class: String,
    bar_style: String,
    move_on: f64,
    rate_class: String,
}

fn stage_rows_of(funnel: &[f64]) -> Vec<StageRow> {
    let first = funnel[0];
    let mut rows = Vec::new();
    for (index, stage) in STAGES.iter().enumerate() {
        let count = funnel[index];
        let before_index = index.checked_sub(1);
        let before = before_index.map_or(0.0, |before_index| funnel[before_index]);
        let share = width_share_of(count, first);
        let has_rate = index > 0;
        let rate_hiding = invisible_if(!has_rate);
        rows.push(StageRow {
            label: stage.label,
            count,
            bar_class: cn(&[BAR, BAR_FILL[index]]),
            bar_style: bar_style_of(share),
            move_on: move_on_of(count, before),
            rate_class: cn(&[RATE, rate_hiding]),
        });
    }
    rows
}

/// How many leads reach each stage, and how many of the stage before move on.
#[component]
pub fn ConversionFunnel(data: &'static PeriodData) -> Element {
    let first = data.funnel[0];
    let last_index = data.funnel.len() - 1;
    let last = data.funnel[last_index];
    let overall = last / first * 100.0;
    let rows = stage_rows_of(&data.funnel);
    rsx! {
        ChartCard {
            title: "Conversion funnel",
            section: "funnel",
            description: rsx! {
                p { class: "text-muted-foreground text-xs", "From lead to customer" }
            },
            ol {
                "aria-label": "Conversion funnel",
                class: "flex flex-col gap-2",
                for row in rows {
                    li {
                        key: "{row.label}",
                        class: "grid grid-cols-[6.5rem_minmax(0,1fr)_auto] items-center gap-x-3",
                        span { class: "text-muted-foreground truncate text-xs", "{row.label}" }
                        span { "aria-hidden": "true", class: "relative h-7",
                            span { class: row.bar_class, style: row.bar_style }
                        }
                        span { class: "flex items-baseline justify-end gap-2",
                            MotionNumber {
                                value: row.count,
                                format: COUNT_FORMAT,
                                class: "w-14 justify-end text-[13px] font-medium",
                            }
                            span { class: row.rate_class,
                                MotionNumber {
                                    value: row.move_on,
                                    format: COUNT_FORMAT,
                                    suffix: "%",
                                }
                                span { class: "sr-only", " of the stage before" }
                            }
                        }
                    }
                }
            }
            p { class: "text-muted-foreground flex items-baseline gap-1 text-xs",
                span { "Overall" }
                MotionNumber {
                    value: overall,
                    format: PRECISE_PERCENT,
                    suffix: "%",
                    class: "text-foreground font-medium",
                }
                span { "of leads become customers" }
            }
        }
    }
}
