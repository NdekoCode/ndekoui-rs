//! The pause control of ndekoui's Word rotate page, as
//! `app/docs/word-rotate/word-rotate-pause.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn ControlIcon(
    presence: PresenceRow,
    is_paused: bool,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);

    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {is_paused.then(|| view! { <PlayIcon /> })}
            {(!is_paused).then(|| view! { <PauseIcon /> })}
        </span>
    }
}

#[component]
pub fn WordRotatePause() -> impl IntoView {
    let is_paused = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || icon_motion_of(should_reduce_motion.get()));
    let icons = use_swap(is_paused, key_of_paused);
    let cities = CITIES.map(str::to_string);
    let toggle = move |_| is_paused.update(|current| *current = !*current);

    view! {
        <div class="flex items-center gap-3">
            <p class="text-foreground text-lg font-medium">
                "Shipping from " <WordRotate words=cities.to_vec() paused=is_paused />
            </p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::IconSm
                attr:aria-label="Pause the city names"
                attr:aria-pressed=move || is_paused.get().to_string()
                on_click=toggle
            >
                <For each=move || icons.rows() key=|row| row.key let:row>
                    <ControlIcon presence=row.presence is_paused=row.item motion=motion />
                </For>
            </Button>
        </div>
    }
}
