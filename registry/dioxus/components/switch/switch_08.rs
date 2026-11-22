use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_id;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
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

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn state_label_of(is_on: bool) -> &'static str {
    if is_on {
        return "On";
    }
    "Off"
}

/// A switch whose On and Off label swaps as it changes.
#[component]
pub fn Switch08() -> Element {
    let mut is_on = use_signal(|| true);
    let id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = label_variants_of(should_reduce_motion());
    let state_label = state_label_of(is_on());
    let swap = use_swap(&state_label, |state_label: &&'static str| *state_label);
    let swap_rows = swap.rows();
    let checked = is_on();
    rsx! {
        div { class: "inline-flex items-center gap-2",
            Switch {
                id: "{id}",
                checked,
                on_checked_change: move |value: bool| is_on.set(value),
                aria_label: "Auto-save",
            }
            Label { r#for: "{id}", class: "relative",
                for row in swap_rows {
                    SwapRow {
                        key: "{row.key}",
                        state_label: row.item,
                        presence: row.presence,
                        motion: label_variants,
                    }
                }
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(state_label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{state_label}"
        }
    }
}
