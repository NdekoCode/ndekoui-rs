use ndekoui_leptos::motion::{CubicBezier, Length, PresenceMotion, Target, Transition};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_SHOWN: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    ..Target::NONE
};

/// Rows whose focus ring must stay visible: they clip only while they grow or shrink.
const REVEAL_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const REVEAL_SHOWN: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    rest_css: &[("overflow", "visible")],
    ..Target::NONE
};

const SETTLE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const SETTLE_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const RISE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(4.0),
    ..Target::NONE
};

const RISE_SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: ROW_SHOWN,
    exit: ROW_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const REVEAL_PRESENCE: PresenceMotion = PresenceMotion {
    initial: REVEAL_HIDDEN,
    animate: REVEAL_SHOWN,
    exit: REVEAL_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const SETTLE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SETTLE_HIDDEN,
    animate: SETTLE_SHOWN,
    exit: SETTLE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const RISE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: RISE_HIDDEN,
    animate: RISE_SHOWN,
    exit: RISE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

/// The slide of the attachments that close a removed one's gap. Reduced
/// motion moves them at once: the slide is skipped then.
pub const LAYOUT_SPRING: Transition = Transition::spring(0.3, 0.0);

/// A turn opens its height as it comes; with reduced motion it only fades.
pub fn row_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    ROW_PRESENCE
}

/// A sidebar row opens its height, clipped only while it moves; with
/// reduced motion it only fades.
pub fn reveal_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    REVEAL_PRESENCE
}

/// An attachment settles in from a hair smaller; with reduced motion it
/// only fades.
pub fn settle_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SETTLE_PRESENCE
}

/// A notice or the suggestions rise in; with reduced motion they only fade.
pub fn rise_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    RISE_PRESENCE
}

/// The fade of the lines under a reply.
pub fn fade_presence() -> PresenceMotion {
    FADE_PRESENCE
}
