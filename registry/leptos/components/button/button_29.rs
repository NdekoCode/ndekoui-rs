use leptos::prelude::*;
use ndekoui_leptos::icons::{
    MinusIcon, PlusIcon, Volume1Icon, Volume2Icon, VolumeIcon, VolumeXIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_id;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MIN_VOLUME: i32 = 0;

const MAX_VOLUME: i32 = 6;

const INITIAL_VOLUME: i32 = 3;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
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

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn volume_glyph_of(volume: i32) -> &'static str {
    if volume == MIN_VOLUME {
        return "muted";
    }
    if volume < 3 {
        return "low";
    }
    if volume < 5 {
        return "medium";
    }
    "high"
}

fn volume_glyph_icon(key: &str) -> AnyView {
    match key {
        "muted" => view! { <VolumeXIcon class="opacity-60" /> }.into_any(),
        "low" => view! { <VolumeIcon class="opacity-60" /> }.into_any(),
        "medium" => view! { <Volume1Icon class="opacity-60" /> }.into_any(),
        _ => view! { <Volume2Icon class="opacity-60" /> }.into_any(),
    }
}

/// Minus and plus buttons around a level whose digit and speaker icon follow
/// each step.
#[component]
pub fn Button29() -> impl IntoView {
    let volume = RwSignal::new(INITIAL_VOLUME);
    let label_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let glyph = move || volume_glyph_of(volume.get());
    let is_muted = move || volume.get() == MIN_VOLUME;
    let is_at_max = move || volume.get() == MAX_VOLUME;
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(icon_variants);
    let disabled = Signal::derive(is_muted);
    let volume_value = Signal::derive(move || f64::from(volume.get()));
    let disabled_2 = Signal::derive(is_at_max);
    let decrease_volume = move |_| {
        volume.update(|current| {
            let lower = *current - 1;
            *current = MIN_VOLUME.max(lower);
        });
    };
    let increase_volume = move |_| {
        volume.update(|current| {
            let higher = *current + 1;
            *current = MAX_VOLUME.min(higher);
        });
    };
    view! {
        <div class="inline-flex items-center" role="group" aria-labelledby=label_id.clone()>
            <span id=label_id.clone() class="sr-only">"Volume control"</span>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Decrease volume"
                on_click=decrease_volume
                disabled=disabled
                focusable_when_disabled=true
            >
                <MinusIcon />
            </Button>
            <div
                class="flex items-center gap-2 px-3 text-[13px] font-medium tabular-nums"
                aria-live="polite"
            >
                <span class="relative flex">
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                    </For>
                </span>
                <span class="flex" aria-hidden="true">
                    <MotionNumber value=volume_value />
                </span>
                <span class="sr-only">"Current volume is " {move || volume.get()}</span>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="Increase volume"
                on_click=increase_volume
                disabled=disabled_2
                focusable_when_disabled=true
            >
                <PlusIcon />
            </Button>
        </div>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    glyph: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {volume_glyph_icon(glyph)}
        </span>
    }
}
