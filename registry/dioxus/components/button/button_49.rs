use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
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

fn toggle_label_of(is_expanded: bool) -> &'static str {
    if is_expanded {
        return "Show less";
    }
    "Show more"
}

/// Switches between show more and show less, and turns its chevron.
#[component]
pub fn Button49() -> Element {
    let mut is_expanded = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = label_variants_of(should_reduce_motion());
    let label = toggle_label_of(is_expanded());
    let swap = use_swap(&label, |label: &&'static str| *label);
    let swap_rows = swap.rows();
    let toggle_expanded = move |_| is_expanded.toggle();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            class: "gap-1",
            onclick: toggle_expanded,
            aria_expanded: "{is_expanded()}",
            AnimatedSize {
                axis: SizeAxis::Width,
                r#as: AnimatedSizeAs::Span,
                content_class: "relative flex",
                for row in swap_rows {
                    SwapRow {
                        key: "{row.key}",
                        label: row.item,
                        presence: row.presence,
                        motion: label_variants,
                    }
                }
            }
            ChevronDownIcon { class: "-me-1 transition-[rotate] duration-200 ease-(--ease-out-strong) group-aria-expanded/button:rotate-180" }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}
