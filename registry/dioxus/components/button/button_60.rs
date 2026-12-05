use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, LoaderCircleIcon, SendIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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
    icon: fn() -> Element,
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

fn idle_icon_view() -> Element {
    rsx! {
        SendIcon { class: "opacity-60" }
    }
}

fn publishing_icon_view() -> Element {
    rsx! {
        LoaderCircleIcon { class: "animate-spin" }
    }
}

fn published_icon_view() -> Element {
    rsx! {
        CheckIcon {
        }
    }
}

fn publish_status_text(publish_status: PublishStatus) -> &'static str {
    match publish_status {
        PublishStatus::Idle => "idle",
        PublishStatus::Publishing => "publishing",
        PublishStatus::Published => "published",
    }
}

/// The label and icon morph from publish to publishing to published, and the
/// width follows.
#[component]
pub fn Button60() -> Element {
    let mut status: Signal<PublishStatus> = use_signal(|| PublishStatus::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let label_variants = label_variants_of(should_reduce_motion());
    let state = state_of(status());
    let is_publishing = status() == PublishStatus::Publishing;
    let is_busy = status() != PublishStatus::Idle;
    let swap = use_swap(&status(), |status: &PublishStatus| *status);
    let swap_rows = swap.rows();
    let swap_2 = use_swap(&status(), |status: &PublishStatus| *status);
    let swap_2_rows = swap_2.rows();
    let publish = move |_| status.set(PublishStatus::Publishing);
    use_cleanup_effect(move || {
        let is_publishing = status() == PublishStatus::Publishing;
        if !is_publishing {
            return;
        }
        let timeout = start_timeout(
            move || status.set(PublishStatus::Published),
            PUBLISH_DURATION_MS,
        );
        on_cleanup(move || timeout.clear());
    });
    use_cleanup_effect(move || {
        let is_published = status() == PublishStatus::Published;
        if !is_published {
            return;
        }
        let timeout = start_timeout(move || status.set(PublishStatus::Idle), PUBLISHED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    rsx! {
        Button {
            onclick: publish,
            disabled: is_busy,
            focusable_when_disabled: true,
            aria_busy: "{is_publishing}",
            class: "data-disabled:opacity-100",
            span { class: "relative flex",
                for row in swap_rows {
                    SwapRow {
                        key: "{publish_status_text(row.key)}",
                        status: row.item,
                        presence: row.presence,
                        motion: icon_variants,
                    }
                }
            }
            AnimatedSize {
                axis: SizeAxis::Width,
                r#as: AnimatedSizeAs::Span,
                content_class: "relative flex",
                for row in swap_2_rows {
                    SwapRow2 {
                        key: "{publish_status_text(row.key)}",
                        status: row.item,
                        presence: row.presence,
                        motion: label_variants,
                    }
                }
            }
        }
        span { class: "sr-only", role: "status", "{state.announcement}" }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(status: PublishStatus, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let state = state_of(status);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {(state.icon)()}
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow2(status: PublishStatus, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let state = state_of(status);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{state.label}"
        }
    }
}
