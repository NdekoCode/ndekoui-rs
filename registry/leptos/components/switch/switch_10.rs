use leptos::prelude::*;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_id;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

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

fn theme_glyph_of(is_dark: bool) -> &'static str {
    if is_dark {
        return "dark";
    }
    "light"
}

fn theme_glyph_icon(key: &str) -> AnyView {
    match key {
        "dark" => view! { <MoonIcon /> }.into_any(),
        _ => view! { <SunIcon /> }.into_any(),
    }
}

/// A dark mode switch whose icon swaps the sun for the moon.
#[component]
pub fn Switch10() -> impl IntoView {
    let is_dark = RwSignal::new(false);
    let id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let glyph = move || theme_glyph_of(is_dark.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(icon_variants);
    let checked = Signal::derive(move || is_dark.get());
    view! {
        <div class="inline-flex items-center gap-2">
            <Switch
                id=id.clone()
                checked=checked
                on_checked_change=move |value: bool| is_dark.set(value)
            />
            <Label attr:r#for=id.clone() class="relative">
                <span class="sr-only">"Dark mode"</span>
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                </For>
            </Label>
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
            {theme_glyph_icon(glyph)}
        </span>
    }
}
