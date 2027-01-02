use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::activity_timeline::ActivityTimeline;
use super::cited_answer::CitedAnswer;
use super::data::{FOLLOW_UP_REPLY, RESEARCHER};
use super::session::{Decision, ResearchState, Stage};
use super::share_request::ShareRequest;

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

fn researcher_tile() -> AnyElement {
    let color = series_color_of(RESEARCHER.series);
    MeshTile::new()
        .seed(RESEARCHER.name)
        .color(color)
        .size(MeshTileSize::Lg)
        .into_any_element()
}

pub struct Thread {
    key: Key,
    state: ResearchState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
}

component!(Thread);

#[allow(dead_code)]
impl Thread {
    #[track_caller]
    pub fn new(state: ResearchState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            is_active: false,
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
            on_decide,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let stage = state.stage;
        let has_question = state.question.is_some();
        let question = state.question.clone();
        let question = question.unwrap_or_default();
        let shows_answer = stage >= Stage::Answering;
        let shows_request = stage >= Stage::Asking;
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
                        !has_question,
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
                                            "Ask a question about the workspace. Each step shows here while the memo is written in its panel.",
                                        ),
                                )
                        },
                    )
                    .when(
                        has_question,
                        |parent| {
                            parent
                                .child(div().look(person_bubble_look()).child(question))
                        },
                    )
                    .when(
                        has_question,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(Look::new().flex().items_start().gap_2p5())
                                        .child(researcher_tile())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new().flex().min_w_0().flex_1().flex_col().gap_3(),
                                                )
                                                .child(
                                                    div().look(Look::new().sr_only()).child(RESEARCHER.name),
                                                )
                                                .child(
                                                    ActivityTimeline::new(state.activity.clone())
                                                        .is_researching(stage == Stage::Researching)
                                                        .started_at(state.started_at)
                                                        .ended_at(state.ended_at),
                                                )
                                                .when(
                                                    shows_answer,
                                                    |parent| {
                                                        parent
                                                            .child(
                                                                CitedAnswer::new()
                                                                    .is_streaming(stage == Stage::Answering)
                                                                    .is_active(is_active)
                                                                    .demo_lit_source(state.demo_lit_source),
                                                            )
                                                    },
                                                )
                                                .when(
                                                    shows_request,
                                                    |parent| {
                                                        parent
                                                            .child(
                                                                ShareRequest::new(stage)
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
                                            .child(researcher_tile())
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
