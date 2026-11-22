use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MoonIcon, SunIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_id;
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn theme_glyph_icon(key: &str) -> Element {
    match key {
        "dark" => rsx! {
            MoonIcon {
            }
        },
        _ => rsx! {
            SunIcon {
            }
        },
    }
}

/// A dark mode switch whose icon swaps the sun for the moon.
#[component]
pub fn Switch10() -> Element {
    let mut is_dark = use_signal(|| false);
    let id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let glyph = theme_glyph_of(is_dark());
    let swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_rows = swap.rows();
    let checked = is_dark();
    rsx! {
        div { class: "inline-flex items-center gap-2",
            Switch {
                id: "{id}",
                checked,
                on_checked_change: move |value: bool| is_dark.set(value),
            }
            Label { r#for: "{id}", class: "relative",
                span { class: "sr-only", "Dark mode" }
                for row in swap_rows {
                    SwapRow {
                        key: "{row.key}",
                        glyph: row.item,
                        presence: row.presence,
                        motion: icon_variants,
                    }
                }
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(glyph: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {theme_glyph_icon(glyph)}
        }
    }
}
