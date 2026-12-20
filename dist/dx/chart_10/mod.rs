use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::axis::{AxisLabel, CategoryAxis, LABEL_ROOM_PX};
use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::demo::{WalkOptions, walk_steps};
use self::parts::format::{format_count, js_number, js_round, px_of};
use self::parts::plot::PLOT_SURFACE;
use self::parts::scale::{positions_to, sum_of};
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::use_plot_width::use_plot_width;
use self::parts::use_step_drag::{Placement, use_step_drag};
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::hold;

/// One bin of the histogram: where it starts and ends, and how many readings fell in it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HistogramBin {
    from: f64,
    to: f64,
    count: f64,
}

const DOT_PX: f64 = 10.0;

const DOT_GAP_PX: f64 = 2.0;

const DOT_PITCH_PX: f64 = DOT_PX + DOT_GAP_PX;

/// Room above the tallest column for the label of the target.
const PIN_ROOM_PX: f64 = 28.0;

/// Columns change colour one after the other, starting from the one beside the pin.
const STAGGER_MS: usize = 30;

/// One label of the axis every this many edges: the first step that leaves each label its room, so the values stay round.
const LABEL_STEPS: [usize; 2] = [4, 8];

const WIDEST_LABEL_STEP: usize = 16;

const FALLBACK_WIDTH: f64 = 420.0;

const DOT: &str =
    "size-2.5 shrink-0 rounded-full transition-colors duration-200 ease-(--ease-out-strong)";

const PIN_LABEL: &str = "bg-foreground text-background absolute top-0 left-0 flex h-5 w-max items-center rounded-md px-1.5 text-[11px] font-medium tabular-nums transition-transform duration-150 ease-(--ease-out-strong)";

const TITLE: &str = "Response time";

const UNIT: &str = "ms";

const NOUN: &str = "requests";

const PER_DOT: f64 = 20.0;

const BIN_WIDTH_MS: f64 = 100.0;

const REQUEST_COUNTS: [f64; 16] = [
    20.0, 60.0, 140.0, 200.0, 220.0, 180.0, 140.0, 120.0, 100.0, 80.0, 60.0, 60.0, 40.0, 40.0,
    20.0, 20.0,
];

const RESTING_EDGE: usize = 8;

const STRICT_EDGE: usize = 5;

const LOOSE_EDGE: usize = 12;

fn bins_of() -> Vec<HistogramBin> {
    REQUEST_COUNTS
        .iter()
        .enumerate()
        .map(|(index, count)| {
            let from = index as f64 * BIN_WIDTH_MS;
            let to = from + BIN_WIDTH_MS;
            HistogramBin {
                from,
                to,
                count: *count,
            }
        })
        .collect()
}

fn label_step_for(bin_count: usize, plot_width: f64) -> usize {
    for step in LABEL_STEPS {
        let gap_count = bin_count / step;
        let label_count = gap_count + 1;
        let room = plot_width / label_count as f64;
        if room >= LABEL_ROOM_PX {
            return step;
        }
    }
    WIDEST_LABEL_STEP
}

fn dot_count_of(bin: &HistogramBin, per_dot: f64) -> usize {
    let dots = bin.count / per_dot;
    js_round(dots) as usize
}

fn tallest_of(bins: &[HistogramBin], per_dot: f64) -> usize {
    let mut tallest = 1;
    for bin in bins {
        let dots = dot_count_of(bin, per_dot);
        tallest = tallest.max(dots);
    }
    tallest
}

/// The value an edge sits on: the start of the bin after it, or the end of the last bin.
fn edge_value_of(bins: &[HistogramBin], edge: usize) -> f64 {
    if let Some(bin) = bins.get(edge) {
        return bin.from;
    }
    let last = bins.last();
    last.map_or(0.0, |last| last.to)
}

fn count_past(bins: &[HistogramBin], edge: usize) -> f64 {
    let past = bins.get(edge..).unwrap_or_default();
    let counts: Vec<f64> = past.iter().map(|bin| bin.count).collect();
    sum_of(&counts)
}

/// How many columns lie between a column and the pin, on whichever side of it the column is.
fn distance_from_pin(column: usize, edge: usize) -> usize {
    if column >= edge {
        return column - edge;
    }
    let last_before = edge - 1;
    last_before - column
}

fn dot_tone_of(is_past_target: bool) -> &'static str {
    if is_past_target {
        return "bg-destructive";
    }
    "bg-primary"
}

/// Only the last label carries the unit, so the axis is not a row of the same two letters.
fn label_text_of(value: String, unit: &str, is_last: bool) -> String {
    if is_last {
        return format!("{value}{unit}");
    }
    value
}

fn axis_labels_of(bins: &[HistogramBin], unit: &str, plot_width: f64) -> Vec<AxisLabel> {
    let edge_count = bins.len() + 1;
    let step = label_step_for(bins.len(), plot_width);
    (0..edge_count)
        .filter(|edge| edge.is_multiple_of(step))
        .map(|edge| {
            let edge_value = edge_value_of(bins, edge);
            let value = format_count(edge_value);
            let is_last = edge == bins.len();
            AxisLabel {
                id: edge.to_string(),
                text: label_text_of(value, unit, is_last),
                ratio: edge as f64 / bins.len() as f64,
                is_strong: false,
            }
        })
        .collect()
}

fn range_text_of(bin: &HistogramBin, unit: &str) -> String {
    let from = format_count(bin.from);
    let to = format_count(bin.to);
    format!("{from} to {to}{unit}")
}

fn standing_of(is_past_target: bool) -> &'static str {
    if is_past_target {
        return "Slower than the target";
    }
    "Within the target"
}

/// A column of dots, one per `PER_DOT` readings, that turns red when it lies past the pin. The
/// further from the pin, the later it changes colour.
#[component]
fn DotColumn(dot_count: usize, is_past_target: bool, distance: usize) -> Element {
    let classes = cn(&[DOT, dot_tone_of(is_past_target)]);
    let delay_ms = distance * STAGGER_MS;
    rsx! {
        span { class: "flex min-w-0 flex-1 flex-col-reverse items-center gap-0.5",
            for dot in 0..dot_count {
                span {
                    key: "{dot}",
                    class: "{classes}",
                    style: "transition-delay:{delay_ms}ms",
                }
            }
        }
    }
}

/// Requests as dots in columns of their response time, with a pin that sets the target: every
/// column past it turns red, and the figure above says how many requests are slower.
#[component]
fn DotHistogram(target_edge: usize, on_target_edge_change: Callback<usize>) -> Element {
    let bins = use_hook(bins_of);
    let bin_total = bins.len();
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let bin_count = bin_total.max(1);
    let edge = target_edge.min(bin_total);
    let drag = use_step_drag(bin_total + 1, edge, on_target_edge_change, Placement::Edges);
    let tallest = tallest_of(&bins, PER_DOT);
    let columns_height = tallest as f64 * DOT_PITCH_PX;
    let plot_height = columns_height + PIN_ROOM_PX;
    let counts: Vec<f64> = bins.iter().map(|bin| bin.count).collect();
    let counted = sum_of(&counts);
    let total = counted.max(1.0);
    let slow_count = count_past(&bins, edge);
    let slow_share = slow_count / total;
    let slow_percent = js_round(slow_share * 100.0);
    let edge_value = edge_value_of(&bins, edge);
    let target_value = format_count(edge_value);
    let target_text = format!("{target_value}{UNIT}");
    let percent_text = js_number(slow_percent);
    let sentence = format!("{percent_text}% of {NOUN} are slower than {target_text}");
    let per_dot = js_number(PER_DOT);
    let summary = format!("{sentence}. One dot is {per_dot} {NOUN}.");
    let pin_ratio = edge as f64 / bin_count as f64;
    let pin_share = js_number(pin_ratio * 100.0);
    let rows: Vec<DataRow> = bins
        .iter()
        .enumerate()
        .map(|(column, bin)| DataRow {
            id: js_number(bin.from),
            label: range_text_of(bin, UNIT),
            cells: vec![
                format_count(bin.count),
                standing_of(column >= edge).to_string(),
            ],
        })
        .collect();
    let axis_labels = axis_labels_of(&bins, UNIT, plot_width.width());
    let slider_classes = cn(&[PLOT_SURFACE, "flex cursor-ew-resize items-end select-none"]);
    let slider_height = px_of(plot_height);
    let columns = vec![
        "Range".to_string(),
        NOUN.to_string(),
        "Against the target".to_string(),
    ];
    rsx! {
        ChartCard {
            title: TITLE,
            note: "Illustrative",
            summary,
            class: "w-full",
            p { class: "flex flex-wrap items-baseline gap-x-1.5",
                MotionNumber {
                    value: slow_percent,
                    suffix: "%",
                    class: "text-2xl leading-8 font-semibold",
                }
                span { class: "text-muted-foreground text-[13px]",
                    "of {NOUN} are slower than "
                    WordRoll {
                        text: target_text.clone(),
                        value: edge as f64,
                        class: "text-foreground font-medium tabular-nums",
                    }
                }
            }
            div { class: "flex flex-col",
                div {
                    role: "slider",
                    tabindex: "0",
                    "aria-label": "Target, in {UNIT}",
                    "aria-orientation": "horizontal",
                    "aria-valuemin": "0",
                    "aria-valuemax": "{bin_total}",
                    "aria-valuenow": "{edge}",
                    "aria-valuetext": "{sentence}",
                    class: "{slider_classes}",
                    style: "height:{slider_height}",
                    onresize: move |event| plot_width.measure(event),
                    onmounted: move |event| drag.mount(event),
                    onpointerdown: move |event| drag.start_drag(event),
                    onpointermove: move |event| drag.drag(event),
                    onpointerup: move |_| drag.end_drag(),
                    onpointercancel: move |_| drag.cancel_drag(),
                    onkeydown: move |event| drag.press_key(event),
                    for (column, bin) in bins.iter().enumerate() {
                        DotColumn {
                            key: "{bin.from}",
                            dot_count: dot_count_of(bin, PER_DOT),
                            is_past_target: column >= edge,
                            distance: distance_from_pin(column, edge),
                        }
                    }
                    span {
                        "aria-hidden": "true",
                        class: "pointer-events-none absolute inset-y-0 left-0 w-0 transition-transform duration-150 ease-(--ease-out-strong)",
                        style: "transform:translateX({pin_share}cqw)",
                        span { class: "bg-foreground absolute inset-y-0 left-0 w-0.5 -translate-x-1/2 rounded-full" }
                        span { class: "bg-foreground ring-card absolute -bottom-1.5 left-0 size-3 -translate-x-1/2 rounded-full ring-2" }
                        span {
                            class: PIN_LABEL,
                            style: "transform:translateX(-{pin_share}%)",
                            "{target_text}"
                        }
                    }
                }
                span { "aria-hidden": "true", class: "hairline-t border-border" }
                CategoryAxis { labels: axis_labels, class: "mt-2" }
            }
            p { class: "text-muted-foreground text-xs",
                "One dot is {per_dot} {NOUN}. Drag the pin, or use the arrow keys, to move the target"
            }
            DataTable { caption: TITLE, columns, rows }
        }
    }
}

/// Response times as a dot histogram with a target you drag: the share of requests slower than the
/// target rolls to its new value, and the columns past the pin change colour one after another.
#[component]
pub fn Chart10() -> Element {
    let mut target_edge = use_signal(|| RESTING_EDGE);
    let set_edge = move |edge: usize| target_edge.set(edge);
    let to_strict = positions_to(RESTING_EDGE, STRICT_EDGE);
    let to_loose = positions_to(STRICT_EDGE, LOOSE_EDGE);
    let to_resting = positions_to(LOOSE_EDGE, RESTING_EDGE);
    let slow = WalkOptions {
        start_after: 1500,
        step_ms: 260,
    };
    let fast = WalkOptions {
        start_after: 1800,
        step_ms: 110,
    };
    let back = WalkOptions {
        start_after: 1800,
        step_ms: 260,
    };
    let mut steps = walk_steps(&to_strict, set_edge, slow);
    steps.extend(walk_steps(&to_loose, set_edge, fast));
    steps.extend(walk_steps(&to_resting, set_edge, back));
    steps.push(AutoplayStep::new(1400.0, hold));
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(move || target_edge.set(RESTING_EDGE));
    let (demo, kept) = use_chart_demo(steps, options);
    let change_edge = use_callback(set_edge);
    rsx! {
        div {
            class: "flex min-h-[21.5rem] w-full max-w-[30rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            DotHistogram {
                target_edge: target_edge(),
                on_target_edge_change: change_edge,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
