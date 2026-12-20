#![allow(dead_code, reason = "each chart uses only some of the axis pieces")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::format::px_of;
use super::path::y_of;
use super::scale::{Domain, Scale, column_center_of, percent_of};

/// The least room one label of the category axis needs, text and breathing space.
pub const LABEL_ROOM_PX: f64 = 56.0;

const TICK: &str =
    "text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px] tabular-nums";

const GRIDLINE: &str = "hairline-t absolute inset-x-0";

const LABEL: &str = "absolute top-0 text-[11px] whitespace-nowrap tabular-nums";

fn top_style_of(tick: f64, domain: Domain, height: f64) -> String {
    let y = y_of(tick, domain, height);
    let top = px_of(y);
    format!("top:{top}")
}

/// The figures of the value axis, one per gridline, in a column beside the plot.
#[component]
pub fn ValueAxis(
    scale: Scale,
    height: f64,
    format: Callback<f64, String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative w-9 shrink-0", &caller_classes]);
    let size = px_of(height);
    let domain = scale.domain();
    rsx! {
        div {
            "aria-hidden": "true",
            class: "{classes}",
            style: "height:{size}",
            for tick in scale.ticks.iter().copied() {
                span {
                    key: "{tick}",
                    class: TICK,
                    style: top_style_of(tick, domain, height),
                    {format.call(tick)}
                }
            }
        }
    }
}

/// Zero is drawn stronger when values go below it, since bars start there.
pub fn grid_tone_of(tick: f64, scale: &Scale) -> &'static str {
    let is_zero = tick == 0.0;
    let crosses_zero = scale.min < 0.0;
    let is_strong = is_zero && crosses_zero;
    if is_strong {
        return "border-foreground/25";
    }
    "border-border"
}

#[component]
pub fn GridLines(scale: Scale, height: f64) -> Element {
    let domain = scale.domain();
    rsx! {
        div {
            "aria-hidden": "true",
            class: "pointer-events-none absolute inset-0",
            for tick in scale.ticks.iter().copied() {
                span {
                    key: "{tick}",
                    class: cn(&[GRIDLINE, grid_tone_of(tick, &scale)]),
                    style: top_style_of(tick, domain, height),
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AxisLabel {
    pub id: String,
    pub text: String,
    /// From 0 at the left edge of the plot to 1 at its right edge.
    pub ratio: f64,
    pub is_strong: bool,
}

/// Every how many positions a label is written, so the labels that are written never touch.
pub fn label_step_of(count: usize, plot_width: f64) -> usize {
    let fitting = (plot_width / LABEL_ROOM_PX).floor();
    let label_count = fitting.max(1.0);
    let step = (count as f64 / label_count).ceil();
    let at_least_one = step.max(1.0);
    at_least_one as usize
}

/// The labels kept when one in `step` is written, counted back from the last so the latest is always named.
pub fn spaced_labels_of(labels: Vec<AxisLabel>, step: usize) -> Vec<AxisLabel> {
    let last_index = labels.len().saturating_sub(1);
    labels
        .into_iter()
        .enumerate()
        .filter(|(index, _)| {
            let from_last = last_index - index;
            from_last.is_multiple_of(step)
        })
        .map(|(_, label)| label)
        .collect()
}

/// One label per position, under the middle of its column, written as often as the room allows.
/// The one at `strong_index`, such as today, is set stronger.
pub fn position_labels_of(
    labels: &[String],
    plot_width: f64,
    strong_index: Option<usize>,
) -> Vec<AxisLabel> {
    let count = labels.len();
    let all: Vec<AxisLabel> = labels
        .iter()
        .enumerate()
        .map(|(index, text)| AxisLabel {
            id: format!("{index}-{text}"),
            text: text.clone(),
            ratio: column_center_of(index, count),
            is_strong: strong_index == Some(index),
        })
        .collect();
    let step = label_step_of(count, plot_width);
    spaced_labels_of(all, step)
}

fn strong_of(is_strong: bool) -> &'static str {
    if is_strong {
        return "text-foreground font-medium";
    }
    "text-muted-foreground"
}

/// A spread label slides from its left edge to its right edge as it crosses the plot; a centred
/// label sits under its mark, for the few wide columns of a bar chart.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LabelAlign {
    #[default]
    Spread,
    Center,
}

fn label_style_of(label: &AxisLabel, align: LabelAlign) -> String {
    let left = percent_of(label.ratio);
    if align == LabelAlign::Center {
        return format!("left:{left};transform:translateX(-50%)");
    }
    let shift = percent_of(-label.ratio);
    format!("left:{left};transform:translateX({shift})")
}

#[component]
pub fn CategoryAxis(
    labels: Vec<AxisLabel>,
    #[props(default)] align: LabelAlign,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative h-4", &caller_classes]);
    rsx! {
        div { "aria-hidden": "true", class: "{classes}",
            for label in labels {
                span {
                    key: "{label.id}",
                    class: cn(&[LABEL, strong_of(label.is_strong)]),
                    style: label_style_of(&label, align),
                    "{label.text}"
                }
            }
        }
    }
}
