use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

/// How long a line takes to glide to the next period's, as `{ duration: 0.5 }`.
const GLIDE_MS: f64 = 500.0;

const PLOT_WIDTH: f64 = 320.0;

const PLOT_HEIGHT: f64 = 72.0;

const PLOT_TOP: f64 = 6.0;

const PLOT_BOTTOM: f64 = 2.0;

const VIEW_BOX: &str = "0 0 320 72";

const BASELINE_Y: f64 = PLOT_HEIGHT - 0.5;

const BAR: &str = "bg-primary h-full flex-1 origin-bottom rounded-[3px]";

const FILL: &str = "bg-primary absolute inset-0 origin-left rounded-full";

fn eased_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "transition-none";
    }
    "transition-transform duration-500 ease-(--ease-out-strong)"
}

fn plot_height_of() -> f64 {
    let margins = PLOT_TOP + PLOT_BOTTOM;
    PLOT_HEIGHT - margins
}

/// The height of each point from the top of the plot.
fn ys_of(values: &[f64], max: f64) -> Vec<f64> {
    let plot_height = plot_height_of();
    let mut ys = Vec::new();
    for value in values {
        let level = value / max;
        let drop = 1.0 - level;
        let offset = drop * plot_height;
        ys.push(PLOT_TOP + offset);
    }
    ys
}

fn command_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}

/// Every period has as many points, so the two outlines share one structure
/// and the path can glide.
fn line_path_of(ys: &[f64]) -> String {
    let last_position = ys.len().saturating_sub(1);
    let last_count = last_position.max(1);
    let last_index = last_count as f64;
    let mut segments = Vec::new();
    for (index, y) in ys.iter().enumerate() {
        let position = index as f64;
        let share = position / last_index;
        let x = share * PLOT_WIDTH;
        let command = command_of(index);
        segments.push(format!("{command} {x:.2} {y:.2}"));
    }
    segments.join(" ")
}

fn area_path_of(line: &str) -> String {
    format!("{line} L {PLOT_WIDTH} {PLOT_HEIGHT} L 0 {PLOT_HEIGHT} Z")
}

fn row_name_of(point_name: &str, index: usize) -> String {
    let position = index + 1;
    format!("{point_name} {position}")
}

fn bar_style_of(percent: f64) -> String {
    let share = percent / 100.0;
    format!("transform:scaleY({share})")
}

fn fill_style_of(percent: f64) -> String {
    let share = percent / 100.0;
    format!("transform:scaleX({share})")
}

fn initial_of(day: &str) -> String {
    let first = day.chars().next();
    let Some(letter) = first else {
        return String::new();
    };
    letter.to_string()
}

/// The heights `amount` of the way from one line to the other.
fn mixed_ys_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

/// Glides the heights from one line to the next on the page's frames.
async fn glide(mut shown: Signal<Vec<f64>>, from: Vec<f64>, to: Vec<f64>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let progress = elapsed / GLIDE_MS;
        if progress >= 1.0 {
            break;
        }
        let bounded = progress.max(0.0);
        let eased = EASE_OUT_STRONG.ease(bounded);
        let mixed = mixed_ys_of(&from, &to, eased);
        shown.set(mixed);
    }
    shown.set(to);
}

/// The heights of the line's points, gliding to each new period's as motion
/// morphs a path's `d`, or put there at once under reduced motion.
fn use_glided_ys(values: &'static [f64], max: f64) -> Vec<f64> {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let mut shown = use_signal(|| ys_of(values, max));
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive(
        (&values, &reduces_motion),
        move |(values, reduces_motion)| {
            let target = ys_of(values, max);
            let current = shown.peek().clone();
            if current == target {
                return;
            }
            let earlier = running.take();
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            if reduces_motion {
                shown.set(target);
                return;
            }
            let task = spawn(glide(shown, current, target));
            running.set(Some(task));
        },
    ));
    shown()
}

/// The trend of a figure as a line over a soft area, gliding between
/// periods, with its values in a table for screen readers.
#[component]
pub fn TrendLine(
    values: &'static [f64],
    max: f64,
    caption: String,
    point_name: &'static str,
    format_value: Callback<f64, String>,
) -> Element {
    let ys = use_glided_ys(values, max);
    let line = line_path_of(&ys);
    let area = area_path_of(&line);
    rsx! {
        div { class: "relative",
            svg {
                "viewBox": VIEW_BOX,
                "preserveAspectRatio": "none",
                "aria-hidden": "true",
                class: "h-16 w-full overflow-visible",
                line {
                    "x1": "0",
                    "x2": "{PLOT_WIDTH}",
                    "y1": "{BASELINE_Y}",
                    "y2": "{BASELINE_Y}",
                    "stroke-width": "1",
                    "vector-effect": "non-scaling-stroke",
                    class: "stroke-border",
                }
                path { "d": "{area}", class: "fill-primary/10" }
                path {
                    "d": "{line}",
                    "fill": "none",
                    "stroke-width": "2",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "vector-effect": "non-scaling-stroke",
                    class: "stroke-primary",
                }
            }
            div { class: "sr-only",
                table {
                    caption { "{caption}" }
                    tbody {
                        for (index, value) in values.iter().enumerate() {
                            tr { key: "{index}",
                                th { "scope": "row", {row_name_of(point_name, index)} }
                                td { {format_value.call(*value)} }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One bar per day of the week, rising to each period's share.
#[component]
pub fn WeekdayBars(
    values: &'static [f64],
    days: &'static [&'static str],
    caption: String,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let eased = eased_of(should_reduce_motion());
    let class = cn(&[BAR, eased]);
    rsx! {
        div { class: "relative flex flex-col gap-1.5",
            div { "aria-hidden": "true", class: "flex h-16 items-end gap-1.5",
                for (value, day) in values.iter().zip(days) {
                    span {
                        key: "{day}",
                        style: bar_style_of(*value),
                        class: "{class}",
                    }
                }
            }
            div { "aria-hidden": "true", class: "flex gap-1.5",
                for day in days.iter() {
                    span {
                        key: "{day}",
                        class: "text-muted-foreground flex-1 text-center text-[10px]",
                        {initial_of(day)}
                    }
                }
            }
            div { class: "sr-only",
                table {
                    caption { "{caption}" }
                    tbody {
                        for (value, day) in values.iter().zip(days) {
                            tr { key: "{day}",
                                th { "scope": "row", "{day}" }
                                td { "{value}%" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// How much people change a draft, one bar per bucket.
#[component]
pub fn Distribution(
    values: &'static [f64],
    buckets: &'static [&'static str],
    caption: &'static str,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let eased = eased_of(should_reduce_motion());
    let class = cn(&[FILL, eased]);
    rsx! {
        div { class: "relative",
            ul { "aria-hidden": "true", class: "flex flex-col gap-2",
                for (value, bucket) in values.iter().zip(buckets) {
                    li {
                        key: "{bucket}",
                        class: "grid grid-cols-[6.5rem_minmax(0,1fr)_2.25rem] items-center gap-2 text-xs",
                        span { class: "text-muted-foreground truncate", "{bucket}" }
                        span { class: "bg-foreground/[0.06] relative h-1.5 overflow-hidden rounded-full",
                            span {
                                style: fill_style_of(*value),
                                class: "{class}",
                            }
                        }
                        span { class: "text-end tabular-nums", "{value}%" }
                    }
                }
            }
            div { class: "sr-only",
                table {
                    caption { "{caption}" }
                    tbody {
                        for (value, bucket) in values.iter().zip(buckets) {
                            tr { key: "{bucket}",
                                th { "scope": "row", "{bucket}" }
                                td { "{value}%" }
                            }
                        }
                    }
                }
            }
        }
    }
}
