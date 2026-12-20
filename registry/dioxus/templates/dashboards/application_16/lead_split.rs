use dioxus::prelude::*;
use ndekoui_dioxus::progress::number_text;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::data::ORIGINS;
use super::format::{COUNT_FORMAT, percent_of};
use super::period_data::PeriodData;

/// A segment is the whole bar clipped to its share, so every segment glides to its new place
/// together and keeps its round ends.
fn inset_of(start: f64, end: f64) -> String {
    let left = start * 100.0;
    let right = (1.0 - end) * 100.0;
    let left_text = number_text(left);
    let right_text = number_text(right);
    format!("inset(0 calc({right_text}% + 1px) 0 calc({left_text}% + 1px) round 6px)")
}

/// The style of each segment, in the order of `ORIGINS`.
fn segment_styles_of(leads: &[f64], total: f64) -> Vec<String> {
    let mut styles = Vec::new();
    let mut used = 0.0;
    for (origin, count) in ORIGINS.iter().zip(leads) {
        let share = count / total;
        let start = used;
        used += share;
        let color = series_color_of(origin.series);
        let clip = inset_of(start, used);
        styles.push(format!("background-color:{color};clip-path:{clip}"));
    }
    styles
}

fn dot_style_of(series: SeriesSlot) -> String {
    let color = series_color_of(series);
    format!("background-color:{color}")
}

/// The share of the leads each origin brought, as a whole percentage.
fn percents_of(leads: &[f64], total: f64) -> Vec<f64> {
    let mut percents = Vec::new();
    for count in leads {
        let share = count / total;
        percents.push(percent_of(share));
    }
    percents
}

/// How the period's leads split by where they came from, as one bar and a list.
#[component]
pub fn LeadSplit(data: &'static PeriodData) -> Element {
    let styles = segment_styles_of(&data.leads, data.total_leads);
    let percents = percents_of(&data.leads, data.total_leads);
    rsx! {
        ChartCard {
            title: "Leads by origin",
            section: "leads",
            description: rsx! {
                p { class: "text-muted-foreground text-xs", "Where each lead came from" }
            },
            div { class: "flex flex-col gap-1",
                p { class: "flex items-baseline gap-1.5",
                    MotionNumber {
                        value: data.total_leads,
                        format: COUNT_FORMAT,
                        class: "text-2xl leading-8 font-semibold",
                    }
                    span { class: "text-muted-foreground text-[13px]", "leads" }
                }
                Swap {
                    swap_key: data.leads_change.clone(),
                    class: "text-muted-foreground text-xs",
                    "{data.leads_change}"
                }
            }
            div {
                "aria-hidden": "true",
                class: "bg-foreground/[0.06] relative h-3 rounded-full",
                for (index, style) in styles.into_iter().enumerate() {
                    span {
                        key: "{index}",
                        class: "absolute inset-0 transition-[clip-path] duration-500 ease-(--ease-out-strong)",
                        style,
                    }
                }
            }
            ul {
                "aria-label": "Leads by origin",
                class: "grid gap-x-6 gap-y-2 @md/card:grid-cols-2",
                for (index, origin) in ORIGINS.iter().enumerate() {
                    li {
                        key: "{origin.name}",
                        class: "flex items-center gap-2 text-[13px]",
                        span {
                            "aria-hidden": "true",
                            class: "size-2 shrink-0 rounded-full",
                            style: dot_style_of(origin.series),
                        }
                        span { class: "text-muted-foreground min-w-0 flex-1 truncate",
                            "{origin.name}"
                        }
                        MotionNumber {
                            value: data.leads[index],
                            format: COUNT_FORMAT,
                            class: "font-medium",
                        }
                        MotionNumber {
                            value: percents[index],
                            format: COUNT_FORMAT,
                            suffix: "%",
                            class: "text-muted-foreground w-10 justify-end text-xs",
                        }
                    }
                }
            }
        }
    }
}
