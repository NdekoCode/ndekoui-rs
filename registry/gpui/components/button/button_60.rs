use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon, SendIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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
    icon: fn() -> AnyElement,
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

fn idle_icon_view() -> AnyElement {
    SendIcon::new()
        .look(Look::new().opacity(0.6))
        .into_any_element()
}

fn publishing_icon_view() -> AnyElement {
    LoaderCircleIcon::new()
        .look(Look::new().animate(Animation::Spin))
        .into_any_element()
}

fn published_icon_view() -> AnyElement {
    CheckIcon::new().into_any_element()
}

fn publish_status_text(publish_status: PublishStatus) -> &'static str {
    match publish_status {
        PublishStatus::Idle => "idle",
        PublishStatus::Publishing => "publishing",
        PublishStatus::Published => "published",
    }
}

pub struct Button60 {
    key: Key,
}

component!(Button60);
ndekoui_gpui::default_new!(Button60);

#[allow(dead_code)]
impl Button60 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button60 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status: Signal<PublishStatus> = use_signal(window, cx, || PublishStatus::Idle);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let label_variants = label_variants_of(should_reduce_motion());
        let state = state_of(status());
        let is_publishing = status() == PublishStatus::Publishing;
        let is_busy = status() != PublishStatus::Idle;
        let swap = use_swap(window, cx, &status(), |status: &PublishStatus| *status);
        let swap_rows = swap.rows();
        let swap_2 = use_swap(window, cx, &status(), |status: &PublishStatus| *status);
        let swap_2_rows = swap_2.rows();
        let publish = {
            let status = status.clone();
            move |_| status.set(PublishStatus::Publishing)
        };
        use_cleanup_effect(window, cx, {
            let status = status.clone();
            move || {
                let is_publishing = status() == PublishStatus::Publishing;
                if !is_publishing {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let status = status.clone();
                        move || status.set(PublishStatus::Published)
                    },
                    PUBLISH_DURATION_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        use_cleanup_effect(window, cx, move || {
            let is_published = status() == PublishStatus::Published;
            if !is_published {
                return;
            }
            let timeout = start_timeout(
                {
                    let status = status.clone();
                    move || status.set(PublishStatus::Idle)
                },
                PUBLISHED_RESET_MS,
            );
            on_cleanup(move || timeout.clear());
        });
        div()
            .child(
                Button::new()
                    .look(Look::new().when_data("disabled", |look| look.opacity(1.0)))
                    .on_click(publish)
                    .disabled(is_busy)
                    .focusable_when_disabled(true)
                    .aria_busy(is_publishing)
                    .child(div().look(Look::new().relative().flex()).children(
                        swap_rows.into_iter().map(|row| {
                            SwapRow::new(row.item, row.presence, icon_variants)
                                .key(publish_status_text(row.key))
                        }),
                    ))
                    .child(
                        AnimatedSize::new()
                            .axis(SizeAxis::Width)
                            .r#as(AnimatedSizeAs::Span)
                            .content_look(Look::new().relative().flex())
                            .children(swap_2_rows.into_iter().map(|row| {
                                SwapRow2::new(row.item, row.presence, label_variants)
                                    .key(publish_status_text(row.key))
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .child(state.announcement),
            )
            .into_any_element()
    }
}

struct SwapRow {
    key: Key,
    status: PublishStatus,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(status: PublishStatus, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let state = state_of(status);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child((state.icon)())
            .carried(presence)
    }
}

struct SwapRow2 {
    key: Key,
    status: PublishStatus,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow2);

impl SwapRow2 {
    #[track_caller]
    pub fn new(status: PublishStatus, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SwapRow2 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let state = state_of(status);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(state.label)
            .carried(presence)
    }
}
