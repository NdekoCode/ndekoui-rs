use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, TrashIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn announcement_of(status: RemoveStatus) -> Option<&'static str> {
    match status {
        RemoveStatus::Idle => None,
        RemoveStatus::Confirming => Some("Press again within 3 seconds to remove Tomas Varga"),
        RemoveStatus::Removed => Some("Tomas Varga was removed"),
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

fn cancel_confirmation(status: RwSignal<RemoveStatus>) {
    let current = status.get_untracked();
    if current != RemoveStatus::Confirming {
        return;
    }
    status.set(RemoveStatus::Idle);
}

/// A remove button that asks for a second press within three seconds,
/// with a bar that counts the window down.
#[component]
pub fn Button64() -> impl IntoView {
    let status = RwSignal::new(RemoveStatus::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = Signal::derive(move || icon_variants_of(should_reduce_motion.get()));
    let label_variants = Signal::derive(move || label_variants_of(should_reduce_motion.get()));
    let confirming = Memo::new(move |_| status.get() == RemoveStatus::Confirming);
    let removed = Memo::new(move |_| status.get() == RemoveStatus::Removed);
    let is_removed = Signal::from(removed);
    let shows_countdown = Signal::derive(move || {
        let is_confirming = confirming.get();
        is_confirming && !should_reduce_motion.get()
    });
    let current_status = Signal::from(status);
    let icon_swap = use_swap(is_removed, |is_removed: &bool| *is_removed);
    let label_swap = use_swap(current_status, |status: &RemoveStatus| *status);
    let countdown = use_presence(shows_countdown, COUNTDOWN_VARIANTS);
    Effect::new(move |_| {
        if !confirming.get() {
            return;
        }
        let timeout = start_timeout(move || status.set(RemoveStatus::Idle), CONFIRM_WINDOW_MS);
        on_cleanup(move || timeout.clear());
    });
    Effect::new(move |_| {
        if !removed.get() {
            return;
        }
        let timeout = start_timeout(move || status.set(RemoveStatus::Idle), REMOVED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    let advance = move |_event: ev::MouseEvent| {
        let next = next_status_of(status.get_untracked());
        status.set(next);
    };
    let cancel_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        cancel_confirmation(status);
    };
    let variant = Signal::derive(move || variant_of(status.get()));
    let announcement = move || announcement_of(status.get());
    view! {
        <Button
            variant=variant
            on_click=advance
            on_key_down=cancel_on_escape
            on:blur=move |_| cancel_confirmation(status)
            disabled=is_removed
            focusable_when_disabled=true
            class="overflow-hidden data-disabled:opacity-100"
        >
            <span class="relative flex">
                <For each=move || icon_swap.rows() key=|row| row.key let:row>
                    <SwapIcon
                        is_removed=row.item
                        status=current_status
                        presence=row.presence
                        motion=icon_variants
                    />
                </For>
            </span>
            <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span content_class="relative flex">
                <For each=move || label_swap.rows() key=|row| row.key let:row>
                    <SwapLabel status=row.item presence=row.presence motion=label_variants />
                </For>
            </AnimatedSize>
            <Show when=move || countdown.is_mounted()>
                <span
                    aria-hidden="true"
                    class=COUNTDOWN
                    style=move || countdown.style()
                    node_ref=countdown.node()
                ></span>
            </Show>
        </Button>
        <span class="sr-only" role="status">
            {announcement}
        </span>
    }
}

/// The icon of the swap: a check once removed, else the trash.
#[component]
fn SwapIcon(
    is_removed: bool,
    status: Signal<RemoveStatus>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let trash_class = Signal::derive(move || {
        let class = trash_class_of(status.get());
        class.to_string()
    });
    let icon = move || {
        if is_removed {
            return view! { <CheckIcon /> }.into_any();
        }
        view! { <TrashIcon class=trash_class /> }.into_any()
    };
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {icon}
        </span>
    }
}

/// One label of the swap, entering and leaving its place.
#[component]
fn SwapLabel(
    status: RemoveStatus,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = label_of(status);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>{label}</span>
    }
}
