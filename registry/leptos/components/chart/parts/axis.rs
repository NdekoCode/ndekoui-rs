#![allow(dead_code, reason = "each chart uses only some of the axis pieces")]

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::format::px_of;
use super::path::y_of;
use super::scale::{Scale, column_center_of, percent_of};

pub const LABEL_ROOM_PX: f64 = 56.0;

const TICK: &str =
    "text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px] tabular-nums";

const GRIDLINE: &str = "hairline-t absolute inset-x-0";

const LABEL: &str = "absolute top-0 text-[11px] whitespace-nowrap tabular-nums";

pub type TickFormat = fn(f64) -> String;

#[component]
pub fn ValueAxis(
    #[prop(into)] scale: Signal<Scale>,
    #[prop(into)] height: Signal<f64>,
    #[prop(into)] format: Signal<TickFormat>,
    #[prop(into, optional)] class: Option<String>,
) -> impl IntoView {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative w-9 shrink-0", &caller_classes]);
    let style = move || {
        let size = px_of(height.get());
        format!("height:{size}")
    };
    let ticks = move || {
        let scale = scale.get();
        let height = height.get();
        let domain = scale.domain();
        let format = format.get();
        scale
            .ticks
            .iter()
            .map(|tick| {
                let y = y_of(*tick, domain, height);
                let top = px_of(y);
                let text = format(*tick);
                view! {
                    <span class=TICK style=format!("top:{top}")>
                        {text}
                    </span>
                }
            })
            .collect_view()
    };
    view! {
        <div aria-hidden="true" class=classes style=style>
            {ticks}
        </div>
    }
}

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
pub fn GridLines(
    #[prop(into)] scale: Signal<Scale>,
    #[prop(into)] height: Signal<f64>,
) -> impl IntoView {
    let lines = move || {
        let scale = scale.get();
        let height = height.get();
        let domain = scale.domain();
        scale
            .ticks
            .iter()
            .map(|tick| {
                let y = y_of(*tick, domain, height);
                let top = px_of(y);
                let tone = grid_tone_of(*tick, &scale);
                let classes = cn(&[GRIDLINE, tone]);
                view! { <span class=classes style=format!("top:{top}")></span> }
            })
            .collect_view()
    };
    view! {
        <div aria-hidden="true" class="pointer-events-none absolute inset-0">
            {lines}
        </div>
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AxisLabel {
    pub id: String,
    pub text: String,
    pub ratio: f64,
    pub is_strong: bool,
}

pub fn label_step_of(count: usize, plot_width: f64) -> usize {
    let fitting = (plot_width / LABEL_ROOM_PX).floor();
    let label_count = fitting.max(1.0);
    let step = (count as f64 / label_count).ceil();
    let at_least_one = step.max(1.0);
    at_least_one as usize
}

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
    #[prop(into)] labels: Signal<Vec<AxisLabel>>,
    #[prop(optional)] align: LabelAlign,
    #[prop(into, optional)] class: Option<String>,
) -> impl IntoView {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative h-4", &caller_classes]);
    let written = move || {
        labels
            .get()
            .into_iter()
            .map(|label| {
                let tone = strong_of(label.is_strong);
                let label_classes = cn(&[LABEL, tone]);
                let style = label_style_of(&label, align);
                view! {
                    <span class=label_classes style=style>
                        {label.text}
                    </span>
                }
            })
            .collect_view()
    };
    view! {
        <div aria-hidden="true" class=classes>
            {written}
        </div>
    }
}
