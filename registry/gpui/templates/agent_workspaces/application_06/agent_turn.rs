use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::StreamedText;

use super::approval_card::{ApprovalCard, RequestView, request_view_of};
use super::call_row::CallRow;
use super::data::{OPERATOR, ResultKind, SeedId, seed_of, step_seed_of};
use super::result_cards::ResultCard;
use super::session::{ANSWER_WORD_MS, Decision, StepRun, StepStatus, Turn, TurnStage};
use super::thinking_row::ThinkingRow;

pub struct OperatorTile {
    key: Key,
}

component!(OperatorTile);
ndekoui_gpui::default_new!(OperatorTile);

#[allow(dead_code)]
impl OperatorTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OperatorTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = series_color_of(OPERATOR.series);

        MeshTile::new()
            .seed(OPERATOR.name)
            .color(color)
            .size(MeshTileSize::Lg)
    }
}

fn result_kind_of(run: StepRun) -> Option<ResultKind> {
    if run.status != StepStatus::Done {
        return None;
    }
    let seed = step_seed_of(run.id);
    seed.result
}

fn has_answer_of(stage: TurnStage) -> bool {
    matches!(stage, TurnStage::Answering | TurnStage::Done)
}

pub struct AgentTurn {
    key: Key,
    turn: Turn,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
}

component!(AgentTurn);

#[allow(dead_code)]
impl AgentTurn {
    #[track_caller]
    pub fn new(turn: Turn) -> Self {
        Self {
            key: Key::here(),
            turn,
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

impl RenderOnce for AgentTurn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            turn,
            pressed,
            is_active,
            on_decide,
            ..
        } = self;

        let seed = seed_of(turn.seed_id);
        let request = request_view_of(&turn);
        let last_index = turn.steps.len().checked_sub(1);
        let has_steps = !turn.steps.is_empty();
        let has_request = request != RequestView::None;
        let is_answering = turn.stage == TurnStage::Answering;
        let has_answer = has_answer_of(turn.stage);
        let is_canned = turn.seed_id == SeedId::Canned;
        let shows_canned = has_answer && is_canned;
        let shows_streamed = has_answer && !is_canned;
        let steps = turn.steps.iter().copied().enumerate();

        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(OperatorTile::new())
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
                    .child(div().look(Look::new().sr_only()).child(OPERATOR.name))
                    .when_some(seed.thought, |parent, text| {
                        parent.child(
                            ThinkingRow::new(turn.stage)
                                .text(text)
                                .effort(turn.effort)
                                .is_active(is_active)
                                .started_at(turn.started_at)
                                .thought_ended_at(turn.thought_ended_at),
                        )
                    })
                    .when(has_steps, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_col())
                                .role(Role::List)
                                .aria_label("What the agent did")
                                .children(steps.map(|(index, run)| {
                                    CallRow::new(run)
                                        .key(format!("{:?}", run.id))
                                        .is_last(Some(index) == last_index)
                                        .when_some(result_kind_of(run), |parent, kind| {
                                            parent.child(ResultCard::new(kind))
                                        })
                                })),
                        )
                    })
                    .when(has_request, |parent| {
                        parent.child(
                            ApprovalCard::new(request)
                                .pressed(pressed)
                                .on_decide(move |event| on_decide.call(event)),
                        )
                    })
                    .when(shows_canned, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_sm()
                                        .line_height(relative(1.625)),
                                )
                                .child(seed.answer),
                        )
                    })
                    .when(shows_streamed, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().text_sm().line_height(relative(1.625)))
                                .child(
                                    StreamedText::new()
                                        .text(seed.answer)
                                        .is_streaming(is_answering)
                                        .is_active(is_active)
                                        .word_ms(ANSWER_WORD_MS),
                                ),
                        )
                    }),
            )
    }
}
