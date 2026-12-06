use leptos::prelude::*;
use ndekoui_leptos::checkbox::Checkbox as CheckboxPrimitive;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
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

fn theme_glyph_of(is_dark: bool) -> AnyView {
    if is_dark {
        return view! { <MoonIcon /> }.into_any();
    }
    view! { <SunIcon /> }.into_any()
}

/// A dark mode checkbox drawn as an icon button: the sun and the moon swap
/// in place.
#[component]
pub fn Checkbox20() -> impl IntoView {
    let caption_id = use_id();
    let is_dark = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_motion = Signal::derive(move || icon_variants_of(should_reduce_motion.get()));
    let swap = use_swap(Signal::derive(move || is_dark.get()), |is_dark: &bool| {
        *is_dark
    });
    let theme_checkbox = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let checked = Signal::derive(move || is_dark.get());
    let change_theme = move |next: bool| is_dark.set(next);
    view! {
        <div class="flex flex-col gap-3">
            <span id=caption_id.clone() class="text-foreground text-[13px] leading-none font-medium">
                "Dark mode"
            </span>
            <CheckboxPrimitive
                checked=checked
                on_checked_change=change_theme
                attr:aria-labelledby=caption_id
                class=theme_checkbox
            >
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <GlyphRow is_dark=row.item presence=row.presence motion=icon_motion />
                </For>
            </CheckboxPrimitive>
        </div>
    }
}

/// One theme's icon, entering and leaving its place.
#[component]
fn GlyphRow(is_dark: bool, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {theme_glyph_of(is_dark)}
        </span>
    }
}
