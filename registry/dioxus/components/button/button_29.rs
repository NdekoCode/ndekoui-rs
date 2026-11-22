use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    MinusIcon, PlusIcon, Volume1Icon, Volume2Icon, VolumeIcon, VolumeXIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_id;
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn volume_glyph_icon(key: &str) -> Element {
    match key {
        "muted" => rsx! {
            VolumeXIcon { class: "opacity-60" }
        },
        "low" => rsx! {
            VolumeIcon { class: "opacity-60" }
        },
        "medium" => rsx! {
            Volume1Icon { class: "opacity-60" }
        },
        _ => rsx! {
            Volume2Icon { class: "opacity-60" }
        },
    }
}

/// Minus and plus buttons around a level whose digit and speaker icon follow
/// each step.
#[component]
pub fn Button29() -> Element {
    let mut volume = use_signal(|| INITIAL_VOLUME);
    let label_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let glyph = volume_glyph_of(volume());
    let is_muted = volume() == MIN_VOLUME;
    let is_at_max = volume() == MAX_VOLUME;
    let swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_rows = swap.rows();
    let volume_value = f64::from(volume());
    let decrease_volume = move |_| {
        volume.with_mut(|current| {
            let lower = *current - 1;
            *current = MIN_VOLUME.max(lower);
        });
    };
    let increase_volume = move |_| {
        volume.with_mut(|current| {
            let higher = *current + 1;
            *current = MAX_VOLUME.min(higher);
        });
    };
    rsx! {
        div {
            class: "inline-flex items-center",
            role: "group",
            aria_labelledby: "{label_id}",
            span { id: "{label_id}", class: "sr-only", "Volume control" }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Decrease volume",
                onclick: decrease_volume,
                disabled: is_muted,
                focusable_when_disabled: true,
                MinusIcon {
                }
            }
            div {
                class: "flex items-center gap-2 px-3 text-[13px] font-medium tabular-nums",
                aria_live: "polite",
                span { class: "relative flex",
                    for row in swap_rows {
                        SwapRow {
                            key: "{row.key}",
                            glyph: row.item,
                            presence: row.presence,
                            motion: icon_variants,
                        }
                    }
                }
                span { class: "flex", aria_hidden: "true",
                    MotionNumber { value: volume_value }
                }
                span { class: "sr-only",
                    "Current volume is "
                    "{volume()}"
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                aria_label: "Increase volume",
                onclick: increase_volume,
                disabled: is_at_max,
                focusable_when_disabled: true,
                PlusIcon {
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
            {volume_glyph_icon(glyph)}
        }
    }
}
