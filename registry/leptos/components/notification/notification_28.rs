use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, PlusIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

#[derive(Clone, Copy, PartialEq)]
struct ToastMessage {
    tone: StatusOrbTone,
    title: &'static str,
    description: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
struct StackToast {
    id: u32,
    message: ToastMessage,
}

const MESSAGES: [ToastMessage; 4] = [
    ToastMessage {
        tone: StatusOrbTone::Success,
        title: "Invite sent to priya@example.com",
        description: "She joins Atlas Redesign as a member",
    },
    ToastMessage {
        tone: StatusOrbTone::Info,
        title: "Weekly digest is ready",
        description: "12 tasks closed across 3 teams",
    },
    ToastMessage {
        tone: StatusOrbTone::Warning,
        title: "Last week is still open",
        description: "Submit the timesheet before Friday",
    },
    ToastMessage {
        tone: StatusOrbTone::Error,
        title: "The export did not finish",
        description: "The file went past the 50 MB limit",
    },
];

const INITIAL_TOASTS: [StackToast; 3] = [
    StackToast {
        id: 3,
        message: MESSAGES[2],
    },
    StackToast {
        id: 2,
        message: MESSAGES[1],
    },
    StackToast {
        id: 1,
        message: MESSAGES[0],
    },
];

const TOAST_HEIGHT: f64 = 64.0;
const TOAST_GAP: f64 = 8.0;
const PEEK: f64 = 10.0;
const STACKED_LAYERS: usize = 3;
const MAX_TOASTS: usize = 4;
const LAYER_SCALE_STEP: f64 = 0.05;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SPRING: Transition = Transition::spring(0.35, 0.0);
const INSTANT: Transition = Transition::Instant;
const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// motion's own transition for an opacity that names none.
const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const EMPTY_MOTION: PresenceMotion = PresenceMotion {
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
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const TOAST: &str = "surface-raised absolute inset-x-0 top-0 flex h-16 origin-bottom items-center gap-3 rounded-xl ps-3.5 pe-2";

const EMPTY: &str = "hairline-border border-border text-muted-foreground absolute inset-0 flex items-center justify-center rounded-xl border-dashed text-[13px]";

#[derive(Clone, Copy, PartialEq)]
struct Placement {
    y: f64,
    scale: f64,
    opacity: f64,
}

/// Where a toast sits in the stack, and which toasts it covers.
#[derive(Clone, Copy, PartialEq)]
struct Layer {
    placement: Placement,
    z_index: usize,
}

const TOP_LAYER: Layer = Layer {
    placement: Placement {
        y: 0.0,
        scale: 1.0,
        opacity: 1.0,
    },
    z_index: 1,
};

fn placement_of(index: usize, is_expanded: bool) -> Placement {
    if is_expanded {
        let step = TOAST_HEIGHT + TOAST_GAP;
        let position = index as f64;
        let y = position * step;
        return Placement {
            y,
            scale: 1.0,
            opacity: 1.0,
        };
    }
    let deepest_layer = STACKED_LAYERS - 1;
    let deepest = index.min(deepest_layer);
    let layer = deepest as f64;
    let y = layer * PEEK;
    let shrink = layer * LAYER_SCALE_STEP;
    let scale = 1.0 - shrink;
    let is_buried = index >= STACKED_LAYERS;
    if is_buried {
        return Placement {
            y,
            scale,
            opacity: 0.0,
        };
    }
    Placement {
        y,
        scale,
        opacity: 1.0,
    }
}

fn stack_height_of(count: usize, is_expanded: bool) -> f64 {
    if count == 0 {
        return TOAST_HEIGHT;
    }
    if is_expanded {
        let gaps_between = count - 1;
        let gap_count = gaps_between as f64;
        let gaps = gap_count * TOAST_GAP;
        let toast_count = count as f64;
        let toasts_height = toast_count * TOAST_HEIGHT;
        return toasts_height + gaps;
    }
    let layers = count.min(STACKED_LAYERS);
    let peeks_shown = layers - 1;
    let peek_count = peeks_shown as f64;
    let peeks = peek_count * PEEK;
    TOAST_HEIGHT + peeks
}

fn motion_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    SPRING
}

fn arrival_offset_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    -16.0
}

fn with_newest(toasts: &[StackToast], toast: StackToast) -> Vec<StackToast> {
    let mut next = vec![toast];
    next.extend_from_slice(toasts);
    next.truncate(MAX_TOASTS);
    next
}

fn key_of(toast: &StackToast) -> u32 {
    toast.id
}

fn layer_in(toasts: &[StackToast], toast_id: u32, is_expanded: bool) -> Option<Layer> {
    let index = toasts.iter().position(|toast| toast.id == toast_id)?;
    let placement = placement_of(index, is_expanded);
    let z_index = toasts.len() - index;
    Some(Layer { placement, z_index })
}

/// The layer a toast has now, or the last one it had once it has left the
/// list, as a leaving element keeps its last look.
fn kept_layer(current: Option<Layer>, previous: Option<&Layer>) -> Layer {
    if let Some(layer) = current {
        return layer;
    }
    let last = previous.copied();
    last.unwrap_or(TOP_LAYER)
}

fn row_motion_of(
    placement: Placement,
    arrival_offset: f64,
    transition: Transition,
) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            y: Some(arrival_offset),
            scale: Some(1.0),
            opacity: Some(0.0),
            ..Target::NONE
        },
        animate: Target {
            y: Some(placement.y),
            scale: Some(placement.scale),
            opacity: Some(placement.opacity),
            ..Target::NONE
        },
        exit: Target {
            y: Some(placement.y),
            scale: Some(placement.scale),
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

/// A toast that stays moves to its new place with `transition` once the
/// page is live, as motion animates a changed `animate`. The presence's own
/// transition, written after it, wins while the toast enters or leaves.
fn layer_style_of(z_index: usize, is_live: bool, transition: Transition) -> String {
    let layer = format!("z-index:{z_index}");
    if !is_live {
        return layer;
    }
    let timing = transition.css_timing();
    let transform = timing.transition("transform");
    let opacity = timing.transition("opacity");
    format!("{layer};transition:{transform}, {opacity}")
}

fn stack_style_of(height: f64, is_live: bool, transition: Transition) -> String {
    let look = format!("height:{height}px");
    if !is_live {
        return look;
    }
    let timing = transition.css_timing();
    let resize = timing.transition("height");
    format!("{look};transition:{resize}")
}

/// What every toast of the stack reads to find its place.
#[derive(Clone, Copy)]
struct Stack {
    toasts: RwSignal<Vec<StackToast>>,
    is_expanded: Signal<bool>,
    transition: Signal<Transition>,
    arrival_offset: Signal<f64>,
    is_live: RwSignal<bool>,
}

/// One toast of the stack.
#[component]
fn ToastRow(
    toast: StackToast,
    presence: PresenceRow,
    stack: Stack,
    on_dismiss: Callback<u32>,
) -> impl IntoView {
    let Stack {
        toasts,
        is_expanded,
        transition,
        arrival_offset,
        is_live,
    } = stack;
    let toast_id = toast.id;
    let message = toast.message;
    let layer = Memo::new(move |previous: Option<&Layer>| {
        let current = toasts.with(|all| layer_in(all, toast_id, is_expanded.get()));
        kept_layer(current, previous)
    });
    let motion = Signal::derive(move || {
        let placement = layer.get().placement;
        row_motion_of(placement, arrival_offset.get(), transition.get())
    });
    let presence = use_row_presence(presence, motion);
    let style = move || {
        let lead = layer_style_of(layer.get().z_index, is_live.get(), transition.get());
        let look = presence.style();
        format!("{lead};{look}")
    };
    let dismiss_label = format!("Dismiss {}", message.title);
    view! {
        <li class=TOAST style=style node_ref=presence.node()>
            <StatusOrb tone=message.tone size=StatusOrbSize::Sm />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] leading-5 font-medium">{message.title}</p>
                <p class="text-muted-foreground truncate text-xs">{message.description}</p>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=dismiss_label
                on_click=move |_| on_dismiss.run(toast_id)
                class="text-muted-foreground"
            >
                <XIcon />
            </Button>
        </li>
    }
}

/// A stack of notifications that fans out while hovered, focused or kept
/// expanded.
#[component]
pub fn Notification28() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let toasts = RwSignal::new(INITIAL_TOASTS.to_vec());
    let next_id = RwSignal::new(4_u32);
    let is_hovered = RwSignal::new(false);
    let is_focus_within = RwSignal::new(false);
    let is_pinned_open = RwSignal::new(false);
    let is_live = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_live.set(true));
    let is_expanded = Signal::derive(move || {
        let is_held = is_hovered.get() || is_focus_within.get();
        is_held || is_pinned_open.get()
    });
    let has_toasts = Signal::derive(move || toasts.with(|all| !all.is_empty()));
    let has_no_toasts = Signal::derive(move || !has_toasts.get());
    let transition = Signal::derive(move || motion_of(should_reduce_motion.get()));
    let arrival_offset = Signal::derive(move || arrival_offset_of(should_reduce_motion.get()));
    let stack_style = move || {
        let count = toasts.with(Vec::len);
        let height = stack_height_of(count, is_expanded.get());
        stack_style_of(height, is_live.get(), transition.get())
    };
    let stack = Stack {
        toasts,
        is_expanded,
        transition,
        arrival_offset,
        is_live,
    };
    let list = use_presence_list(toasts, key_of, PresenceMode::Sync);
    let empty = use_presence(has_no_toasts, EMPTY_MOTION);
    let send_toast = move |_| {
        let id = next_id.get_untracked();
        let sent_before = id - 1;
        let position = sent_before as usize;
        let message_index = position % MESSAGES.len();
        let message = MESSAGES[message_index];
        let toast = StackToast { id, message };
        toasts.update(|current| *current = with_newest(current, toast));
        next_id.set(id + 1);
    };
    let dismiss = Callback::new(move |toast_id: u32| {
        toasts.update(|current| current.retain(|toast| toast.id != toast_id));
    });
    let toggle_pinned = move |_| is_pinned_open.update(|current| *current = !*current);
    let hover_starts = move |event: leptos::ev::PointerEvent| {
        if event.pointer_type() == "mouse" {
            is_hovered.set(true);
        }
    };
    view! {
        <div class="flex w-full max-w-[22rem] flex-col gap-4">
            // Focus moving between two of its toasts leaves the list and
            // comes back in the same task, so the stack stays open.
            <ol
                aria-label="Notifications"
                aria-live="polite"
                style=stack_style
                on:pointerenter=hover_starts
                on:pointerleave=move |_| is_hovered.set(false)
                on:focusin=move |_| is_focus_within.set(true)
                on:focusout=move |_| is_focus_within.set(false)
                class="relative"
            >
                <For each=move || list.rows() key=|row| row.key let:row>
                    <ToastRow toast=row.item presence=row.presence stack=stack on_dismiss=dismiss />
                </For>
                <Show when=move || empty.is_mounted()>
                    <li class=EMPTY style=move || empty.style() node_ref=empty.node()>
                        "No notifications, send one to fill the stack"
                    </li>
                </Show>
            </ol>
            <div class="flex items-center gap-2">
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=send_toast>
                    <PlusIcon />
                    "Send a notification"
                </Button>
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Ghost
                    attr:aria-pressed=move || is_pinned_open.get().to_string()
                    disabled=has_no_toasts
                    on_click=toggle_pinned
                    class="text-muted-foreground"
                >
                    <ChevronsUpDownIcon />
                    "Keep expanded"
                </Button>
            </div>
        </div>
    }
}
