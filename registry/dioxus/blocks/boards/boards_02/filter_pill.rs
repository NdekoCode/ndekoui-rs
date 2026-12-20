use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, FADE};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const PILL: &str = "surface-raised pointer-events-auto flex h-10 items-center gap-3 rounded-full pr-1.5 pl-4 text-[13px]";

const PILL_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(8.0),
    scale: Some(0.97),
    ..Target::NONE
};

const PILL_SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const PILL_PRESENCE: PresenceMotion = PresenceMotion {
    initial: PILL_HIDDEN,
    animate: PILL_SHOWN,
    exit: PILL_HIDDEN,
    transition: FADE,
    delay: 0.0,
    exit_transition: PILL_OUT,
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

const PILL_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: FADE,
    delay: 0.0,
    exit_transition: PILL_OUT,
    exit_delay: 0.0,
};

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PILL_FADE;
    }
    PILL_PRESENCE
}

fn hidden_label_of(count: usize) -> &'static str {
    if count == 1 {
        return "task hidden by filters";
    }
    "tasks hidden by filters"
}

/// Floats over the board while filters hide tasks, so the board itself
/// never moves.
#[component]
pub fn FilterPill(hidden_count: usize, on_clear: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = pill_motion_of(should_reduce_motion());
    let is_visible = hidden_count > 0;
    let presence = use_presence(is_visible, motion);
    let count_value = hidden_count as f64;
    let hidden_label = hidden_label_of(hidden_count);
    rsx! {
        div { class: "pointer-events-none absolute inset-x-0 bottom-4 z-10 flex justify-center px-4",
            if presence.is_mounted() {
                div {
                    role: "status",
                    class: PILL,
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    span { class: "flex items-center gap-1",
                        MotionNumber { value: count_value, class: "font-medium" }
                        WordRoll {
                            text: hidden_label,
                            value: count_value,
                            class: "text-muted-foreground",
                        }
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_clear.call(()),
                        XIcon {}
                        "Clear filters"
                    }
                }
            }
        }
    }
}
