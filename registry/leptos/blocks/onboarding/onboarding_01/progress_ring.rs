use std::f64::consts::PI;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ProgressRingSize {
    Sm,
    #[default]
    Md,
}

const RING: &str = "relative inline-flex shrink-0 items-center justify-center";

const FILL: &str =
    "stroke-primary transition-[stroke-dashoffset] duration-500 ease-(--ease-out-strong)";

const RADIUS: f64 = 15.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RADIUS;

const fn size_class_of(size: ProgressRingSize) -> &'static str {
    match size {
        ProgressRingSize::Sm => "size-5",
        ProgressRingSize::Md => "size-9",
    }
}

const fn stroke_width_of(size: ProgressRingSize) -> &'static str {
    match size {
        ProgressRingSize::Sm => "5",
        ProgressRingSize::Md => "3",
    }
}

/// The part of the ring that stays empty. No step yet counts as nothing
/// done.
fn empty_length_of(done: usize, total: usize) -> f64 {
    if total == 0 {
        return CIRCUMFERENCE;
    }
    let done_steps = done as f64;
    let all_steps = total as f64;
    let ratio = done_steps / all_steps;
    let share = ratio.min(1.0);
    let rest = 1.0 - share;
    CIRCUMFERENCE * rest
}

/// With nothing done the stroke is hidden: a round cap would leave a dot.
fn hidden_class_of(is_empty: bool) -> &'static str {
    if is_empty {
        return "invisible";
    }
    ""
}

/// A ring that fills as steps are done. The stroke eases to its new length
/// once per step, which is the only time it is painted again.
#[component]
pub fn ProgressRing(
    #[prop(into)] done: Signal<usize>,
    total: usize,
    #[prop(optional)] size: ProgressRingSize,
    /// What sits in the middle of the ring: a count, or nothing.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let stroke_width = stroke_width_of(size);
    let ring_class = cn(&[RING, size_class_of(size)]);
    let dash_array = number_text(CIRCUMFERENCE);
    let dash_offset = move || {
        let empty = empty_length_of(done.get(), total);
        number_text(empty)
    };
    let fill_class = move || {
        let is_empty = done.get() == 0;
        cn(&[FILL, hidden_class_of(is_empty)])
    };
    let middle = children.map(|children| children());
    view! {
        <span class=ring_class>
            <svg aria-hidden="true" viewBox="0 0 36 36" class="absolute inset-0 size-full -rotate-90">
                <circle
                    cx="18"
                    cy="18"
                    r="15"
                    fill="none"
                    stroke-width=stroke_width
                    class="stroke-foreground/10"
                ></circle>
                <circle
                    cx="18"
                    cy="18"
                    r="15"
                    fill="none"
                    stroke-width=stroke_width
                    stroke-linecap="round"
                    stroke-dasharray=dash_array
                    stroke-dashoffset=dash_offset
                    class=fill_class
                ></circle>
            </svg>
            {middle}
        </span>
    }
}
