use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon, SendIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::Button;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum PublishStatus {
    Idle,
    Publishing,
    Published,
}

const PUBLISH_DURATION_MS: u64 = 1400;

const PUBLISHED_RESET_MS: u64 = 2200;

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

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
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

struct State {
    icon: fn() -> AnyView,
    label: &'static str,
    announcement: &'static str,
}

fn state_of(publish_status: PublishStatus) -> &'static State {
    match publish_status {
        PublishStatus::Idle => &State {
            icon: idle_icon_view,
            label: "Publish",
            announcement: "",
        },
        PublishStatus::Publishing => &State {
            icon: publishing_icon_view,
            label: "Publishing",
            announcement: "Publishing the post",
        },
        PublishStatus::Published => &State {
            icon: published_icon_view,
            label: "Published",
            announcement: "Post published",
        },
    }
}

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

fn idle_icon_view() -> AnyView {
    view! { <SendIcon class="opacity-60" /> }.into_any()
}

fn publishing_icon_view() -> AnyView {
    view! { <LoaderCircleIcon class="animate-spin" /> }.into_any()
}

fn published_icon_view() -> AnyView {
    view! { <CheckIcon /> }.into_any()
}

fn shown_text(text: &'static str) -> Option<&'static str> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// The label and icon morph from publish to publishing to published, and the
/// width follows.
#[component]
pub fn Button60() -> impl IntoView {
    let status: RwSignal<PublishStatus> = RwSignal::new(PublishStatus::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let label_variants = move || label_variants_of(should_reduce_motion.get());
    let state = move || state_of(status.get());
    let is_publishing = move || status.get() == PublishStatus::Publishing;
    let is_busy = move || status.get() != PublishStatus::Idle;
    let swap = use_swap(
        Signal::derive(move || status.get()),
        |status: &PublishStatus| *status,
    );
    let swap_motion = Signal::derive(icon_variants);
    let swap_2 = use_swap(
        Signal::derive(move || status.get()),
        |status: &PublishStatus| *status,
    );
    let swap_2_motion = Signal::derive(label_variants);
    let disabled = Signal::derive(is_busy);
    let publish = move |_| status.set(PublishStatus::Publishing);
    Effect::new(move |_| {
        let is_publishing = status.get() == PublishStatus::Publishing;
        if !is_publishing {
            return;
        }
        let timeout = start_timeout(
            move || status.set(PublishStatus::Published),
            PUBLISH_DURATION_MS,
        );
        on_cleanup(move || timeout.clear());
    });
    Effect::new(move |_| {
        let is_published = status.get() == PublishStatus::Published;
        if !is_published {
            return;
        }
        let timeout = start_timeout(move || status.set(PublishStatus::Idle), PUBLISHED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    view! {
        <Button
            on_click=publish
            disabled=disabled
            focusable_when_disabled=true
            attr:aria-busy=move || is_publishing().to_string()
            class="data-disabled:opacity-100"
        >
            <span class="relative flex">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow status=row.item presence=row.presence motion=swap_motion />
                </For>
            </span>
            <AnimatedSize
                axis=SizeAxis::Width
                r#as=AnimatedSizeAs::Span
                content_class="relative flex"
            >
                <For each=move || swap_2.rows() key=|row| row.key let:row>
                    <SwapRow2 status=row.item presence=row.presence motion=swap_2_motion />
                </For>
            </AnimatedSize>
        </Button>
        <span class="sr-only" role="status">{move || shown_text(state().announcement)}</span>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    status: PublishStatus,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let state = state_of(status);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {(state.icon)()}
        </span>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow2(
    status: PublishStatus,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let state = state_of(status);
    let text = state.label;
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>{text}</span>
    }
}
