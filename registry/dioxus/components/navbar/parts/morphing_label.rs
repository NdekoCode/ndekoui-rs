//! A label that swaps with a blur as its value changes, its width
//! following the new label.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

const LABEL: &str = "flex whitespace-nowrap";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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
    exit_transition: EXIT_TRANSITION,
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
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

/// Draws `children` for `value`; a new value swaps the label with a blur
/// while the width follows it.
#[component]
pub fn MorphingLabel(
    value: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = label_variants_of(should_reduce_motion());
    let swap = use_swap(&value, |value: &String| value.clone());
    let swap_rows = swap.rows();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LABEL, &caller_classes]);
    rsx! {
        AnimatedSize {
            axis: SizeAxis::Width,
            r#as: AnimatedSizeAs::Span,
            content_class: "relative flex",
            for row in swap_rows {
                MorphingRow {
                    key: "{row.key}",
                    presence: row.presence,
                    motion: label_variants,
                    class: classes.clone(),
                    {children.clone()}
                }
            }
        }
    }
}

/// One value of the label, entering and leaving its place.
#[component]
fn MorphingRow(
    presence: PresenceRow,
    motion: PresenceMotion,
    class: String,
    children: Element,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}
