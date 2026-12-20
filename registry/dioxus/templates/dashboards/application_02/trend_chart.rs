use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::CubicBezier;
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::chart_kit::{
    ChartBubble, bubble_align_of, column_center_of, nice_scale, percent_of, px_of, use_active_index,
};

const PLOT_HEIGHT: f64 = 200.0;

const VIEW_WIDTH: f64 = 1000.0;

const VIEW_BOX: &str = "0 0 1000 200";

const PLOT_STYLE: &str = "height:200px";

const MAX_LINES: f64 = 4.0;

const PHONE_LABEL_STEP: usize = 3;

const BUBBLE_GAP_PX: f64 = 10.0;

/// How long the line takes to move to its new shape, as `{ duration: 0.3 }`.
const MOVE_MS: f64 = 300.0;

const MOVE_EASE: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const AXIS_LABEL: &str = "text-muted-foreground absolute top-0 -translate-x-1/2 text-[11px] whitespace-nowrap tabular-nums";

/// One column of the chart: its axis label, its full name and its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrendPoint {
    pub axis_label: &'static str,
    pub label: &'static str,
    pub value: f64,
}

fn y_of(value: f64, top: f64) -> f64 {
    let ratio = value / top;
    let height = ratio * PLOT_HEIGHT;
    PLOT_HEIGHT - height
}

fn ys_of(points: &[TrendPoint], top: f64) -> Vec<f64> {
    let mut ys = Vec::new();
    for point in points {
        ys.push(y_of(point.value, top));
    }
    ys
}

fn x_of(index: usize, count: usize) -> f64 {
    let share = column_center_of(index, count);
    share * VIEW_WIDTH
}

fn max_value_of(points: &[TrendPoint]) -> f64 {
    let mut max = f64::NEG_INFINITY;
    for point in points {
        max = max.max(point.value);
    }
    max
}

fn command_of(index: usize, x: f64, y: f64) -> String {
    if index == 0 {
        return format!("M{x:.1} {y:.1}");
    }
    format!("L{x:.1} {y:.1}")
}

fn line_path_of(ys: &[f64]) -> String {
    let count = ys.len();
    let mut commands = Vec::new();
    for (index, y) in ys.iter().enumerate() {
        let x = x_of(index, count);
        commands.push(command_of(index, x, *y));
    }
    commands.join(" ")
}

fn area_path_of(ys: &[f64]) -> String {
    let line = line_path_of(ys);
    let count = ys.len();
    let last_index = count.saturating_sub(1);
    let first_x = x_of(0, count);
    let last_x = x_of(last_index, count);
    format!("{line} L{last_x:.1} {PLOT_HEIGHT} L{first_x:.1} {PLOT_HEIGHT} Z")
}

fn left_of(index: usize, count: usize) -> String {
    let share = column_center_of(index, count);
    percent_of(share)
}

fn is_phone_label(index: usize, count: usize) -> bool {
    let is_last = index + 1 == count;
    let is_on_step = index.is_multiple_of(PHONE_LABEL_STEP);
    is_last || is_on_step
}

fn phone_class_of(index: usize, count: usize) -> &'static str {
    if is_phone_label(index, count) {
        return "";
    }
    "hidden sm:block"
}

fn last_class_of(index: usize, count: usize) -> &'static str {
    let is_last = index + 1 == count;
    if is_last {
        return "text-foreground font-medium";
    }
    ""
}

fn axis_label_class_of(index: usize, count: usize) -> String {
    let phone_class = phone_class_of(index, count);
    let last_class = last_class_of(index, count);
    cn(&[AXIS_LABEL, phone_class, last_class])
}

fn left_style_of(index: usize, count: usize) -> String {
    let left = left_of(index, count);
    format!("left:{left}")
}

fn tick_style_of(tick: f64, top: f64) -> String {
    let y = y_of(tick, top);
    let top_px = px_of(y);
    format!("top:{top_px}")
}

fn tick_y_of(tick: f64, top: f64) -> String {
    let y = y_of(tick, top);
    y.to_string()
}

fn value_at(values: &[f64], index: usize) -> f64 {
    let found = values.get(index);
    let Some(value) = found else {
        return 0.0;
    };
    *value
}

fn text_when(is_shown: bool, text: String) -> String {
    if is_shown {
        return text;
    }
    String::new()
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

/// The heights of the line's points, moving to each new shape as motion morphs a path's `d`,
/// or put there at once under reduced motion. The first shape is drawn at rest.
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

/// One series as a line over twelve columns. The line moves to its new shape when the data changes.
#[component]
pub fn TrendChart(
    title: String,
    value_heading: &'static str,
    points: Vec<TrendPoint>,
    format_value: Callback<f64, String>,
) -> Element {
    let count = points.len();
    let last_index = count.saturating_sub(1);
    let max_value = max_value_of(&points);
    let scale = nice_scale(max_value, MAX_LINES);
    let target_ys = ys_of(&points, scale.top);
    let shown_ys = use_moved_ys(target_ys.clone());
    let reading = use_active_index(count, last_index);
    let line_path = line_path_of(&shown_ys);
    let area_path = area_path_of(&shown_ys);
    let last_left = left_of(last_index, count);
    let last_y = value_at(&shown_ys, last_index);
    let shown_index = reading.shown_index();
    let shown_point = points[shown_index];
    let shown_y = value_at(&target_ys, shown_index);
    let shown_left = left_of(shown_index, count);
    let shown_value = format_value.call(shown_point.value);
    let reading_text = format!("{}: {shown_value}", shown_point.label);
    let is_reading_by_keys = reading.is_reading_by_keys();
    let spoken = text_when(is_reading_by_keys, reading_text);
    let ring_top = px_of(shown_y);
    let bubble_top = shown_y - BUBBLE_GAP_PX;
    let bubble_align = bubble_align_of(shown_index, count);
    rsx! {
        div { class: "flex flex-col",
            div { class: "grid grid-cols-[2.75rem_minmax(0,1fr)]",
                div {
                    "aria-hidden": "true",
                    class: "relative",
                    style: PLOT_STYLE,
                    for tick in scale.ticks.iter() {
                        span {
                            key: "{tick}",
                            class: "text-muted-foreground absolute right-2.5 -translate-y-1/2 text-[11px] tabular-nums",
                            style: tick_style_of(*tick, scale.top),
                            {format_value.call(*tick)}
                        }
                    }
                }
                div {
                    role: "group",
                    tabindex: "0",
                    aria_label: "{title}. Use the arrow keys to read each value.",
                    class: "focus-visible:ring-ring/25 relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]",
                    style: PLOT_STYLE,
                    onmounted: move |event| reading.mount(event),
                    onpointermove: move |event| reading.point_at(event),
                    onpointerdown: move |event| reading.point_at(event),
                    onpointerleave: move |event| reading.leave(event),
                    onfocus: move |_| reading.focus(),
                    onblur: move |_| reading.blur(),
                    onkeydown: move |event| reading.step(event),
                    svg {
                        "aria-hidden": "true",
                        "viewBox": VIEW_BOX,
                        "preserveAspectRatio": "none",
                        class: "absolute inset-0 size-full overflow-visible",
                        for tick in scale.ticks.iter() {
                            line {
                                key: "{tick}",
                                "x1": "0",
                                "x2": "{VIEW_WIDTH}",
                                "y1": tick_y_of(*tick, scale.top),
                                "y2": tick_y_of(*tick, scale.top),
                                "stroke-width": "1",
                                "vector-effect": "non-scaling-stroke",
                                class: "stroke-border",
                            }
                        }
                        path { "d": "{area_path}", class: "fill-primary/[0.08]" }
                        path {
                            "d": "{line_path}",
                            "fill": "none",
                            "stroke-width": "2",
                            "stroke-linecap": "round",
                            "stroke-linejoin": "round",
                            "vector-effect": "non-scaling-stroke",
                            class: "stroke-primary",
                        }
                    }
                    if reading.is_active() {
                        span {
                            "aria-hidden": "true",
                            class: "bg-foreground/15 pointer-events-none absolute inset-y-0 w-px",
                            style: "left:{shown_left}",
                        }
                    }
                    span {
                        "aria-hidden": "true",
                        class: "bg-primary ring-card pointer-events-none absolute top-0 size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2",
                        style: "left:{last_left};transform:translateY({last_y}px)",
                    }
                    if reading.is_active() {
                        span {
                            "aria-hidden": "true",
                            class: "bg-card ring-primary pointer-events-none absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2",
                            style: "left:{shown_left};top:{ring_top}",
                        }
                    }
                    ChartBubble {
                        left: shown_left.clone(),
                        top: bubble_top,
                        align: bubble_align,
                        is_visible: reading.is_active(),
                        span { class: "text-muted-foreground", "{shown_point.label}" }
                        span { class: "text-[13px] font-medium tabular-nums", "{shown_value}" }
                    }
                }
                span { "aria-hidden": "true" }
                div { "aria-hidden": "true", class: "relative mt-2 h-4",
                    for (index, point) in points.iter().enumerate() {
                        span {
                            key: "{point.label}",
                            class: axis_label_class_of(index, count),
                            style: left_style_of(index, count),
                            "{point.axis_label}"
                        }
                    }
                }
            }
            span { "aria-live": "polite", class: "sr-only", "{spoken}" }
            div { class: "sr-only",
                table {
                    caption { "{title}" }
                    thead {
                        tr {
                            th { "scope": "col", "Period" }
                            th { "scope": "col", "{value_heading}" }
                        }
                    }
                    tbody {
                        for point in points.iter() {
                            tr { key: "{point.label}",
                                th { "scope": "row", "{point.label}" }
                                td { {format_value.call(point.value)} }
                            }
                        }
                    }
                }
            }
        }
    }
}
