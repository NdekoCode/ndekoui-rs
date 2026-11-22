use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_id;
use ndekoui_leptos::use_prefers_reduced_motion;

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
pub fn Switch08() -> impl IntoView {
    let is_on = RwSignal::new(true);
    let id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = move || label_variants_of(should_reduce_motion.get());
    let state_label = move || state_label_of(is_on.get());
    let swap = use_swap(Signal::derive(state_label), |state_label: &&'static str| {
        *state_label
    });
    let swap_motion = Signal::derive(label_variants);
    let checked = Signal::derive(move || is_on.get());
    view! {
        <div class="inline-flex items-center gap-2">
            <Switch
                id=id.clone()
                checked=checked
                on_checked_change=move |value: bool| is_on.set(value)
                attr:aria-label="Auto-save"
            />
            <Label attr:r#for=id.clone() class="relative">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow state_label=row.item presence=row.presence motion=swap_motion />
                </For>
            </Label>
        </div>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    state_label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {state_label}
        </span>
    }
}
