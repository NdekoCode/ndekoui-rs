//! The easings, springs and presence presets the AI pieces share, each with
//! its reduced-motion fallback.

#![allow(dead_code, reason = "a project uses only some of the presets")]

use ndekoui_leptos::motion::{CubicBezier, Length, PresenceMotion, Target, Transition};

pub const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

pub const EASE_IN_OUT_STRONG: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

pub const SPRING: Transition = Transition::spring(0.3, 0.0);

pub const SLOW_SPRING: Transition = Transition::spring(0.5, 0.0);

pub const INSTANT: Transition = Transition::Instant;

pub const FADE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

pub fn spring_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    SPRING
}

pub fn slow_spring_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    SLOW_SPRING
}

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const RISE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(10.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-6.0),
        ..Target::NONE
    },
    transition: SPRING,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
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
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

/// A row added to or removed from a list: its height and opacity change, its
/// spacing sits inside it.
pub fn row_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    ROW_PRESENCE
}

pub fn rise_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    RISE_PRESENCE
}

pub fn fade_presence() -> PresenceMotion {
    FADE_PRESENCE
}
