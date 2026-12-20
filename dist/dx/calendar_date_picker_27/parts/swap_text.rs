//! A label that becomes its next value with the swap micro-interaction.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const SWAP_TEXT: &str = "relative flex min-w-0";

const SWAP_ROW: &str = "origin-left truncate";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

/// Small and blurred, out of sight.
const SWAP_AWAY: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_AWAY,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_AWAY,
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

/// A label that becomes its next value with the swap micro-interaction:
/// the old text shrinks away with a blur while the new one grows in its
/// place.
#[component]
pub fn SwapText(text: String, #[props(into)] class: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces = should_reduce_motion();
    let variants = swap_variants_of(reduces);
    let swap = use_swap(&text, |text: &String| text.clone());
    let swap_rows = swap.rows();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SWAP_TEXT, &caller_classes]);

    rsx! {
        span { class: classes,
            for row in swap_rows {
                SwapRow {
                    key: "{row.key}",
                    text: row.item,
                    presence: row.presence,
                    motion: variants,
                }
            }
        }
    }
}

/// One value of the label, entering and leaving its place.
#[component]
fn SwapRow(text: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        span {
            class: SWAP_ROW,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}
