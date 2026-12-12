use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, Icon, IconProps, TrashIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonVariant};

/// Where the hold stands.
#[derive(Clone, Copy, PartialEq)]
enum HoldStatus {
    Idle,
    Holding,
    Deleted,
}

/// What the button shows for one state.
struct HoldLabel {
    icon: Icon,
    label: &'static str,
}

const HOLD_DURATION_MS: u64 = 2000;

const DELETED_RESET_MS: u64 = 1800;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const FILL_LAYER: &str = "bg-destructive pointer-events-none absolute inset-0 flex items-center justify-center rounded-[inherit] px-3.5 text-white";

const FILL_BY_CLIP: &str = "[clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong) group-data-filled/button:[clip-path:inset(0)] group-data-filled/button:duration-2000 group-data-filled/button:ease-linear";

const FILL_BY_FADE: &str = "opacity-0 transition-opacity duration-200 ease-(--ease-out-strong) group-data-filled/button:opacity-100 group-data-filled/button:duration-2000 group-data-filled/button:ease-linear";

const CONTENT: &str = "col-start-1 row-start-1 flex items-center justify-center gap-2";

const KEPT_WIDTH: &str = "col-start-1 row-start-1 flex items-center justify-center gap-2 invisible";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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

const DELETED: HoldLabel = HoldLabel {
    icon: CheckIcon,
    label: "Deleted",
};

const HOLD: HoldLabel = HoldLabel {
    icon: TrashIcon,
    label: "Hold to delete",
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn fill_motion_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return FILL_BY_FADE;
    }
    FILL_BY_CLIP
}

fn content_of(is_deleted: bool) -> &'static HoldLabel {
    if is_deleted {
        return &DELETED;
    }
    &HOLD
}

/// `"true"` while the fill grows or shows, else no attribute.
fn filled_mark_of(is_filled: bool) -> Option<&'static str> {
    is_filled.then_some("true")
}

fn is_hold_key(event: &KeyboardEvent) -> bool {
    let key = event.key().to_string();
    HOLD_KEYS.contains(&key.as_str())
}

fn start_hold(mut status: Signal<HoldStatus>) {
    let current = *status.peek();
    if current != HoldStatus::Idle {
        return;
    }
    status.set(HoldStatus::Holding);
}

fn cancel_hold(mut status: Signal<HoldStatus>) {
    let current = *status.peek();
    if current != HoldStatus::Holding {
        return;
    }
    status.set(HoldStatus::Idle);
}

/// The label and its icon, swapped as the state changes, over an
/// invisible copy of the widest label that keeps the width.
#[component]
fn HoldContent(is_deleted: bool, variants: PresenceMotion) -> Element {
    let swap = use_swap(&is_deleted, |is_deleted: &bool| *is_deleted);
    let swap_rows = swap.rows();
    rsx! {
        span { class: "grid",
            span { "aria-hidden": "true", class: KEPT_WIDTH,
                TrashIcon {}
                "Hold to delete"
            }
            for row in swap_rows {
                SwapContent {
                    key: "{row.key}",
                    is_deleted: row.item,
                    presence: row.presence,
                    motion: variants,
                }
            }
        }
    }
}

/// One state's label, entering and leaving its place.
#[component]
fn SwapContent(is_deleted: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let content = content_of(is_deleted);
    let glyph = (content.icon)(IconProps::default());
    rsx! {
        span {
            class: CONTENT,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {glyph}
            "{content.label}"
        }
    }
}

/// A delete button that runs only after a two second hold, while a red
/// fill crosses it; letting go early cancels.
#[component]
pub fn Button58() -> Element {
    let mut status = use_signal(|| HoldStatus::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = swap_variants_of(should_reduce_motion());
    let is_deleted = status() == HoldStatus::Deleted;
    let is_filled = status() != HoldStatus::Idle;
    use_cleanup_effect(move || {
        let is_holding = status() == HoldStatus::Holding;
        if !is_holding {
            return;
        }
        let timeout = start_timeout(move || status.set(HoldStatus::Deleted), HOLD_DURATION_MS);
        on_cleanup(move || timeout.clear());
    });
    use_cleanup_effect(move || {
        let is_deleted = status() == HoldStatus::Deleted;
        if !is_deleted {
            return;
        }
        let timeout = start_timeout(move || status.set(HoldStatus::Idle), DELETED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    let press_pointer = move |event: PointerEvent| {
        let is_primary_button = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary_button {
            return;
        }
        start_hold(status);
    };
    let press_key = move |event: KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if event.is_auto_repeating() {
            return;
        }
        start_hold(status);
    };
    let release_key = move |event: KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        cancel_hold(status);
    };
    let fill_motion = fill_motion_of(should_reduce_motion());
    let fill_class = cn(&[FILL_LAYER, fill_motion]);
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            class: "touch-manipulation [-webkit-touch-callout:none]",
            "data-filled": filled_mark_of(is_filled),
            onpointerdown: press_pointer,
            onpointerup: move |_| cancel_hold(status),
            onpointerleave: move |_| cancel_hold(status),
            onpointercancel: move |_| cancel_hold(status),
            onkeydown: press_key,
            onkeyup: release_key,
            onblur: move |_| cancel_hold(status),
            oncontextmenu: move |event: MouseEvent| event.prevent_default(),
            HoldContent { is_deleted, variants: swap_variants }
            span { "aria-hidden": "true", class: fill_class,
                HoldContent { is_deleted, variants: swap_variants }
            }
        }
        span { class: "sr-only", role: "status",
            if is_deleted {
                "Project deleted"
            }
        }
    }
}
