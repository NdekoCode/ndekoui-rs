use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const REMOVE_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const REMOVE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: REMOVE_TRANSITION,
    delay: 0.0,
    exit_transition: REMOVE_TRANSITION,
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
    transition: REMOVE_TRANSITION,
    delay: 0.0,
    exit_transition: REMOVE_TRANSITION,
    exit_delay: 0.0,
};

fn remove_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    REMOVE_VARIANTS
}

/// A taller outline tag with a roomy remove button.
#[component]
pub fn Badge13() -> impl IntoView {
    let is_shown = RwSignal::new(true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let remove_variants = move || remove_variants_of(should_reduce_motion.get());
    let presence = use_presence(
        Signal::derive(move || is_shown.get()),
        Signal::derive(remove_variants),
    );
    let remove = move |_| is_shown.set(false);
    view! {
        <Show when=move || presence.is_mounted()>
            <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
                <Badge variant=BadgeVariant::Outline class="h-7 gap-0 ps-2 pe-0">
                    "Research"
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        class="text-muted-foreground hover:text-foreground rounded-[inherit]"
                        attr:aria-label="Remove Research tag"
                        on_click=remove
                    >
                        <XIcon class="size-3.5" />
                    </Button>
                </Badge>
            </span>
        </Show>
    }
}
