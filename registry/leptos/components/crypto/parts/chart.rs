#![allow(dead_code, reason = "each screen uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;

const VIEW_WIDTH: f64 = 100.0;

const VIEW_HEIGHT: f64 = 40.0;

const INSET: f64 = 3.0;

fn bounds_of(values: &[f64]) -> (f64, f64) {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for value in values {
        low = low.min(*value);
        high = high.max(*value);
    }
    (low, high)
}

pub fn line_path_of(values: &[f64]) -> String {
    let (low, high) = bounds_of(values);
    let span = (high - low).max(f64::EPSILON);
    let drawn_height = VIEW_HEIGHT - 2.0 * INSET;
    let last = values.len().saturating_sub(1).max(1) as f64;
    let mut path = String::new();
    for (index, value) in values.iter().enumerate() {
        let x = index as f64 / last * VIEW_WIDTH;
        let share = (value - low) / span;
        let y = VIEW_HEIGHT - INSET - share * drawn_height;
        let command = command_of(index);
        path.push_str(&format!("{command}{x:.2} {y:.2}"));
    }
    path
}

fn command_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}

pub fn area_path_of(values: &[f64]) -> String {
    let line = line_path_of(values);
    format!("{line}L{VIEW_WIDTH} {VIEW_HEIGHT}L0 {VIEW_HEIGHT}Z")
}

const CHART: &str = "block w-full overflow-visible";

const LINE: &str =
    "stroke-primary fill-none stroke-[1.75] [stroke-linecap:round] [stroke-linejoin:round]";

const AREA: &str = "fill-primary/10 stroke-none";

#[component]
pub fn TrendChart(
    #[prop(into)] values: Signal<Vec<f64>>,
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[CHART, &caller_classes])
    };
    let line = move || line_path_of(&values.get());
    let area = move || area_path_of(&values.get());
    let view_box = format!("0 0 {VIEW_WIDTH} {VIEW_HEIGHT}");
    view! {
        <svg
            role="img"
            aria-label=move || label.get()
            viewBox=view_box
            preserveAspectRatio="none"
            class=classes
        >
            <path d=area class=AREA />
            <path d=line vector-effect="non-scaling-stroke" class=LINE />
        </svg>
    }
}
