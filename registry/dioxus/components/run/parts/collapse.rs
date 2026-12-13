use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Length, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::{EASE_OUT_STRONG, INSTANT};

const OPEN: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    ..Target::NONE
};

const CLOSED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

/// The closed look, which the panel keeps while its content stays in the
/// page.
const CLOSED_STYLE: &str = "height:0px;opacity:0";

const MOTION: PresenceMotion = PresenceMotion {
    initial: CLOSED,
    animate: OPEN,
    exit: CLOSED,
    transition: Transition::tween(0.2, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.14, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

const STILL_MOTION: PresenceMotion = PresenceMotion {
    transition: INSTANT,
    exit_transition: INSTANT,
    ..MOTION
};

fn motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_MOTION;
    }
    MOTION
}

/// The presence draws nothing once the panel has closed: the panel then
/// rests at its closed look.
fn panel_style_of(style: String) -> String {
    if style.is_empty() {
        return CLOSED_STYLE.to_string();
    }
    style
}

fn inert_of(open: bool) -> Option<bool> {
    if open {
        return None;
    }
    Some(true)
}

/// A panel that folds and keeps its content in the page. Open, it takes the
/// height of its content without animating it, so a row that arrives
/// inside moves once, by its own presence. The padding leaves room for
/// focus rings and the margin takes it back, also when the panel is
/// closed.
#[component]
pub fn Collapse(open: bool, #[props(into)] id: String, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = use_presence(open, motion_of(should_reduce_motion()));
    let style = panel_style_of(presence.style());
    rsx! {
        div {
            id,
            inert: inert_of(open),
            class: "-m-1 overflow-hidden p-1",
            style,
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}
