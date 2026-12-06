use ndekoui_leptos::motion::{CubicBezier, Length, PresenceMotion, Target, Transition};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ARRIVE: Transition = SIZE_SPRING;

const ARRIVE_OPACITY: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = SIZE_SPRING;

const LEAVE_OPACITY: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ARRIVE_FADE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE_FADE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ARRIVE_OPACITY),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(LEAVE_OPACITY),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const SURFACE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        padding_top: Some(0.0),
        padding_bottom: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ARRIVE_OPACITY),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        padding_top: Some(0.0),
        padding_bottom: Some(0.0),
        opacity_transition: Some(LEAVE_OPACITY),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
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
    transition: ARRIVE_FADE,
    delay: 0.0,
    exit_transition: LEAVE_FADE,
    exit_delay: 0.0,
};

pub fn row_collapse_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ROW_VARIANTS
}

pub fn surface_collapse_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SURFACE_VARIANTS
}
