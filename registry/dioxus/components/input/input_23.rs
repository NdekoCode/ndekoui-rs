use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EyeIcon, EyeOffIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_id;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn input_type_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "text";
    }
    "password"
}

fn visibility_glyph_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "hide";
    }
    "show"
}

fn visibility_glyph_icon(key: &str) -> Element {
    match key {
        "hide" => rsx! {
            EyeOffIcon { class: "size-4" }
        },
        _ => rsx! {
            EyeIcon { class: "size-4" }
        },
    }
}

/// An eye button reveals or hides the password and swaps its icon.
#[component]
pub fn Input23() -> Element {
    let mut is_visible = use_signal(|| false);
    let input_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = swap_variants_of(should_reduce_motion());
    let glyph = visibility_glyph_of(is_visible());
    let swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_rows = swap.rows();
    let type_value = input_type_of(is_visible());
    let toggle_visibility = move |_| is_visible.toggle();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Password" }
            div { class: "relative",
                Input {
                    id: "{input_id}",
                    class: "pe-8",
                    r#type: "{type_value}",
                    placeholder: "At least 8 characters",
                }
                button {
                    r#type: "button",
                    class: FIELD_BUTTON,
                    onclick: toggle_visibility,
                    aria_label: "Show password",
                    aria_pressed: "{is_visible()}",
                    aria_controls: "{input_id}",
                    for row in swap_rows {
                        SwapRow {
                            key: "{row.key}",
                            glyph: row.item,
                            presence: row.presence,
                            motion: swap_variants,
                        }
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
            {visibility_glyph_icon(glyph)}
        }
    }
}
