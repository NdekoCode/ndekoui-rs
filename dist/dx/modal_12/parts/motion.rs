use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, TravelGroup, use_travel,
};

/// How a swapped content crossfades.
pub const SWAP_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const MORPH_SPRING: Transition = Transition::spring(0.3, 0.0);

const PRESENCE_IN: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const PRESENCE_OUT: Transition = Transition::tween(0.14, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_SWAP: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_SWAP: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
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

const FADE_SWAP: PresenceMotion = PresenceMotion {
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

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

/// What a swap changes: an icon shrinks out of focus, a label only blurs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwapKind {
    #[default]
    Icon,
    Label,
}

/// How a swapped content leaves and arrives.
pub fn swap_variants_of(should_reduce_motion: bool, kind: SwapKind) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_SWAP;
    }
    if kind == SwapKind::Label {
        return LABEL_SWAP;
    }
    ICON_SWAP
}

/// A row added to or removed from a list: its height opens or collapses,
/// so the rows after it slide.
pub fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

pub fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    CHIP_PRESENCE
}

pub fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH_SPRING
}

/// The mark behind the picked choice of a group; it travels to the next
/// pick, as an element with a `layoutId`.
#[component]
pub fn TravelMark(travel: TravelGroup, transition: Transition, class: &'static str) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}
