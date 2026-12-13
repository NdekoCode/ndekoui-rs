//! A label that becomes its next value with the swap micro-interaction.

use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
pub fn SwapText(
    #[prop(into)] text: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || {
        let reduces = should_reduce_motion.get();
        swap_variants_of(reduces)
    });
    let swap = use_swap(text, |text: &String| text.clone());
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SWAP_TEXT, &caller_classes])
    });

    view! {
        <span class=classes>
            <For each=move || swap.rows() key=|row| row.key.clone() let:row>
                <SwapRow text=row.item presence=row.presence motion=variants />
            </For>
        </span>
    }
}

/// One value of the label, entering and leaving its place.
#[component]
fn SwapRow(text: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);

    view! {
        <span class=SWAP_ROW style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}
