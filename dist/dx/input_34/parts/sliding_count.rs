//! A count that slides up or down as it changes, the way the counters
//! beside a field move.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const DIGIT_SHIFT_PX: f64 = 8.0;

const DIGIT_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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
    transition: DIGIT_TRANSITION,
    delay: 0.0,
    exit_transition: DIGIT_TRANSITION,
    exit_delay: 0.0,
};

/// The way a count moves from `previous` to `next`: down or up.
pub fn direction_of(previous: usize, next: usize) -> f64 {
    if next < previous {
        return -1.0;
    }
    1.0
}

/// The new count comes in from the side it moved towards, and the old one
/// leaves on the other, as motion's `custom` looks.
fn digit_variants_of(direction: f64) -> PresenceMotion {
    let offset = direction * DIGIT_SHIFT_PX;
    let enter = Target {
        opacity: Some(0.0),
        y: Some(offset),
        ..Target::NONE
    };
    let visible = Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    };
    let exit = Target {
        opacity: Some(0.0),
        y: Some(-offset),
        ..Target::NONE
    };
    PresenceMotion {
        initial: enter,
        animate: visible,
        exit,
        transition: DIGIT_TRANSITION,
        delay: 0.0,
        exit_transition: DIGIT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn variants_of(should_reduce_motion: bool, direction: f64) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    digit_variants_of(direction)
}

/// The slides of a count, each a `<span>` with `class`. The count of the
/// first render rests in place.
#[component]
pub fn SlidingCount(count: usize, direction: f64, class: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = variants_of(should_reduce_motion(), direction);
    let swap = use_swap(&count, |count: &usize| *count);
    let rows = swap.rows();
    rsx! {
        for row in rows {
            CountSlide {
                key: "{row.key}",
                count: row.item,
                presence: row.presence,
                motion,
                class,
            }
        }
    }
}

/// One count, entering and leaving its place.
#[component]
fn CountSlide(
    count: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    class: &'static str,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{count}"
        }
    }
}
