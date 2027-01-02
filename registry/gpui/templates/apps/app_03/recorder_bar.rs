use gpui::{Empty, Role};
use ndekoui_gpui::icons::{BookmarkIcon, MicIcon, PauseIcon, StopIcon, TrashIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::spinner::Spinner;

use super::model::{Phase, clock_of};
use super::store::{Store, act};

fn bar_look() -> Look {
    Look::new()
        .bg(theme().popover)
        .ring(theme().hairline, theme().border)
        .flex()
        .h(rems(3.5))
        .max_w_full()
        .items_center()
        .gap_1()
        .rounded_full()
        .px_2p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(12.0), black().opacity(0.28))
            .blur_radius(px(32.0))
            .spread_radius(px(-12.0))])
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(0.5)).opacity(0.0))
}

fn toggle_label_of(phase: Phase) -> &'static str {
    if phase == Phase::Recording {
        return "Pause recording";
    }
    "Resume recording"
}

fn dot_tone_of(phase: Phase) -> Look {
    if phase == Phase::Recording {
        return Look::new().bg(theme().destructive);
    }
    Look::new().bg(theme().muted_foreground.opacity(0.5))
}

struct Clock {
    key: Key,
    store: Store,
}

component!(Clock);

impl Clock {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Clock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let phase = store.read().phase;
        let time = clock_of(store.read().live_seconds());
        div()
            .look(Look::new().flex().items_center().gap_2p5().pl_2().pr_1())
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .size_2()
                            .flex_shrink_0()
                            .rounded_full()
                            .transition(Moves::COLORS, 150, Curve::Default),
                        dot_tone_of(phase),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .w_11()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .role(Role::Timer)
                    .child(time),
            )
            .child(
                LevelBars::new()
                    .look(
                        Look::new()
                            .h_6()
                            .below_container(px(448.0), |look| look.hidden()),
                    )
                    .is_active(phase == Phase::Recording)
                    .count(14),
            )
    }
}

pub struct RecorderBar {
    key: Key,
    store: Store,
}

component!(RecorderBar);

#[allow(dead_code)]
impl RecorderBar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for RecorderBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let phase = store.read().phase;
        let live = store.read().live;
        let is_live_open = store.read().is_live_open();
        let is_recording = phase == Phase::Recording;
        if phase == Phase::Idle {
            return Empty.into_any_element();
        }
        if phase == Phase::Writing {
            return div()
                .look(cn([
                    bar_look(),
                    Look::new().gap_2p5().px_5().text_size(px(13.0)),
                ]))
                .role(Role::Status)
                .child(Spinner::new().look(Look::new().size_4()))
                .child("Writing the summary")
                .into_any_element();
        }
        div()
            .look(bar_look())
            .role(Role::Group)
            .aria_label("Recorder")
            .child(Clock::new(store))
            .when(!is_live_open, |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().below_container(px(448.0), |look| look.hidden()))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click({
                            let store = store.clone();
                            move |_| {
                                if let Some(id) = live {
                                    act(store, |recorder| recorder.show(id));
                                }
                            }
                        })
                        .child("Show transcript"),
                )
            })
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Mark this moment")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |recorder| recorder.mark())
                    })
                    .child(BookmarkIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Discard this recording")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |recorder| recorder.is_discarding = true)
                    })
                    .child(TrashIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::IconSm)
                    .aria_label(toggle_label_of(phase))
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |recorder| recorder.toggle())
                    })
                    .map(|parent| {
                        if is_recording {
                            return parent.child(PauseIcon::new());
                        }
                        parent.child(MicIcon::new())
                    }),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .on_click(move |_| act(store, |recorder| recorder.stop()))
                    .child(StopIcon::new())
                    .child("Finish"),
            )
            .into_any_element()
    }
}
