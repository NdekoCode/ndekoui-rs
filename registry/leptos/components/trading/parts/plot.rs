#![allow(dead_code, reason = "a screen uses only some of the plot")]

use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::use_measured_size;

pub const PLOT_WIDTH: f64 = 1000.0;

const PLOT: &str = "focus-visible:ring-ring/25 relative w-full cursor-crosshair touch-pan-y rounded-md outline-none focus-visible:ring-[3px]";

const FALLBACK_WIDTH: f64 = 480.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: f64,
    pub max: f64,
}

impl Bounds {
    pub fn of(series: &[&[f64]]) -> Self {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for values in series {
            for value in *values {
                min = min.min(*value);
                max = max.max(*value);
            }
        }
        if min > max {
            return Self { min: 0.0, max: 1.0 };
        }
        let span = (max - min).max(0.01);
        let padding = span * 0.08;
        Self {
            min: min - padding,
            max: max + padding,
        }
    }

    pub fn top_of(&self, value: f64, height: f64) -> f64 {
        let span = self.max - self.min;
        let share = (self.max - value) / span;
        share * height
    }
}

pub fn left_share_of(index: usize, count: usize) -> f64 {
    let last_index = count.saturating_sub(1).max(1);
    index as f64 / last_index as f64
}

pub fn line_of(values: &[f64], bounds: Bounds, height: f64) -> String {
    let count = values.len();
    let mut path = String::new();
    for (index, value) in values.iter().enumerate() {
        let x = left_share_of(index, count) * PLOT_WIDTH;
        let y = bounds.top_of(*value, height);
        let mut command = 'L';
        if index == 0 {
            command = 'M';
        }
        let point = format!("{command}{x:.1} {y:.1}");
        path.push_str(&point);
    }
    path
}

pub fn area_of(line: &str, height: f64) -> String {
    if line.is_empty() {
        return String::new();
    }
    format!("{line}V{height}H0Z")
}

fn index_at(x: f64, width: f64, count: usize) -> usize {
    let last_index = count.saturating_sub(1) as f64;
    let share = (x / width).clamp(0.0, 1.0);
    let place = (share * last_index).round();
    place as usize
}

fn stepped_of(key: &str, current: usize, count: usize) -> Option<usize> {
    let last_index = count.saturating_sub(1);
    match key {
        "ArrowRight" => {
            let next = current + 1;
            Some(next.min(last_index))
        }
        "ArrowLeft" => Some(current.saturating_sub(1)),
        "Home" => Some(0),
        "End" => Some(last_index),
        _ => None,
    }
}

#[component]
pub fn ReadPlot(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] count: Signal<usize>,
    height: f64,
    #[prop(into)] active: Signal<Option<usize>>,
    #[prop(into)] on_active: Callback<Option<usize>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let measured = use_measured_size();
    let width = Memo::new(move |_| {
        let size = measured.size();
        size.map_or(FALLBACK_WIDTH, |size| size.width).max(1.0)
    });
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[PLOT, &caller_classes])
    };
    let point = move |event: PointerEvent| {
        let x = f64::from(event.offset_x());
        let index = index_at(x, width.get_untracked(), count.get_untracked());
        on_active.run(Some(index));
    };
    let leave = move |event: PointerEvent| {
        if event.pointer_type() == "mouse" {
            on_active.run(None);
        }
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            on_active.run(None);
            return;
        }
        let count = count.get_untracked();
        let last_index = count.saturating_sub(1);
        let current = active.get_untracked().unwrap_or(last_index);
        let Some(next) = stepped_of(&key, current, count) else {
            return;
        };
        event.prevent_default();
        on_active.run(Some(next));
    };
    let guide = move || {
        let index = active.get()?;
        let left = left_share_of(index, count.get()) * width.get();
        let rule = view! {
            <span
                aria-hidden="true"
                class="border-foreground/30 pointer-events-none absolute inset-y-0 left-0 border-l border-dashed"
                style=format!("transform:translateX({left:.1}px)")
            ></span>
        };
        Some(rule)
    };
    view! {
        <div
            node_ref=measured.node()
            role="group"
            tabindex="0"
            aria-label=label
            class=classes
            style=format!("height:{height}px")
            on:pointermove=point
            on:pointerdown=point
            on:pointerleave=leave
            on:keydown=press_key
            on:blur=move |_| on_active.run(None)
        >
            <div class="pointer-events-none absolute inset-0">{children()}</div>
            {guide}
        </div>
    }
}

#[component]
pub fn PlotDot(
    #[prop(into)] left_share: Signal<f64>,
    #[prop(into)] top: Signal<f64>,
    color: &'static str,
) -> impl IntoView {
    let place = move || {
        let left = left_share.get() * 100.0;
        let top = top.get();
        format!("left:{left:.2}%;top:{top:.1}px;background-color:{color}")
    };
    view! {
        <span
            aria-hidden="true"
            class="ring-card absolute size-2.5 -translate-1/2 rounded-full ring-2"
            style=place
        ></span>
    }
}
