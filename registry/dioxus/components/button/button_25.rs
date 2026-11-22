use dioxus::prelude::*;
use ndekoui_dioxus::icons::BellIcon;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const INITIAL_UNREAD_COUNT: i32 = 3;

const MAX_SHOWN_COUNT: i32 = 99;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const BADGE_VARIANTS: PresenceMotion = PresenceMotion {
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

fn badge_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BADGE_VARIANTS
}

fn notifications_label_of(unread_count: i32) -> String {
    if unread_count == 0 {
        return "Notifications".to_string();
    }
    if unread_count == 1 {
        return "Notifications, 1 unread".to_string();
    }
    format!("Notifications, {unread_count} unread")
}

fn badge_text_of(unread_count: i32) -> String {
    if unread_count > MAX_SHOWN_COUNT {
        return format!("{}+", MAX_SHOWN_COUNT);
    }
    unread_count.to_string()
}

/// A bell with an unread count that clears when clicked.
#[component]
pub fn Button25() -> Element {
    let mut unread_count = use_signal(|| INITIAL_UNREAD_COUNT);
    let should_reduce_motion = use_prefers_reduced_motion();
    let badge_variants = badge_variants_of(should_reduce_motion());
    let has_unread = unread_count() > 0;
    let presence = use_presence(has_unread, badge_variants);
    let aria_label = notifications_label_of(unread_count());
    let text = badge_text_of(unread_count());
    let mark_all_as_read = move |_| unread_count.set(0);
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Icon,
            onclick: mark_all_as_read,
            aria_label,
            BellIcon {
            }
            if presence.is_mounted() {
                span {
                    class: "absolute -top-2 left-full -translate-x-1/2",
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    Badge { class: "bg-primary text-primary-foreground min-w-5 px-1 tabular-nums",
                        {text}
                    }
                }
            }
        }
    }
}
