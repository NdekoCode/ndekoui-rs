use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, Length, PresenceMotion, Target, Transition};
use ndekoui_leptos::use_prefers_reduced_motion;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const COLLAPSED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: COLLAPSED,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: COLLAPSED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

pub const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

/// Rows that join or leave a list open and close their own height, so what
/// follows slides.
pub fn use_height_presence() -> Signal<PresenceMotion> {
    let should_reduce_motion = use_prefers_reduced_motion();
    Signal::derive(move || height_presence_of(should_reduce_motion.get()))
}
