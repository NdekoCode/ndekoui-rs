use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

/// The spring AnimatedSize resizes with. It starts from rest, so the fade
/// leads and the freed space closes after it at the pace the list follows,
/// instead of snapping shut.
const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ARRIVE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ARRIVE),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(LEAVE),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const SWAP_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const DOT_ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const DOT_LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const DOT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.4),
    ..Target::NONE
};

const DOT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: DOT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: DOT_HIDDEN,
    transition: DOT_ARRIVE,
    delay: 0.0,
    exit_transition: DOT_LEAVE,
    exit_delay: 0.0,
};

const DOT_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: DOT_ARRIVE,
    delay: 0.0,
    exit_transition: DOT_LEAVE,
    exit_delay: 0.0,
};

/// A row whose spacing sits inside it: its height and opacity close
/// together, or it only fades under reduced motion.
pub fn row_collapse_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

fn swap_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return SWAP_FADE;
    }
    SWAP_PRESENCE
}

fn dot_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return DOT_FADE;
    }
    DOT_PRESENCE
}

/// What one key shows: the swap keeps the last icon of a key that leaves,
/// as the React part keeps the last element of a key.
#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Element,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

/// An icon that becomes another: the old one shrinks out of focus while
/// the new one settles. The leaving icon keeps what it showed.
#[component]
pub fn Swap(
    /// Changes when the icon becomes another one.
    #[props(into)]
    swap_key: String,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_presence_of(should_reduce_motion());
    let content = SwapContent {
        key: swap_key,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    rsx! {
        for row in rows {
            SwapRow {
                key: "{row.key}",
                content: row.item,
                presence: row.presence,
                motion,
            }
        }
    }
}

/// One key's icon, entering, at rest or leaving.
#[component]
fn SwapRow(content: SwapContent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}

/// The primary dot of an unread notification. It shrinks away when the
/// notification is read.
#[component]
pub fn UnreadDot(is_unread: bool, class: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = dot_presence_of(should_reduce_motion());
    let dot = use_presence(is_unread, motion);
    let classes = cn(&["bg-primary block size-1.5 rounded-full", class]);
    rsx! {
        if dot.is_mounted() {
            span {
                aria_hidden: "true",
                class: classes,
                style: dot.style(),
                "data-ndekoui-presence": dot.mark(),
                onmounted: move |event| dot.on_mounted(event),
            }
        }
    }
}
