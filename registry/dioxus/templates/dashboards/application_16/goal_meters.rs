use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::number_text;

use crate::components::core::motion_number::MotionNumber;

use super::chart_card::ChartCard;
use super::data::GOALS;
use super::format::{COUNT_FORMAT, format_count};
use super::period_data::{GoalResult, PeriodData};

const TICK_COUNT: usize = 28;

/// Each tick follows the one before by this long, so a meter fills like a wave and no two
/// meters move at once alone.
const TICK_WAVE_MS: usize = 14;

const TICK: &str = "min-w-0 flex-1 rounded-[2px] transition-colors duration-300";

fn filled_of(share: f64) -> usize {
    let capped = share.min(1.0);
    let ticks = capped * TICK_COUNT as f64;
    let rounded = ticks.round();
    rounded as usize
}

fn tick_tone_of(is_filled: bool, is_reached: bool) -> &'static str {
    if !is_filled {
        return "bg-foreground/[0.08]";
    }
    if is_reached {
        return "bg-success";
    }
    "bg-primary"
}

fn tick_class_of(tick: usize, filled: usize, is_reached: bool) -> String {
    let is_filled = tick < filled;
    let tone = tick_tone_of(is_filled, is_reached);
    cn(&[TICK, tone])
}

fn tick_style_of(tick: usize) -> String {
    let delay = tick * TICK_WAVE_MS;
    format!("transition-delay:{delay}ms")
}

fn whole_percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

/// One goal as a row of ticks: filled up to its share, green once it is reached.
#[component]
fn TickMeter(label: &'static str, noun: &'static str, result: GoalResult) -> Element {
    let filled = filled_of(result.share);
    let is_reached = result.share >= 1.0;
    let actual = format_count(result.actual);
    let target = format_count(result.target);
    let spoken = format!("{label}: {actual} of {target} {noun}");
    let value_max = number_text(result.target);
    let value_now = number_text(result.actual);
    rsx! {
        div {
            role: "meter",
            "aria-label": spoken,
            "aria-valuemin": "0",
            "aria-valuemax": value_max,
            "aria-valuenow": value_now,
            class: "flex h-4 gap-0.5",
            for tick in 0..TICK_COUNT {
                span {
                    key: "{tick}",
                    "aria-hidden": "true",
                    class: tick_class_of(tick, filled, is_reached),
                    style: tick_style_of(tick),
                }
            }
        }
    }
}

/// How far each goal of the period has come against its target.
#[component]
pub fn GoalMeters(data: &'static PeriodData) -> Element {
    let results = data.goals.iter().copied();
    rsx! {
        ChartCard {
            title: "Goals",
            description: rsx! {
                p { class: "text-muted-foreground text-xs", "Against the target for the period" }
            },
            ul { class: "flex flex-col gap-4",
                for (goal, result) in GOALS.iter().zip(results) {
                    li { key: "{goal.label}", class: "flex flex-col gap-1.5",
                        p { class: "flex items-baseline gap-2",
                            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                                "{goal.label}"
                            }
                            MotionNumber {
                                value: whole_percent_of(result.share),
                                format: COUNT_FORMAT,
                                suffix: "%",
                                class: "text-[13px] font-semibold",
                            }
                        }
                        TickMeter { label: goal.label, noun: goal.noun, result }
                        p { class: "text-muted-foreground flex items-baseline gap-1 text-xs",
                            MotionNumber { value: result.actual, format: COUNT_FORMAT }
                            span { "of" }
                            MotionNumber { value: result.target, format: COUNT_FORMAT }
                            span { "{goal.noun}" }
                        }
                    }
                }
            }
        }
    }
}
