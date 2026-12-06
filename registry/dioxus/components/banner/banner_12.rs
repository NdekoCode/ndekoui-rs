use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{DownloadIcon, LoaderCircleIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const UPDATE_DURATION_MS: u64 = 2000;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHIFT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn update_label_of(is_updating: bool) -> &'static str {
    if is_updating {
        return "Updating…";
    }
    "Update now"
}

fn glyph_of(is_updating: bool) -> Element {
    if is_updating {
        return rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        };
    }
    rsx! {
        DownloadIcon {}
    }
}

/// A release notice whose update button turns into a spinner while the
/// update runs. The icon slides to its new place as the label changes
/// width; it slides its position only, where motion's `layout` also eases
/// its width.
#[component]
pub fn Banner12() -> Element {
    let mut is_updating = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let swap_motion = swap_variants_of(reduce);
    let label_motion = label_variants_of(reduce);
    let current = is_updating();
    let slide = use_layout_slide();
    // Measures the icon before the swaps below change the page.
    slide.follow(update_label_of(current), &SHIFT_TRANSITION, reduce);
    use_cleanup_effect(move || {
        if !is_updating() {
            return;
        }
        let timeout = start_timeout(move || is_updating.set(false), UPDATE_DURATION_MS);
        on_cleanup(move || timeout.clear());
    });
    let icons = use_swap(&current, |is_updating: &bool| *is_updating);
    let icon_rows = icons.rows();
    let labels = use_swap(&current, |is_updating: &bool| *is_updating);
    let label_rows = labels.rows();
    let start_update = move |_| is_updating.set(true);
    rsx! {
        div { class: "bg-info/10 text-info-foreground hairline-ring ring-info/20 w-full rounded-xl px-4 py-3",
            div { class: "flex flex-wrap items-center justify-center gap-x-4 gap-y-2",
                p { class: "text-[13px]",
                    span { class: "font-medium", "v2.1.0" }
                    span { class: "mx-2 opacity-60", aria_hidden: "true", "•" }
                    "New features and improvements available"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: start_update,
                    disabled: current,
                    focusable_when_disabled: true,
                    class: "min-w-28",
                    span {
                        class: "relative -ms-0.5 flex",
                        "data-ndekoui-slide-item": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        for row in icon_rows {
                            IconRow {
                                key: "{row.key}",
                                is_updating: row.item,
                                presence: row.presence,
                                motion: swap_motion,
                            }
                        }
                    }
                    span { class: "relative flex",
                        for row in label_rows {
                            LabelRow {
                                key: "{row.key}",
                                is_updating: row.item,
                                presence: row.presence,
                                motion: label_motion,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The icon of one state, entering and leaving its place.
#[component]
fn IconRow(is_updating: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {glyph_of(is_updating)}
        }
    }
}

/// The label of one state, entering and leaving its place.
#[component]
fn LabelRow(is_updating: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = update_label_of(is_updating);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}
