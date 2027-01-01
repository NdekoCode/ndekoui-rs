use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, TrashIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::timer_ring::TimerRing;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum RemoveStatus {
    Idle,
    Confirming,
    Removed,
}

const CONFIRM_WINDOW_MS: u64 = 3000;

const REMOVED_RESET_MS: u64 = 2000;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const CONFIRM_SECONDS: f64 = CONFIRM_WINDOW_MS as f64 / 1000.0;

fn idle_trash_look() -> Look {
    Look::new()
        .opacity(0.6)
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn confirm_trash_look() -> Look {
    Look::new().transition(Moves::OPACITY, 150, Curve::Default)
}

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

fn trash_look_of(status: RemoveStatus) -> Look {
    if status == RemoveStatus::Idle {
        return idle_trash_look();
    }
    confirm_trash_look()
}

fn next_status_of(status: RemoveStatus) -> RemoveStatus {
    if status == RemoveStatus::Confirming {
        return RemoveStatus::Removed;
    }
    RemoveStatus::Confirming
}

fn cancel_confirmation(status: Signal<RemoveStatus>) {
    let current = *status.peek();
    if current != RemoveStatus::Confirming {
        return;
    }
    status.set(RemoveStatus::Idle);
}

pub struct Button64 {
    key: Key,
}

component!(Button64);
ndekoui_gpui::default_new!(Button64);

#[allow(dead_code)]
impl Button64 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button64 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || RemoveStatus::Idle);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let label_variants = label_variants_of(should_reduce_motion());
        let current_status = status();
        let is_removed = current_status == RemoveStatus::Removed;
        let icon_swap = use_swap(window, cx, &is_removed, |is_removed: &bool| *is_removed);
        let icon_rows = icon_swap.rows();
        let label_swap = use_swap(window, cx, &current_status, |status: &RemoveStatus| *status);
        let label_rows = label_swap.rows();
        use_cleanup_effect(window, cx, {
            let status = status.clone();
            move || {
                let is_confirming = status() == RemoveStatus::Confirming;
                if !is_confirming {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let status = status.clone();
                        move || status.set(RemoveStatus::Idle)
                    },
                    CONFIRM_WINDOW_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let status = status.clone();
            move || {
                let is_removed = status() == RemoveStatus::Removed;
                if !is_removed {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let status = status.clone();
                        move || status.set(RemoveStatus::Idle)
                    },
                    REMOVED_RESET_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        let advance = {
            let status = status.clone();
            move |_| {
                let next = next_status_of(*status.peek());
                status.set(next);
            }
        };
        let cancel_on_escape = {
            let status = status.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                cancel_confirmation(status);
            }
        };
        let variant = variant_of(current_status);
        let announcement = announcement_of(current_status);
        div()
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .overflow_hidden()
                            .when_data("disabled", |look| look.opacity(1.0)),
                    )
                    .variant(variant)
                    .on_click(advance)
                    .on_key_down(cancel_on_escape)
                    .on_blur(move |_| cancel_confirmation(status))
                    .disabled(is_removed)
                    .focusable_when_disabled(true)
                    .child(div().look(Look::new().relative().flex()).children(
                        icon_rows.into_iter().map(|row| {
                            SwapIcon::new(current_status, row.presence, icon_variants)
                                .key(row.key.to_string())
                                .is_removed(row.item)
                        }),
                    ))
                    .child(
                        AnimatedSize::new()
                            .axis(SizeAxis::Width)
                            .r#as(AnimatedSizeAs::Span)
                            .content_look(Look::new().relative().flex())
                            .children(label_rows.into_iter().map(|row| {
                                SwapLabel::new(row.item, row.presence, label_variants)
                                    .key(format!("{:?}", row.key))
                                    .should_reduce_motion(should_reduce_motion())
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .child(announcement),
            )
            .into_any_element()
    }
}

struct SwapIcon {
    key: Key,
    is_removed: bool,
    status: RemoveStatus,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapIcon);

impl SwapIcon {
    #[track_caller]
    pub fn new(status: RemoveStatus, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_removed: false,
            status,
            presence,
            motion,
        }
    }

    pub fn is_removed(mut self, is_removed: bool) -> Self {
        self.is_removed = is_removed;
        self
    }
}

impl RenderOnce for SwapIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_removed,
            status,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let trash_look = trash_look_of(status);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .map(|parent| {
                if is_removed {
                    return parent.child(CheckIcon::new());
                }
                parent.child(TrashIcon::new().look(trash_look))
            })
            .carried(presence)
    }
}

struct SwapLabel {
    key: Key,
    status: RemoveStatus,
    should_reduce_motion: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapLabel);

impl SwapLabel {
    #[track_caller]
    pub fn new(status: RemoveStatus, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status,
            should_reduce_motion: false,
            presence,
            motion,
        }
    }

    pub fn should_reduce_motion(mut self, should_reduce_motion: bool) -> Self {
        self.should_reduce_motion = should_reduce_motion;
        self
    }
}

impl RenderOnce for SwapLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            should_reduce_motion,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = label_of(status);
        let is_confirming = status == RemoveStatus::Confirming;
        let shows_countdown = is_confirming && !should_reduce_motion;
        div()
            .look(cn([
                Look::new().flex().items_center().gap_2(),
                presence.look(),
            ]))
            .child(label)
            .when(shows_countdown, |parent| {
                parent.child(
                    TimerRing::new()
                        .share(0.0)
                        .from(1.0)
                        .seconds(CONFIRM_SECONDS),
                )
            })
            .carried(presence)
    }
}
