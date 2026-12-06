use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::slider::{
    Slider as SliderPrimitive, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::label::Label;
use crate::components::ui::slider::SliderThumbValue;

const RATINGS: [&str; 5] = ["Awful", "Poor", "Okay", "Good", "Amazing"];

const RATING_COUNT: f64 = 5.0;

const INITIAL_RATING: usize = 3;

const CONTROL: &str =
    "relative flex w-full touch-none items-center py-2 select-none data-disabled:opacity-50";

const TRACK: &str = "bg-foreground/10 relative h-1 w-full grow rounded-full";

const THUMB: &str = concat!(
    "group/thumb block size-4 shrink-0 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.18)] hairline-ring ring-foreground/15 outline-none ",
    "transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) has-focus-visible:ring-[3px] has-focus-visible:ring-ring/30 data-dragging:scale-110",
);

const BUBBLE_LOOK: &str = concat!(
    "mb-2.5 rounded-lg bg-transparent px-2 py-1 text-popover-foreground ",
    "[--bubble-top:var(--popover)] [--bubble-bottom:color-mix(in_oklab,var(--popover),var(--primary)_9%)] ",
    "bg-linear-to-b from-(--bubble-top) to-(--bubble-bottom) hairline-ring ring-border shadow-md shadow-black/6",
);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const FACE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const DOT_EYES: &str = "M9 10.5h.01M15 10.5h.01";

fn face_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    FACE_VARIANTS
}

fn rating_label_of(rating: usize) -> &'static str {
    let index = rating.saturating_sub(1);
    let label = RATINGS.get(index);
    label.copied().unwrap_or_default()
}

/// What the thumb announces: the rating's word instead of its number.
fn rating_text_of((_formatted_value, rating, _index): (String, f64, usize)) -> String {
    let whole_rating = rating as usize;
    rating_label_of(whole_rating).to_string()
}

fn first_rating_of(values: &[f64]) -> usize {
    let first = values.first();
    let value = first.copied().unwrap_or_default();
    value as usize
}

/// The features drawn inside the face for a rating, from a frown to a
/// grin.
fn face_features_of(rating: usize) -> Element {
    match rating {
        1 => rsx! {
            path { "d": "M7.75 7.75 10 8.75M16.25 7.75 14 8.75" }
            path { "d": DOT_EYES, "stroke-width": "2.25" }
            path { "d": "M8.75 16.75c.8-1 1.9-1.5 3.25-1.5s2.45.5 3.25 1.5" }
        },
        2 => rsx! {
            path { "d": DOT_EYES, "stroke-width": "2.25" }
            path { "d": "M9 16.25c.75-.65 1.75-1 3-1s2.25.35 3 1" }
        },
        3 => rsx! {
            path { "d": DOT_EYES, "stroke-width": "2.25" }
            path { "d": "M9 15.5h6" }
        },
        4 => rsx! {
            path { "d": DOT_EYES, "stroke-width": "2.25" }
            path { "d": "M9 14.5c.75.85 1.75 1.25 3 1.25s2.25-.4 3-1.25" }
        },
        5 => rsx! {
            path { "d": "M8 10.25c.5-.9 1.75-.9 2.25 0M13.75 10.25c.5-.9 1.75-.9 2.25 0" }
            path { "d": "M8.25 13.5h7.5c-.4 2-1.9 3.25-3.75 3.25s-3.35-1.25-3.75-3.25Z" }
        },
        _ => rsx! {},
    }
}

#[component]
fn RatingFace(rating: usize) -> Element {
    let features = face_features_of(rating);
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class: "size-6",
            circle { "cx": "12", "cy": "12", "r": "9.25" }
            {features}
        }
    }
}

/// One rating's face, entering and leaving its place.
#[component]
fn SwappingFace(rating: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            RatingFace { rating }
        }
    }
}

/// A rating slider whose bubble names the rating, beside a face that
/// swaps with a blur as the rating changes.
#[component]
pub fn Slider18() -> Element {
    let mut rating = use_signal(|| INITIAL_RATING);
    let should_reduce_motion = use_prefers_reduced_motion();
    let face_variants = face_variants_of(should_reduce_motion());
    let current = rating();
    let slider_value = vec![current as f64];
    let rating_label = rating_label_of(current);
    let change_rating = move |values: Vec<f64>| {
        let next_rating = first_rating_of(&values);
        rating.set(next_rating);
    };
    let swap = use_swap(&current, |rating: &usize| *rating);
    let swap_rows = swap.rows();
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Label { "Rate your experience" }
            div { class: "flex items-center gap-3",
                SliderPrimitive {
                    value: slider_value,
                    on_value_change: change_rating,
                    min: 1.0,
                    max: RATING_COUNT,
                    class: "w-full",
                    SliderControl { class: CONTROL,
                        SliderTrack { class: TRACK,
                            SliderIndicator { class: "bg-primary rounded-full" }
                            SliderThumb {
                                aria_label: "Rate your experience",
                                value_text: rating_text_of,
                                class: THUMB,
                                SliderThumbValue { class: BUBBLE_LOOK, "{rating_label}" }
                            }
                        }
                    }
                }
                span { class: "relative flex shrink-0",
                    for row in swap_rows {
                        SwappingFace {
                            key: "{row.key}",
                            rating: row.item,
                            presence: row.presence,
                            motion: face_variants,
                        }
                    }
                }
            }
        }
    }
}
