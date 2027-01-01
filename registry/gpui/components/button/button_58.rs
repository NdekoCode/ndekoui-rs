use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{CheckIcon, Icon, TrashIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

#[derive(Clone, Copy, PartialEq)]
enum HoldStatus {
    Idle,
    Holding,
    Deleted,
}

struct HoldLabel {
    icon: Icon,
    label: &'static str,
}

const HOLD_DURATION_MS: u64 = 2000;

const DELETED_RESET_MS: u64 = 1800;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

fn fill_layer_look() -> Look {
    Look::new()
        .bg(theme().destructive)
        .pointer_events_none()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_inherit()
        .px_3p5()
        .text_color(white())
}

fn fill_by_clip_look() -> Look {
    Look::new()
        .clip(0.0, 1.0, 0.0, 0.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .group_data("button", "filled", |look| {
            look.clip(0.0, 0.0, 0.0, 0.0)
                .transition_duration(2000)
                .transition_curve(Curve::Linear)
        })
}

fn fill_by_fade_look() -> Look {
    Look::new()
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .group_data("button", "filled", |look| {
            look.opacity(1.0)
                .transition_duration(2000)
                .transition_curve(Curve::Linear)
        })
}

fn content_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
}

fn kept_width_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .invisible()
}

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

fn fill_motion_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return fill_by_fade_look();
    }
    fill_by_clip_look()
}

fn content_of(is_deleted: bool) -> &'static HoldLabel {
    if is_deleted {
        return &DELETED;
    }
    &HOLD
}

fn filled_mark_of(is_filled: bool) -> Option<&'static str> {
    is_filled.then_some("true")
}

fn is_hold_key(event: &KeyDownEvent) -> bool {
    let key = html::key_of(&event).to_string();
    HOLD_KEYS.contains(&key.as_str())
}

fn start_hold(status: Signal<HoldStatus>) {
    let current = *status.peek();
    if current != HoldStatus::Idle {
        return;
    }
    status.set(HoldStatus::Holding);
}

fn cancel_hold(status: Signal<HoldStatus>) {
    let current = *status.peek();
    if current != HoldStatus::Holding {
        return;
    }
    status.set(HoldStatus::Idle);
}

struct HoldContent {
    key: Key,
    is_deleted: bool,
    variants: PresenceMotion,
}

component!(HoldContent);

impl HoldContent {
    #[track_caller]
    pub fn new(variants: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_deleted: false,
            variants,
        }
    }

    pub fn is_deleted(mut self, is_deleted: bool) -> Self {
        self.is_deleted = is_deleted;
        self
    }
}

impl RenderOnce for HoldContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_deleted,
            variants,
            ..
        } = self;

        let swap = use_swap(window, cx, &is_deleted, |is_deleted: &bool| *is_deleted);
        let swap_rows = swap.rows();
        div()
            .look(Look::new().grid())
            .child(
                div()
                    .look(kept_width_look())
                    .data("aria-hidden", true)
                    .child(TrashIcon::new())
                    .child("Hold to delete"),
            )
            .children(swap_rows.into_iter().map(|row| {
                SwapContent::new(row.presence, variants)
                    .key(row.key.to_string())
                    .is_deleted(row.item)
            }))
    }
}

struct SwapContent {
    key: Key,
    is_deleted: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapContent);

impl SwapContent {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_deleted: false,
            presence,
            motion,
        }
    }

    pub fn is_deleted(mut self, is_deleted: bool) -> Self {
        self.is_deleted = is_deleted;
        self
    }
}

impl RenderOnce for SwapContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_deleted,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let content = content_of(is_deleted);
        let glyph = (content.icon).draw().into_any_element();
        div()
            .look(cn([content_look(), presence.look()]))
            .child(glyph)
            .child(content.label)
            .carried(presence)
    }
}

pub struct Button58 {
    key: Key,
}

component!(Button58);
ndekoui_gpui::default_new!(Button58);

#[allow(dead_code)]
impl Button58 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button58 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || HoldStatus::Idle);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_variants = swap_variants_of(should_reduce_motion());
        let is_deleted = status() == HoldStatus::Deleted;
        let is_filled = status() != HoldStatus::Idle;
        use_cleanup_effect(window, cx, {
            let status = status.clone();
            move || {
                let is_holding = status() == HoldStatus::Holding;
                if !is_holding {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let status = status.clone();
                        move || status.set(HoldStatus::Deleted)
                    },
                    HOLD_DURATION_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let status = status.clone();
            move || {
                let is_deleted = status() == HoldStatus::Deleted;
                if !is_deleted {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let status = status.clone();
                        move || status.set(HoldStatus::Idle)
                    },
                    DELETED_RESET_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        let press_pointer = {
            let status = status.clone();
            move |event: PointerEvent| {
                let is_primary_button = event.trigger_button() == Some(MouseButton::Left);
                if !is_primary_button {
                    return;
                }
                start_hold(status);
            }
        };
        let press_key = {
            let status = status.clone();
            move |event: KeyDownEvent| {
                if !is_hold_key(&event) {
                    return;
                }
                prevent_default();
                if event.is_held {
                    return;
                }
                start_hold(status);
            }
        };
        let release_key = {
            let status = status.clone();
            move |event: KeyDownEvent| {
                if !is_hold_key(&event) {
                    return;
                }
                cancel_hold(status);
            }
        };
        let fill_motion = fill_motion_of(should_reduce_motion());
        let fill_look = cn([fill_layer_look(), fill_motion]);
        div()
            .child(
                Button::new()
                    .look(Look::new())
                    .variant(ButtonVariant::Outline)
                    .data("filled", filled_mark_of(is_filled).is_some())
                    .on_pointer_down(press_pointer)
                    .on_pointer_up({
                        let status = status.clone();
                        move |_| cancel_hold(status)
                    })
                    .on_pointer_leave({
                        let status = status.clone();
                        move |_| cancel_hold(status)
                    })
                    .on_pointer_cancel({
                        let status = status.clone();
                        move |_| cancel_hold(status)
                    })
                    .on_key_down(press_key)
                    .on_key_up(release_key)
                    .on_blur(move |_| cancel_hold(status))
                    .on_context_menu(move |_: ClickEvent| prevent_default())
                    .child(HoldContent::new(swap_variants).is_deleted(is_deleted))
                    .child(
                        div()
                            .look(fill_look)
                            .data("aria-hidden", true)
                            .child(HoldContent::new(swap_variants).is_deleted(is_deleted)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .when(is_deleted, |parent| parent.child("Project deleted")),
            )
            .into_any_element()
    }
}
