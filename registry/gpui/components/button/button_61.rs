use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, DownloadIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DownloadStatus {
    Idle,
    Downloading,
    Done,
}

const PROGRESS_STEPS: [i32; 11] = [6, 14, 27, 38, 46, 59, 71, 80, 88, 96, 100];

const COMPLETE: i32 = 100;

const STEP_MS: u64 = 180;

const SETTLE_MS: u64 = 220;

const DONE_RESET_MS: u64 = 2200;

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.12))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .z(-10)
        .transition(Moves::MOVE | Moves::OPACITY, 180, Curve::Linear)
}

fn percent_look() -> Look {
    Look::new()
        .ml_1()
        .block()
        .using(|look, vars| look.w(vars.em(2.4)))
        .text_right()
        .tabular()
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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

fn next_progress_of(progress: i32) -> i32 {
    let next_step = PROGRESS_STEPS.into_iter().find(|step| *step > progress);
    let Some(next_step) = next_step else {
        return COMPLETE;
    };
    next_step
}

fn announcement_of(status: DownloadStatus) -> &'static str {
    match status {
        DownloadStatus::Idle => "",
        DownloadStatus::Downloading => "Downloading the report",
        DownloadStatus::Done => "Report downloaded",
    }
}

fn fill_style_of(status: DownloadStatus, progress: i32) -> Look {
    let offset = progress - COMPLETE;
    let is_downloading = status == DownloadStatus::Downloading;
    let opacity = u8::from(is_downloading);
    Look::new()
        .translate(relative(offset as f32 / 100.0), px(0.0))
        .opacity(opacity as f32)
}

fn percent_of(progress: i32) -> String {
    format!("{progress}%")
}

pub struct Button61 {
    key: Key,
}

component!(Button61);
ndekoui_gpui::default_new!(Button61);

#[allow(dead_code)]
impl Button61 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button61 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || DownloadStatus::Idle);
        let progress = use_signal(window, cx, || 0);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let label_variants = label_variants_of(should_reduce_motion());
        let current_status = status();
        let current_progress = progress();
        let is_downloading = current_status == DownloadStatus::Downloading;
        let is_done = current_status == DownloadStatus::Done;
        let is_busy = current_status != DownloadStatus::Idle;
        let icon_swap = use_swap(window, cx, &is_done, |is_done: &bool| *is_done);
        let icon_rows = icon_swap.rows();
        let label_swap = use_swap(window, cx, &current_status, |status: &DownloadStatus| {
            *status
        });
        let label_rows = label_swap.rows();
        use_cleanup_effect(window, cx, {
            let progress = progress.clone();
            let status = status.clone();
            move || {
                let is_downloading = status() == DownloadStatus::Downloading;
                if !is_downloading {
                    return;
                }
                let step = {
                    let progress = progress.clone();
                    move || {
                        let current = *progress.peek();
                        let next = next_progress_of(current);
                        progress.set(next);
                    }
                };
                let interval = start_interval(step, STEP_MS);
                on_cleanup(move || interval.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let progress = progress.clone();
            let status = status.clone();
            move || {
                let is_downloading = status() == DownloadStatus::Downloading;
                let is_at_end = progress() == COMPLETE;
                if !is_downloading {
                    return;
                }
                if !is_at_end {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let status = status.clone();
                        move || status.set(DownloadStatus::Done)
                    },
                    SETTLE_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let progress = progress.clone();
            let status = status.clone();
            move || {
                let is_done = status() == DownloadStatus::Done;
                if !is_done {
                    return;
                }
                let reset = {
                    let progress = progress.clone();
                    let status = status.clone();
                    move || {
                        progress.set(0);
                        status.set(DownloadStatus::Idle);
                    }
                };
                let timeout = start_timeout(reset, DONE_RESET_MS);
                on_cleanup(move || timeout.clear());
            }
        });
        let start_download = move |_| {
            progress.set(0);
            status.set(DownloadStatus::Downloading);
        };
        let fill_style = fill_style_of(current_status, current_progress);
        let announcement = announcement_of(current_status);
        div()
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .overflow_hidden()
                            .when_data("disabled", |look| look.opacity(1.0)),
                    )
                    .variant(ButtonVariant::Outline)
                    .on_click(start_download)
                    .disabled(is_busy)
                    .focusable_when_disabled(true)
                    .aria_busy(is_downloading)
                    .child(
                        div()
                            .look(cn([fill_look(), fill_style]))
                            .data("aria-hidden", true),
                    )
                    .child(div().look(Look::new().relative().flex()).children(
                        icon_rows.into_iter().map(|row| {
                            SwapIcon::new(row.presence, icon_variants)
                                .key(row.key.to_string())
                                .is_done(row.item)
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
                                    .progress(current_progress)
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
    is_done: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapIcon);

impl SwapIcon {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_done: false,
            presence,
            motion,
        }
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }
}

impl RenderOnce for SwapIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_done,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .map(|parent| {
                if is_done {
                    return parent.child(CheckIcon::new());
                }
                parent.child(DownloadIcon::new().look(Look::new().opacity(0.6)))
            })
            .carried(presence)
    }
}

struct SwapLabel {
    key: Key,
    status: DownloadStatus,
    progress: i32,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapLabel);

impl SwapLabel {
    #[track_caller]
    pub fn new(status: DownloadStatus, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status,
            progress: 0,
            presence,
            motion,
        }
    }

    pub fn progress(mut self, progress: i32) -> Self {
        self.progress = progress;
        self
    }
}

impl RenderOnce for SwapLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            progress,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let percent = percent_of(progress);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(match status {
                DownloadStatus::Downloading => Roots::new()
                    .child("Downloading")
                    .child(div().look(percent_look()).child(percent))
                    .into_any_element(),
                DownloadStatus::Done => "Downloaded".into_any_element(),
                DownloadStatus::Idle => "Download report".into_any_element(),
            })
            .carried(presence)
    }
}
