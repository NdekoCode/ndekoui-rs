use dioxus::prelude::*;
use ndekoui_dioxus::checkbox::Checkbox as CheckboxPrimitive;
use ndekoui_dioxus::icons::{MoonIcon, SunIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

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

fn theme_glyph_of(is_dark: bool) -> Element {
    if is_dark {
        return rsx! {
            MoonIcon {}
        };
    }
    rsx! {
        SunIcon {}
    }
}

/// A dark mode checkbox drawn as an icon button: the sun and the moon swap
/// in place.
#[component]
pub fn Checkbox20() -> Element {
    let caption_id = use_id();
    let mut is_dark = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_motion = icon_variants_of(should_reduce_motion());
    let swap = use_swap(&is_dark(), |is_dark: &bool| *is_dark);
    let swap_rows = swap.rows();
    let theme_checkbox = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let change_theme = move |next: bool| is_dark.set(next);
    rsx! {
        div { class: "flex flex-col gap-3",
            span {
                id: "{caption_id}",
                class: "text-foreground text-[13px] leading-none font-medium",
                "Dark mode"
            }
            CheckboxPrimitive {
                checked: is_dark(),
                on_checked_change: change_theme,
                aria_labelledby: "{caption_id}",
                class: theme_checkbox,
                for row in swap_rows {
                    GlyphRow {
                        key: "{row.key}",
                        is_dark: row.item,
                        presence: row.presence,
                        motion: icon_motion,
                    }
                }
            }
        }
    }
}

/// One theme's icon, entering and leaving its place.
#[component]
fn GlyphRow(is_dark: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {theme_glyph_of(is_dark)}
        }
    }
}
