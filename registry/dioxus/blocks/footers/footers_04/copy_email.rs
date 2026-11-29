use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const COPIED_RESET_MS: u64 = 1600;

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

fn copy_glyph_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "copied";
    }
    "copy"
}

fn copy_glyph_icon(key: &str) -> Element {
    match key {
        "copied" => rsx! {
            CheckIcon { class: "text-success-foreground" }
        },
        _ => rsx! {
            CopyIcon {
            }
        },
    }
}

fn tooltip_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy address"
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

#[component]
pub fn CopyEmail(email: &'static str) -> Element {
    let mut is_copied = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let glyph = copy_glyph_of(is_copied());
    let swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_rows = swap.rows();
    let number_value = 0u32;
    let class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "text-muted-foreground",
    ]);
    let text = tooltip_label_of(is_copied());
    let text_2 = text_when(is_copied(), "Email address copied");
    let copy_email = move |_| {
        spawn(async move {
            let has_written = write_text(email.to_string()).await;
            if !has_written {
                is_copied.set(false);
                return;
            }
            is_copied.set(true);
        });
    };
    use_cleanup_effect(move || {
        if !is_copied() {
            return;
        }
        let timeout = start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    rsx! {
        div { class: "flex items-center gap-1",
            a {
                href: "mailto:{email}",
                class: "text-primary-ink focus-visible:ring-ring/25 rounded-sm text-[13px] font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                "{email}"
            }
            Tooltip {
                TooltipTrigger {
                    delay: number_value,
                    class,
                    aria_label: "Copy {email}",
                    onclick: copy_email,
                    for row in swap_rows {
                        SwapRow {
                            key: "{row.key}",
                            glyph: row.item,
                            presence: row.presence,
                            motion: icon_variants,
                        }
                    }
                }
                TooltipContent { {text} }
            }
            span { class: "sr-only", role: "status", {text_2} }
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
            {copy_glyph_icon(glyph)}
        }
    }
}
