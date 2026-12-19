use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use super::data::PeriodId;
use super::usage_bar::{grow_from, grow_mark_of, scale_transform_of};

const RISE_S: f64 = 0.6;

const STAGGER_S: f64 = 0.02;

/// Bars rise only after a change, and never under reduced motion.
fn grows_of(has_changed: bool, should_reduce_motion: bool) -> bool {
    if should_reduce_motion {
        return false;
    }
    has_changed
}

fn tone_of(is_latest: bool) -> &'static str {
    if is_latest {
        return "bg-primary";
    }
    "bg-primary/35"
}

fn height_share_of(value: u32, tallest: u32) -> f64 {
    if tallest == 0 {
        return 0.0;
    }
    f64::from(value) / f64::from(tallest)
}

fn tallest_of(values: &[u32]) -> u32 {
    let highest = values.iter().copied().max();
    let highest = highest.unwrap_or_default();
    highest.max(1)
}

/// The row's number in the table, counted from one.
fn row_label_of(index: usize) -> String {
    let number = index + 1;
    number.to_string()
}

/// One bar of the chart, drawn at its height, which rises from nothing
/// when it mounts after a change.
#[component]
fn Bar(share: f64, delay: f64, is_latest: bool, grows: bool) -> Element {
    let grows = use_hook(|| grows);
    let id = use_id();
    let drawn = scale_transform_of("scaleY", share);
    let style = format!("transform:{drawn}");
    let class = cn(&["absolute inset-0 origin-bottom", tone_of(is_latest)]);
    let mark = grow_mark_of(grows, &id);
    let start_rising = move |_| {
        if grows {
            grow_from(&id, "scaleY(0)", &drawn, delay, RISE_S);
        }
    };
    rsx! {
        span { class: "bg-foreground/[0.04] relative flex-1 overflow-hidden rounded-[3px]",
            span {
                "data-ndekoui-grow": mark,
                onmounted: start_rising,
                style,
                class,
            }
        }
    }
}

/// The credits of the period as bars, the latest one solid, with three
/// labels under them and a table for screen readers.
#[component]
pub fn DayChart(
    period_id: PeriodId,
    values: &'static [u32],
    labels: [&'static str; 3],
    caption: String,
    has_changed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let grows = grows_of(has_changed, should_reduce_motion());
    let period_key = period_id.key();
    let tallest = tallest_of(values);
    let last_index = values.len().saturating_sub(1);
    rsx! {
        div { class: "relative flex flex-col gap-2",
            div {
                "aria-hidden": "true",
                class: "flex h-28 items-stretch gap-0.5",
                for (index, value) in values.iter().copied().enumerate() {
                    Bar {
                        key: "{period_key}-{index}",
                        share: height_share_of(value, tallest),
                        delay: index as f64 * STAGGER_S,
                        is_latest: index == last_index,
                        grows,
                    }
                }
            }
            p {
                "aria-hidden": "true",
                class: "text-muted-foreground flex justify-between text-[11px] tabular-nums",
                for label in labels {
                    span { key: "{label}", "{label}" }
                }
            }
            div { class: "sr-only",
                table {
                    caption { "{caption}" }
                    tbody {
                        for (index, value) in values.iter().copied().enumerate() {
                            tr { key: "{index}",
                                th { scope: "row", {row_label_of(index)} }
                                td { "{value}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
