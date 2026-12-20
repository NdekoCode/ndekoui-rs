//! The pause control of ndekoui's Word rotate page, as
//! `app/docs/word-rotate/word-rotate-pause.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::word_rotate::WordRotate;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CITIES: [&str; 5] = ["Kinshasa", "Lisbon", "Nairobi", "Osaka", "Toronto"];

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHRUNK: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const FULL_SIZE: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ICON_SWAP: PresenceMotion = PresenceMotion {
    initial: SHRUNK,
    animate: FULL_SIZE,
    exit: SHRUNK,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const ICON_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    ..ICON_SWAP
};

fn icon_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ICON_FADE;
    }
    ICON_SWAP
}

fn key_of_paused(is_paused: &bool) -> bool {
    *is_paused
}

/// The play icon while the names hold, else the pause icon.
#[component]
fn ControlIcon(presence: PresenceRow, is_paused: bool, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_paused {
                PlayIcon {}
            } else {
                PauseIcon {}
            }
        }
    }
}

#[component]
pub fn WordRotatePause() -> Element {
    let mut is_paused = use_signal(|| false);
    let paused = is_paused();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = icon_motion_of(should_reduce_motion());
    let icons = use_swap(&paused, key_of_paused);
    let rows = icons.rows();
    let cities = CITIES.map(str::to_string);

    rsx! {
        div { class: "flex items-center gap-3",
            p { class: "text-foreground text-lg font-medium",
                "Shipping from "
                WordRotate { words: cities.to_vec(), paused }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::IconSm,
                aria_label: "Pause the city names",
                aria_pressed: "{paused}",
                onclick: move |_| is_paused.toggle(),
                for row in rows {
                    ControlIcon {
                        key: "{row.key}",
                        presence: row.presence,
                        is_paused: row.item,
                        motion,
                    }
                }
            }
        }
    }
}
