use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::number_text;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::chart_math::{
    GRID_STEPS, area_path_of, line_path_of, nice_scale_of, points_of, share_of,
};
use super::format::{COMPACT_FORMAT, COUNT_FORMAT, format_count};
use super::morph_path::MorphPath;
use super::period_data::{PeriodData, TRAFFIC_POINTS};
use super::use_reading::{ReadingMode, use_reading};

const PLOT_HEIGHT: f64 = 176.0;

const PLOT_STYLE: &str = "height:176px";

const VIEW_BOX: &str = "0 0 1000 176";

const MIDDLE_POINT: usize = TRAFFIC_POINTS / 2;

const LINE_STROKE: &str = "fill-none stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";

const GUIDE: &str = "pointer-events-none absolute inset-y-0 left-0 w-0 transition-[opacity,transform] duration-150 ease-(--ease-out-strong)";

const PLOT: &str = "focus-visible:ring-ring/25 @container relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]";

fn grid_top_of(step: usize) -> f64 {
    let share = step as f64 / GRID_STEPS as f64;
    PLOT_HEIGHT - share * PLOT_HEIGHT
}

/// A `top` as React writes a number: in pixels, and a bare 0.
fn top_style_of(top: f64) -> String {
    if top == 0.0 {
        return String::from("top:0");
    }
    let text = number_text(top);
    format!("top:{text}px")
}

fn grid_style_of(step: usize) -> String {
    let top = grid_top_of(step);
    top_style_of(top)
}

fn readout_class_of(is_reading: bool) -> &'static str {
    if is_reading {
        return "opacity-100";
    }
    "opacity-0"
}

fn reading_caption_of(
    is_reading: bool,
    data: &PeriodData,
    label: &str,
    current: f64,
    previous: f64,
) -> String {
    if !is_reading {
        return data.visits_change.clone();
    }
    let current_text = format_count(current);
    let previous_text = format_count(previous);
    format!("{label}: {current_text} a day, {previous_text} before")
}

fn largest_of(data: &PeriodData) -> f64 {
    let mut largest = f64::NEG_INFINITY;
    for value in &data.traffic {
        largest = largest.max(*value);
    }
    for value in &data.previous_traffic {
        largest = largest.max(*value);
    }
    largest
}

fn top_of(value: f64, max: f64) -> f64 {
    let share = share_of(value, max);
    PLOT_HEIGHT - share * PLOT_HEIGHT
}

/// The visits of each day of the period against the period before, read point by point with
/// the pointer or the arrow keys.
#[component]
pub fn TrafficLine(data: &'static PeriodData) -> Element {
    let reading = use_reading(TRAFFIC_POINTS, ReadingMode::Point);
    let largest = largest_of(data);
    let scale = nice_scale_of(largest);
    let current_points = points_of(&data.traffic, scale.max, PLOT_HEIGHT);
    let previous_points = points_of(&data.previous_traffic, scale.max, PLOT_HEIGHT);
    let index = reading.shown_index;
    let is_reading = reading.is_reading;
    let current = data.traffic[index].round();
    let previous = data.previous_traffic[index].round();
    let label = data.bucket_labels[index].clone();
    let caption = reading_caption_of(is_reading, data, &label, current, previous);
    let last_point = TRAFFIC_POINTS - 1;
    let guide_share = index as f64 / last_point as f64;
    let guide_percent = guide_share * 100.0;
    let guide_position = number_text(guide_percent);
    let guide_style = format!("transform:translateX({guide_position}cqw)");
    let readout_class = readout_class_of(is_reading);
    let guide_class = cn(&[GUIDE, readout_class]);
    let current_top = top_of(current, scale.max);
    let previous_top = top_of(previous, scale.max);
    let current_text = format_count(current);
    let previous_text = format_count(previous);
    let spoken =
        format!("{label}, {current_text} visits a day, {previous_text} in the period before");
    let reference_label = format!("The {} months before", data.months);
    let area = area_path_of(&current_points, PLOT_HEIGHT);
    let previous_line = line_path_of(&previous_points);
    let current_line = line_path_of(&current_points);
    let previous_class = cn(&[LINE_STROKE, "stroke-foreground/40 [stroke-dasharray:4_4]"]);
    let current_class = cn(&[LINE_STROKE, "stroke-primary"]);
    let first_label = data.bucket_labels[0].clone();
    let middle_label = data.bucket_labels[MIDDLE_POINT].clone();
    let last_label = data.bucket_labels[last_point].clone();
    rsx! {
        ChartCard {
            title: "Traffic",
            section: "traffic",
            description: rsx! {
                p { class: "text-muted-foreground text-xs", "Average visits per day" }
            },
            div { class: "flex flex-col gap-1",
                p { class: "flex items-baseline gap-1.5",
                    MotionNumber {
                        value: data.total_visits,
                        format: COUNT_FORMAT,
                        class: "text-2xl leading-8 font-semibold",
                    }
                    span { class: "text-muted-foreground text-[13px]", "visits" }
                }
                if !is_reading {
                    Swap {
                        swap_key: caption.clone(),
                        class: "text-muted-foreground text-xs",
                        "{caption}"
                    }
                }
                if is_reading {
                    p { class: "text-muted-foreground text-xs", "{caption}" }
                }
            }
            div { class: "grid grid-cols-[auto_minmax(0,1fr)] gap-x-2",
                div {
                    "aria-hidden": "true",
                    class: "relative w-9 shrink-0",
                    style: PLOT_STYLE,
                    for step in 0..=GRID_STEPS {
                        span {
                            key: "{step}",
                            class: "text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px]",
                            style: grid_style_of(step),
                            MotionNumber {
                                value: scale.ticks[step],
                                format: COMPACT_FORMAT,
                            }
                        }
                    }
                }
                div {
                    role: "slider",
                    tabindex: "0",
                    "aria-label": "Visits per day. The arrow keys read each point",
                    "aria-orientation": "horizontal",
                    "aria-valuemin": "0",
                    "aria-valuemax": "{last_point}",
                    "aria-valuenow": "{index}",
                    "aria-valuetext": spoken,
                    class: PLOT,
                    style: PLOT_STYLE,
                    onmounted: move |event| reading.mount(event),
                    onpointermove: move |event| reading.read_from_pointer(event),
                    onpointerleave: move |_| reading.stop_reading(),
                    onkeydown: move |event| reading.read_from_keys(event),
                    onblur: move |_| reading.stop_reading(),
                    for step in 0..=GRID_STEPS {
                        span {
                            key: "{step}",
                            "aria-hidden": "true",
                            class: "hairline-t border-border pointer-events-none absolute inset-x-0",
                            style: grid_style_of(step),
                        }
                    }
                    svg {
                        "aria-hidden": "true",
                        "viewBox": VIEW_BOX,
                        "preserveAspectRatio": "none",
                        class: "pointer-events-none absolute inset-0 size-full overflow-visible",
                        MorphPath { d: area, class: "fill-primary/10" }
                        MorphPath { d: previous_line, class: previous_class }
                        MorphPath { d: current_line, class: current_class }
                    }
                    div {
                        "aria-hidden": "true",
                        class: guide_class,
                        style: guide_style,
                        span { class: "bg-foreground/15 absolute inset-y-0 w-px -translate-x-1/2" }
                        span {
                            class: "bg-foreground/40 ring-card absolute size-2 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2",
                            style: top_style_of(previous_top),
                        }
                        span {
                            class: "bg-primary ring-card absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2",
                            style: top_style_of(current_top),
                        }
                    }
                }
                div {
                    "aria-hidden": "true",
                    class: "text-muted-foreground col-start-2 mt-2 flex h-4 justify-between text-[11px] tabular-nums",
                    Swap { swap_key: first_label.clone(), "{first_label}" }
                    Swap { swap_key: middle_label.clone(), "{middle_label}" }
                    Swap { swap_key: last_label.clone(), "{last_label}" }
                }
            }
            ul { class: "text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-xs",
                li { class: "flex items-center gap-1.5",
                    span {
                        "aria-hidden": "true",
                        class: "bg-primary h-0.5 w-4 rounded-full",
                    }
                    "This period"
                }
                li { class: "flex items-center gap-1.5",
                    span {
                        "aria-hidden": "true",
                        class: "border-foreground/40 w-4 border-t-2 border-dashed",
                    }
                    Swap { swap_key: reference_label.clone(), "{reference_label}" }
                }
            }
        }
    }
}
