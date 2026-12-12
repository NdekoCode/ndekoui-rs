use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, Icon, IconProps, TrashIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

fn deleted_note_of(is_deleted: bool) -> Option<&'static str> {
    is_deleted.then_some("Project deleted")
}

fn is_hold_key(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    HOLD_KEYS.contains(&key.as_str())
}

fn start_hold(status: RwSignal<HoldStatus>) {
    let current = status.get_untracked();
    if current != HoldStatus::Idle {
        return;
    }
    status.set(HoldStatus::Holding);
}

fn cancel_hold(status: RwSignal<HoldStatus>) {
    let current = status.get_untracked();
    if current != HoldStatus::Holding {
        return;
    }
    status.set(HoldStatus::Idle);
}

/// The label and its icon, swapped as the state changes, over an
/// invisible copy of the widest label that keeps the width.
#[component]
fn HoldContent(is_deleted: Signal<bool>, variants: Signal<PresenceMotion>) -> impl IntoView {
    let swap = use_swap(is_deleted, |is_deleted: &bool| *is_deleted);
    view! {
        <span class="grid">
            <span aria-hidden="true" class=KEPT_WIDTH>
                <TrashIcon />
                "Hold to delete"
            </span>
            <For each=move || swap.rows() key=|row| row.key let:row>
                <SwapContent is_deleted=row.item presence=row.presence motion=variants />
            </For>
        </span>
    }
}

/// One state's label, entering and leaving its place.
#[component]
fn SwapContent(
    is_deleted: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content = content_of(is_deleted);
    let glyph = (content.icon)(IconProps::builder().build());
    view! {
        <span class=CONTENT style=move || presence.style() node_ref=presence.node()>
            {glyph}
            {content.label}
        </span>
    }
}

/// A delete button that runs only after a two second hold, while a red
/// fill crosses it; letting go early cancels.
#[component]
pub fn Button58() -> impl IntoView {
    let status = RwSignal::new(HoldStatus::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let is_holding = Memo::new(move |_| status.get() == HoldStatus::Holding);
    let deleted = Memo::new(move |_| status.get() == HoldStatus::Deleted);
    let is_deleted: Signal<bool> = Signal::from(deleted);
    Effect::new(move |_| {
        if !is_holding.get() {
            return;
        }
        let timeout = start_timeout(move || status.set(HoldStatus::Deleted), HOLD_DURATION_MS);
        on_cleanup(move || timeout.clear());
    });
    Effect::new(move |_| {
        if !is_deleted.get() {
            return;
        }
        let timeout = start_timeout(move || status.set(HoldStatus::Idle), DELETED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    let press_pointer = move |event: ev::PointerEvent| {
        let is_primary_button = event.button() == 0;
        if !is_primary_button {
            return;
        }
        start_hold(status);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if event.repeat() {
            return;
        }
        start_hold(status);
    };
    let release_key = move |event: ev::KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        cancel_hold(status);
    };
    let prevent_context_menu = move |event: ev::MouseEvent| event.prevent_default();
    let filled = move || {
        let is_filled = status.get() != HoldStatus::Idle;
        filled_mark_of(is_filled)
    };
    let fill_class = move || {
        let fill_motion = fill_motion_of(should_reduce_motion.get());
        cn(&[FILL_LAYER, fill_motion])
    };
    let deleted_note = move || deleted_note_of(is_deleted.get());
    view! {
        <Button
            variant=ButtonVariant::Outline
            class="touch-manipulation [-webkit-touch-callout:none]"
            attr:data-filled=filled
            on_pointer_down=press_pointer
            on_key_down=press_key
            on_key_up=release_key
            on:pointerup=move |_| cancel_hold(status)
            on:pointerleave=move |_| cancel_hold(status)
            on:pointercancel=move |_| cancel_hold(status)
            on:blur=move |_| cancel_hold(status)
            on:contextmenu=prevent_context_menu
        >
            <HoldContent is_deleted=is_deleted variants=swap_variants />
            <span aria-hidden="true" class=fill_class>
                <HoldContent is_deleted=is_deleted variants=swap_variants />
            </span>
        </Button>
        <span class="sr-only" role="status">
            {deleted_note}
        </span>
    }
}
