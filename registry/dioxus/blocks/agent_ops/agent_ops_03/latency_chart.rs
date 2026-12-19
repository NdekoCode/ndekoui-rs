use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::CubicBezier;
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::Service;

const VIEW_WIDTH: f64 = 1000.0;

const PLOT_HEIGHT: f64 = 168.0;

const VIEW_BOX: &str = "0 0 1000 168";

const PLOT_STYLE: &str = "height:168px";

/// How long the lines take to move to their new shape, as `MOVE`.
const MOVE_MS: f64 = 450.0;

const MOVE_EASE: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const P50_SERIES: SeriesSlot = SeriesSlot::One;

const P95_SERIES: SeriesSlot = SeriesSlot::Two;

/// The three ticks, top first: their share of the chart's top, the top of
/// their label and the height of their line.
static TICKS: [(f64, &str, &str); 3] = [
    (1.0, "top:0", "0"),
    (0.5, "top:84px", "84"),
    (0.0, "top:168px", "168"),
];

const VALUE: &str = "text-lg leading-7 font-semibold transition-colors duration-300 @md:text-xl";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TARGET_LINE: &str = "pointer-events-none absolute inset-x-0 top-0 transition-transform duration-[450ms] ease-(--ease-in-out-strong)";

fn y_of(value_ms: f64, top_ms: f64) -> f64 {
    let share = value_ms / top_ms;
    let floored = share.max(0.0);
    let bounded = floored.min(1.0);
    PLOT_HEIGHT - bounded * PLOT_HEIGHT
}

/// The heights of both lines, p50 first, then p95.
fn ys_of(service: &Service) -> Vec<f64> {
    let top_ms = f64::from(service.top_ms);
    let mut ys = Vec::new();
    for value_ms in service.p50.iter().chain(&service.p95) {
        let value = f64::from(*value_ms);
        let y = y_of(value, top_ms);
        ys.push(y);
    }
    ys
}

/// The p50 heights and the p95 heights.
fn halves_of(ys: &[f64]) -> (&[f64], &[f64]) {
    let middle = ys.len() / 2;
    ys.split_at(middle)
}

fn command_of(hour: usize, count: usize, y: f64) -> String {
    let last_hour = count.saturating_sub(1);
    let position = hour as f64;
    let span = last_hour as f64;
    let share = position / span;
    let x = share * VIEW_WIDTH;
    if hour == 0 {
        return format!("M{x:.1} {y:.1}");
    }
    format!("L{x:.1} {y:.1}")
}

fn path_of(ys: &[f64]) -> String {
    let count = ys.len();
    let mut commands = Vec::new();
    for (hour, y) in ys.iter().enumerate() {
        commands.push(command_of(hour, count, *y));
    }
    commands.join(" ")
}

/// 80 ms, 900 ms, 2.4 s.
fn format_ms(value_ms: f64) -> String {
    if value_ms < 1000.0 {
        return format!("{value_ms} ms");
    }
    let seconds = value_ms / 1000.0;
    format!("{seconds:.1} s")
}

fn hour_label_of(hour: usize, count: usize) -> String {
    let hours_ago = count - 1 - hour;
    if hours_ago == 0 {
        return "Now".to_string();
    }
    format!("{hours_ago} h ago")
}

fn p95_tone_of(is_over_target: bool) -> &'static str {
    if is_over_target {
        return "text-warning-foreground";
    }
    "text-foreground"
}

/// The value of the last hour.
fn now_of(values: &[u32]) -> u32 {
    let last = values.last();
    last.copied().unwrap_or(0)
}

fn stroke_of(series: SeriesSlot) -> String {
    let color = series_color_of(series);
    format!("stroke:{color}")
}

/// The tick labels, top first: the top of each label and its text.
fn tick_labels_of(top_ms: f64) -> Vec<(&'static str, String)> {
    let mut labels = Vec::new();
    for (share, top_style, _) in &TICKS {
        let tick_ms = top_ms * share;
        let label = format_ms(tick_ms);
        labels.push((*top_style, label));
    }
    labels
}

/// One row of the table: the hour and both values, written out.
fn table_rows_of(service: &Service) -> Vec<(String, String, String)> {
    let count = service.p50.len();
    let hours = service.p50.iter().zip(&service.p95);
    let mut rows = Vec::new();
    for (hour, (p50_ms, p95_ms)) in hours.enumerate() {
        let label = hour_label_of(hour, count);
        let p50_value = f64::from(*p50_ms);
        let p95_value = f64::from(*p95_ms);
        let p50_text = format_ms(p50_value);
        let p95_text = format_ms(p95_value);
        rows.push((label, p50_text, p95_text));
    }
    rows
}

/// The heights `amount` of the way from one shape to the other.
fn mixed_ys_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

/// Moves the heights from one shape to the next on the page's frames.
async fn play_move(mut shown: Signal<Vec<f64>>, from: Vec<f64>, to: Vec<f64>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let progress = elapsed / MOVE_MS;
        if progress >= 1.0 {
            break;
        }
        let bounded = progress.max(0.0);
        let eased = MOVE_EASE.ease(bounded);
        let mixed = mixed_ys_of(&from, &to, eased);
        shown.set(mixed);
    }
    shown.set(to);
}

/// The heights of the lines' points, moving to each new shape as motion
/// morphs a path's `d`, or put there at once under reduced motion. The
/// first shape is drawn at rest.
fn use_moved_ys(target: Vec<f64>) -> Vec<f64> {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let first = target.clone();
    let mut shown = use_signal(|| first);
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive(
        (&target, &reduces_motion),
        move |(target, reduces_motion)| {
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
            let task = spawn(play_move(shown, current, target));
            running.set(Some(task));
        },
    ));
    shown()
}

/// One figure over the chart: a label, with the dot of its line when it
/// has one, and a value in milliseconds.
#[component]
fn Figure(
    label: &'static str,
    series: Option<SeriesSlot>,
    value_ms: f64,
    #[props(default)] class: &'static str,
) -> Element {
    let dot_style = series.map(|slot| {
        let color = series_color_of(slot);
        format!("background-color:{color}")
    });
    let value_class = cn(&[VALUE, class]);

    rsx! {
        div { class: "flex min-w-0 flex-col gap-0.5",
            dt { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                for style in dot_style {
                    span {
                        aria_hidden: "true",
                        style,
                        class: "size-2 shrink-0 rounded-full",
                    }
                }
                "{label}"
            }
            dd { class: value_class,
                MotionNumber { value: value_ms, suffix: " ms" }
            }
        }
    }
}

/// The response time of one service over the last 24 hours: p50 and p95
/// lines under the target, with the values of the last hour over them.
/// The lines move to the shape of each new service.
#[component]
pub fn LatencyChart(service: &'static Service) -> Element {
    let target_ys = ys_of(service);
    let shown_ys = use_moved_ys(target_ys);
    let (p50_ys, p95_ys) = halves_of(&shown_ys);
    let p50_path = path_of(p50_ys);
    let p95_path = path_of(p95_ys);
    let service_key = service.id.value();
    let p50_now = now_of(&service.p50);
    let p95_now = now_of(&service.p95);
    let is_over_target = p95_now > service.target_ms;
    let p95_class = p95_tone_of(is_over_target);
    let target_ms = f64::from(service.target_ms);
    let top_ms = f64::from(service.top_ms);
    let target_y = y_of(target_ms, top_ms);
    let tick_labels = tick_labels_of(top_ms);
    let rows = table_rows_of(service);

    rsx! {
        section { aria_label: "Response time", class: CARD,
            header { class: "flex items-start justify-between gap-3",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h2 { class: "text-sm font-medium",
                        Swap { swap_key: service_key, "{service.name}" }
                    }
                    p { class: "text-muted-foreground text-xs",
                        Swap { swap_key: service_key, "{service.measure}, last 24 hours" }
                    }
                }
                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
            }

            dl { class: "grid grid-cols-3 gap-3",
                Figure {
                    label: "p50 now",
                    series: P50_SERIES,
                    value_ms: f64::from(p50_now),
                }
                Figure {
                    label: "p95 now",
                    series: P95_SERIES,
                    value_ms: f64::from(p95_now),
                    class: p95_class,
                }
                Figure { label: "Target", value_ms: target_ms }
            }

            div { class: "grid grid-cols-[2.75rem_minmax(0,1fr)]",
                div {
                    "aria-hidden": "true",
                    class: "relative",
                    style: PLOT_STYLE,
                    for (top_style, label) in tick_labels {
                        span {
                            key: "{top_style}",
                            class: "text-muted-foreground absolute right-2.5 -translate-y-1/2 text-[11px] tabular-nums",
                            style: top_style,
                            Swap { swap_key: label.clone(), "{label}" }
                        }
                    }
                }
                div {
                    "aria-hidden": "true",
                    class: "relative",
                    style: PLOT_STYLE,
                    svg {
                        "viewBox": VIEW_BOX,
                        "preserveAspectRatio": "none",
                        class: "absolute inset-0 size-full overflow-visible",
                        for (_, _, y) in TICKS.iter() {
                            line {
                                key: "{y}",
                                "x1": "0",
                                "x2": "1000",
                                "y1": *y,
                                "y2": *y,
                                "stroke-width": "1",
                                "vector-effect": "non-scaling-stroke",
                                class: "stroke-border",
                            }
                        }
                        path {
                            "d": "{p95_path}",
                            "fill": "none",
                            "stroke-width": "2",
                            "stroke-linecap": "round",
                            "stroke-linejoin": "round",
                            "vector-effect": "non-scaling-stroke",
                            style: stroke_of(P95_SERIES),
                        }
                        path {
                            "d": "{p50_path}",
                            "fill": "none",
                            "stroke-width": "2",
                            "stroke-linecap": "round",
                            "stroke-linejoin": "round",
                            "vector-effect": "non-scaling-stroke",
                            style: stroke_of(P50_SERIES),
                        }
                    }
                    div {
                        style: "transform:translateY({target_y}px)",
                        class: TARGET_LINE,
                        span { class: "bg-foreground/35 absolute inset-x-0 top-0 h-(--hairline)" }
                        span { class: "text-muted-foreground absolute end-0 -top-4 text-[11px] leading-4",
                            "Target"
                        }
                    }
                }
                span { "aria-hidden": "true" }
                div {
                    "aria-hidden": "true",
                    class: "text-muted-foreground mt-2 flex justify-between text-[11px]",
                    span { "24 h ago" }
                    span { "12 h ago" }
                    span { "Now" }
                }
            }

            div { class: "sr-only",
                table {
                    caption { "{service.name}: response time over 24 hours" }
                    thead {
                        tr {
                            th { scope: "col", "Hour" }
                            th { scope: "col", "p50" }
                            th { scope: "col", "p95" }
                        }
                    }
                    tbody {
                        for (label, p50_text, p95_text) in rows {
                            tr { key: "{label}",
                                th { scope: "row", "{label}" }
                                td { "{p50_text}" }
                                td { "{p95_text}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
