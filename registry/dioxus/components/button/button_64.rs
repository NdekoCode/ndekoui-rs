use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, TrashIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};

/// Where the removal stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum RemoveStatus {
    Idle,
    Confirming,
    Removed,
}

const CONFIRM_WINDOW_MS: u64 = 3000;

const REMOVED_RESET_MS: u64 = 2000;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

/// The confirm window in seconds.
const CONFIRM_WINDOW_SECONDS: f64 = 3.0;

/// The confirm window, at a steady pace, as motion's `ease: 'linear'`.
const COUNTDOWN_TRANSITION: Transition =
    Transition::tween(CONFIRM_WINDOW_SECONDS, CubicBezier::new(0.0, 0.0, 1.0, 1.0));

const COUNTDOWN: &str =
    "pointer-events-none absolute inset-x-0 bottom-0 h-0.5 origin-left bg-white/45";

const IDLE_TRASH: &str = "opacity-60 transition-opacity duration-150";

const CONFIRM_TRASH: &str = "transition-opacity duration-150";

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

/// The bar shrinks from full width to nothing, and goes at once when the
/// window ends, as it has no exit.
const COUNTDOWN_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        css: &[("transform", "scaleX(1)")],
        ..Target::NONE
    },
    animate: Target {
        css: &[("transform", "scaleX(0)")],
        ..Target::NONE
    },
    exit: Target::NONE,
    transition: COUNTDOWN_TRANSITION,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn label_of(status: RemoveStatus) -> &'static str {
    match status {
        RemoveStatus::Idle => "Remove member",
        RemoveStatus::Confirming => "Press again to remove",
        RemoveStatus::Removed => "Removed",
    }
}

fn variant_of(status: RemoveStatus) -> ButtonVariant {
    match status {
        RemoveStatus::Confirming => ButtonVariant::Destructive,
        _ => ButtonVariant::Outline,
    }
}

fn announcement_of(status: RemoveStatus) -> &'static str {
    match status {
        RemoveStatus::Idle => "",
        RemoveStatus::Confirming => "Press again within 3 seconds to remove Tomas Varga",
        RemoveStatus::Removed => "Tomas Varga was removed",
    }
}

/// The trash is dimmed until a first press asks for confirmation. A trash
/// that leaves as the member is removed keeps its confirming look.
fn trash_class_of(status: RemoveStatus) -> &'static str {
    if status == RemoveStatus::Idle {
        return IDLE_TRASH;
    }
    CONFIRM_TRASH
}

fn next_status_of(status: RemoveStatus) -> RemoveStatus {
    if status == RemoveStatus::Confirming {
        return RemoveStatus::Removed;
    }
    RemoveStatus::Confirming
}

fn cancel_confirmation(mut status: Signal<RemoveStatus>) {
    let current = *status.peek();
    if current != RemoveStatus::Confirming {
        return;
    }
    status.set(RemoveStatus::Idle);
}

/// A remove button that asks for a second press within three seconds,
/// with a bar that counts the window down.
#[component]
pub fn Button64() -> Element {
    let mut status = use_signal(|| RemoveStatus::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let label_variants = label_variants_of(should_reduce_motion());
    let current_status = status();
    let is_confirming = current_status == RemoveStatus::Confirming;
    let is_removed = current_status == RemoveStatus::Removed;
    let shows_countdown = is_confirming && !should_reduce_motion();
    let icon_swap = use_swap(&is_removed, |is_removed: &bool| *is_removed);
    let icon_rows = icon_swap.rows();
    let label_swap = use_swap(&current_status, |status: &RemoveStatus| *status);
    let label_rows = label_swap.rows();
    let countdown = use_presence(shows_countdown, COUNTDOWN_VARIANTS);
    use_cleanup_effect(move || {
        let is_confirming = status() == RemoveStatus::Confirming;
        if !is_confirming {
            return;
        }
        let timeout = start_timeout(move || status.set(RemoveStatus::Idle), CONFIRM_WINDOW_MS);
        on_cleanup(move || timeout.clear());
    });
    use_cleanup_effect(move || {
        let is_removed = status() == RemoveStatus::Removed;
        if !is_removed {
            return;
        }
        let timeout = start_timeout(move || status.set(RemoveStatus::Idle), REMOVED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    let advance = move |_| {
        let next = next_status_of(*status.peek());
        status.set(next);
    };
    let cancel_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        cancel_confirmation(status);
    };
    let variant = variant_of(current_status);
    let announcement = announcement_of(current_status);
    rsx! {
        Button {
            variant,
            onclick: advance,
            onkeydown: cancel_on_escape,
            onblur: move |_| cancel_confirmation(status),
            disabled: is_removed,
            focusable_when_disabled: true,
            class: "overflow-hidden data-disabled:opacity-100",
            span { class: "relative flex",
                for row in icon_rows {
                    SwapIcon {
                        key: "{row.key}",
                        is_removed: row.item,
                        status: current_status,
                        presence: row.presence,
                        motion: icon_variants,
                    }
                }
            }
            AnimatedSize {
                axis: SizeAxis::Width,
                r#as: AnimatedSizeAs::Span,
                content_class: "relative flex",
                for row in label_rows {
                    SwapLabel {
                        key: "{row.key:?}",
                        status: row.item,
                        presence: row.presence,
                        motion: label_variants,
                    }
                }
            }
            if countdown.is_mounted() {
                span {
                    "aria-hidden": "true",
                    class: COUNTDOWN,
                    style: countdown.style(),
                    "data-ndekoui-presence": countdown.mark(),
                    onmounted: move |event| countdown.on_mounted(event),
                }
            }
        }
        span { class: "sr-only", role: "status", "{announcement}" }
    }
}

/// The icon of the swap: a check once removed, else the trash.
#[component]
fn SwapIcon(
    is_removed: bool,
    status: RemoveStatus,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let trash_class = trash_class_of(status);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_removed {
                CheckIcon {}
            } else {
                TrashIcon { class: trash_class }
            }
        }
    }
}

/// One label of the swap, entering and leaving its place.
#[component]
fn SwapLabel(status: RemoveStatus, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = label_of(status);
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
