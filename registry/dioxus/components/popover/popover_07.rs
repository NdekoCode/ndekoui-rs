use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{
    CheckIcon, CodeIcon, CopyIcon, FacebookBrandIcon, MailIcon, TwitterXIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const SHARE_LINK: &str = "https://example.com/s/Avx8HD";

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

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy link"
}

/// Share buttons and a link to copy in one click.
#[component]
pub fn Popover07() -> Element {
    let mut is_copied = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let glyph = copy_glyph_of(is_copied());
    let swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_rows = swap.rows();
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let number_value = 0u32;
    let class_2 = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "absolute end-0.5 top-0.5 data-disabled:opacity-100",
    ]);
    let button_disabled = is_copied();
    let aria_label = copy_label_of(is_copied());
    let copy_link = move |_| {
        spawn(async move {
            let has_written = write_text(SHARE_LINK.to_string()).await;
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
        Popover {
            PopoverTrigger { class, "Share" }
            PopoverContent { class: "flex flex-col gap-3 text-center",
                PopoverTitle { "Share code" }
                div { class: "flex flex-wrap justify-center gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        aria_label: "Copy embed code",
                        CodeIcon {
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        aria_label: "Share on X",
                        TwitterXIcon {
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        aria_label: "Share on Facebook",
                        FacebookBrandIcon {
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        aria_label: "Share by email",
                        MailIcon {
                        }
                    }
                }
                div { class: "relative",
                    Input {
                        readonly: true,
                        default_value: SHARE_LINK,
                        aria_label: "Share link",
                        class: "pe-9",
                    }
                    Tooltip {
                        TooltipTrigger {
                            delay: number_value,
                            class: class_2,
                            onclick: copy_link,
                            button_disabled,
                            focusable_when_disabled: true,
                            aria_label: "{aria_label}",
                            for row in swap_rows {
                                SwapRow {
                                    key: "{row.key}",
                                    glyph: row.item,
                                    presence: row.presence,
                                    motion: icon_variants,
                                }
                            }
                        }
                        TooltipContent { "Copy link" }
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
            {copy_glyph_icon(glyph)}
        }
    }
}
