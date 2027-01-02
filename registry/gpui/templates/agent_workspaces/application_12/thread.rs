use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::StreamedText;

use super::data::{ANSWER, CODER, FOLLOW_UP_REPLY, PanelTab};
use super::pull_request::PullRequest;
use super::session::{ANSWER_WORD_MS, CodingState, Decision, Stage, has_reached};
use super::work_steps::WorkSteps;

fn person_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .max_w(relative(0.85))
        .self_end()
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
}

fn coder_tile() -> AnyElement {
    let color = series_color_of(CODER.series);
    MeshTile::new()
        .seed(CODER.name)
        .color(color)
        .size(MeshTileSize::Lg)
        .into_any_element()
}

pub struct Thread {
    key: Key,
    state: CodingState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_show: EventHandler<PanelTab>,
    on_decide: EventHandler<Decision>,
}

component!(Thread);

#[allow(dead_code)]
impl Thread {
    #[track_caller]
    pub fn new(state: CodingState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            is_active: false,
            on_show: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_show(mut self, on_show: impl Fn(PanelTab) + 'static) -> Self {
        self.on_show = Callback::new(on_show);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for Thread {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            is_active,
            on_show,
            on_decide,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let stage = state.stage;
        let has_task = state.task.is_some();
        let task = state.task.clone().unwrap_or_default();
        let shows_answer = has_reached(stage, Stage::Answering);
        let shows_request = has_reached(stage, Stage::Asking);
        let follow_ups = state.follow_ups.iter().enumerate();

        div()
            .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
            .track_scroll(&follow.handle())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .min_h_full()
                            .w_full()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .py_5(),
                    )
                    .when(
                        !has_task,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .m_auto()
                                                .max_w_80()
                                                .text_center()
                                                .text_size(px(13.0))
                                                .line_height(relative(1.625)),
                                        )
                                        .child(
                                            "Describe a bug. The agent reads the code, proves the bug with a failing test, fixes it and asks before it opens a pull request.",
                                        ),
                                )
                        },
                    )
                    .when(
                        has_task,
                        |parent| {
                            parent.child(div().look(person_bubble_look()).child(task))
                        },
                    )
                    .when(
                        has_task,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(Look::new().flex().items_start().gap_2p5())
                                        .child(coder_tile())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .flex_col()
                                                        .gap_3()
                                                        .pt_1(),
                                                )
                                                .child(div().look(Look::new().sr_only()).child(CODER.name))
                                                .child(
                                                    WorkSteps::new(state.steps.clone())
                                                        .files_read(state.files_read)
                                                        .hunks_done(state.hunks_done)
                                                        .is_working(stage == Stage::Working)
                                                        .on_show(move |event| on_show.call(event)),
                                                )
                                                .when(
                                                    shows_answer,
                                                    |parent| {
                                                        parent
                                                            .child(
                                                                div()
                                                                    .look(Look::new().text_sm().line_height(relative(1.625)))
                                                                    .child(
                                                                        StreamedText::new()
                                                                            .text(ANSWER)
                                                                            .is_streaming(stage == Stage::Answering)
                                                                            .is_active(is_active)
                                                                            .word_ms(ANSWER_WORD_MS),
                                                                    ),
                                                            )
                                                    },
                                                )
                                                .when(
                                                    shows_request,
                                                    |parent| {
                                                        parent
                                                            .child(
                                                                PullRequest::new(stage)
                                                                    .when_some(
                                                                        pressed,
                                                                        |parent, pressed| parent.pressed(pressed),
                                                                    )
                                                                    .on_decide(move |event| on_decide.call(event)),
                                                            )
                                                    },
                                                ),
                                        ),
                                )
                        },
                    )
                    .children(
                        follow_ups
                            .flat_map(|(index, text)| {
                                Roots::new()
                                    .child(
                                        div()
                                            .id(index)
                                            .look(person_bubble_look())
                                            .child(text.clone()),
                                    )
                                    .child(
                                        div()
                                            .id(index)
                                            .look(Look::new().flex().items_start().gap_2p5())
                                            .child(coder_tile())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .min_w_0()
                                                            .flex_1()
                                                            .pt_1()
                                                            .text_sm()
                                                            .line_height(relative(1.625)),
                                                    )
                                                    .child(FOLLOW_UP_REPLY),
                                            ),
                                    )
                            }),
                    ),
            )
            .child(follow.probe())
    }
}
