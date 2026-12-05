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

#[derive(Clone, Copy, PartialEq, Eq)]
enum CopyState {
    Idle,
    Copied,
    Failed,
}

const COPIED_RESET_MS: u64 = 1500;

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

const TEXT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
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

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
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

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy the command"
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

#[component]
pub fn CommandRow(command: &'static str) -> Element {
    let mut copy_state: Signal<CopyState> = use_signal(|| CopyState::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let text_variants = text_variants_of(should_reduce_motion());
    let is_copied = copy_state() == CopyState::Copied;
    let has_failed = copy_state() == CopyState::Failed;
    let glyph = copy_glyph_of(is_copied);
    let copy_label = copy_label_of(is_copied);
    let swap = use_swap(&command, |command: &&'static str| *command);
    let swap_rows = swap.rows();
    let swap_2 = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_2_rows = swap_2.rows();
    let number_value = 0u32;
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    let text = text_when(
        has_failed,
        "Copying is blocked in this window, select the command and copy it by hand",
    );
    let copy_command = move |_| {
        spawn(async move {
            let has_written = write_text(command.to_string()).await;
            if !has_written {
                copy_state.set(CopyState::Failed);
                return;
            }
            copy_state.set(CopyState::Copied);
        });
    };
    use_cleanup_effect(move || {
        let is_copied = copy_state() == CopyState::Copied;
        if !is_copied {
            return;
        }
        let timeout = start_timeout(move || copy_state.set(CopyState::Idle), COPIED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "bg-foreground/[0.04] hairline-ring ring-border flex h-11 items-center gap-2 rounded-lg ps-3.5 pe-1.5",
                code { class: "relative flex min-w-0 flex-1 overflow-hidden font-mono text-[13px]",
                    for row in swap_rows {
                        SwapRow {
                            key: "{row.key}",
                            command: row.item,
                            presence: row.presence,
                            motion: text_variants,
                        }
                    }
                }
                Tooltip {
                    TooltipTrigger {
                        delay: number_value,
                        class,
                        onclick: copy_command,
                        aria_label: "{copy_label}",
                        for row in swap_2_rows {
                            SwapRow2 {
                                key: "{row.key}",
                                glyph: row.item,
                                presence: row.presence,
                                motion: icon_variants,
                            }
                        }
                    }
                    TooltipContent { "{copy_label}" }
                }
            }
            p {
                aria_live: "polite",
                class: "text-destructive-ink min-h-4 text-xs",
                {text}
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(command: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "truncate",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{command}"
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow2(glyph: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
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
