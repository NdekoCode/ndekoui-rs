use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const RATINGS: [&str; 5] = ["Awful", "Poor", "Okay", "Good", "Amazing"];
const INITIAL_RATING: f64 = 3.0;
const MAX_RATING: f64 = RATINGS.len() as f64;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FACE: &str = "size-6 shrink-0";

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

/// The name of a rating from 1 to 5.
fn rating_label_of(rating: f64) -> &'static str {
    let position = rating - 1.0;
    let index = position as usize;
    let label = RATINGS.get(index);
    label.copied().unwrap_or_default()
}

#[component]
fn AwfulFace(class: &'static str) -> Element {
    let class = cn(&[FACE, class]);
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class,
            circle { "cx": "12", "cy": "12", "r": "9.25" }
            path { "d": "M7.75 8.5 10 9.5M16.25 8.5 14 9.5" }
            path { "d": "M9 11.5h.01M15 11.5h.01", "stroke-width": "2.25" }
            path { "d": "M8.75 16.75c.8-1 1.9-1.5 3.25-1.5s2.45.5 3.25 1.5" }
        }
    }
}

#[component]
fn AmazingFace(class: &'static str) -> Element {
    let class = cn(&[FACE, class]);
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class,
            circle { "cx": "12", "cy": "12", "r": "9.25" }
            path { "d": "M8 10.25c.5-.9 1.75-.9 2.25 0M13.75 10.25c.5-.9 1.75-.9 2.25 0" }
            path { "d": "M8.25 13.5h7.5c-.4 2-1.9 3.25-3.75 3.25s-3.35-1.25-3.75-3.25Z" }
        }
    }
}

/// A rating whose name swaps above the track, between a sad and a happy
/// face.
#[component]
pub fn Slider17() -> Element {
    let mut rating = use_signal(|| INITIAL_RATING);
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_motion = label_variants_of(should_reduce_motion());
    let current = rating();
    let rating_label = rating_label_of(current);
    let labels = use_swap(&rating_label, |label: &&'static str| *label);
    let label_rows = labels.rows();
    let slider_value = vec![current];
    let thumb_labels = vec!["Rate your experience".to_string()];
    let change_rating = move |values: Vec<f64>| {
        let next_rating = first_value_of(&values);
        rating.set(next_rating);
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            div { class: "flex items-center justify-between gap-2",
                Label { "Rate your experience" }
                span { class: "relative flex text-[13px] font-medium",
                    for row in label_rows {
                        LabelRow {
                            key: "{row.key}",
                            label: row.item,
                            presence: row.presence,
                            motion: label_motion,
                        }
                    }
                }
            }
            div { class: "flex items-center gap-2",
                AwfulFace { class: "text-muted-foreground" }
                Slider {
                    value: slider_value,
                    on_value_change: change_rating,
                    min: 1.0,
                    max: MAX_RATING,
                    thumb_labels,
                }
                AmazingFace { class: "text-muted-foreground" }
            }
        }
    }
}

/// One rating's name, entering and leaving its place.
#[component]
fn LabelRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}
