use dioxus::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::StreamedText;

use super::approval_card::{ApprovalCard, RequestView, request_view_of};
use super::call_row::CallRow;
use super::data::{OPERATOR, ResultKind, SeedId, seed_of, step_seed_of};
use super::result_cards::ResultCard;
use super::session::{ANSWER_WORD_MS, Decision, StepRun, StepStatus, Turn, TurnStage};
use super::thinking_row::ThinkingRow;

/// The operator's tile, beside each of its turns.
#[component]
pub fn OperatorTile() -> Element {
    let color = series_color_of(OPERATOR.series);

    rsx! {
        MeshTile { seed: OPERATOR.name, color, size: MeshTileSize::Lg }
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

/// The operator's side of a turn: its thought, the calls it made with what
/// they produced, its request and its answer.
#[component]
pub fn AgentTurn(
    turn: Turn,
    #[props(!optional)] pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
) -> Element {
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

    rsx! {
        div { class: "flex items-start gap-2.5",
            OperatorTile {}
            div { class: "flex min-w-0 flex-1 flex-col gap-3 pt-1",
                span { class: "sr-only", "{OPERATOR.name}" }
                if let Some(text) = seed.thought {
                    ThinkingRow {
                        text,
                        stage: turn.stage,
                        effort: turn.effort,
                        is_active,
                        started_at: turn.started_at,
                        thought_ended_at: turn.thought_ended_at,
                    }
                }
                if has_steps {
                    ol {
                        "aria-label": "What the agent did",
                        class: "flex flex-col",
                        for (index, run) in steps {
                            CallRow {
                                key: "{run.id:?}",
                                run,
                                is_last: Some(index) == last_index,
                                if let Some(kind) = result_kind_of(run) {
                                    ResultCard { kind }
                                }
                            }
                        }
                    }
                }
                if has_request {
                    ApprovalCard { request, pressed, on_decide }
                }
                if shows_canned {
                    p { class: "text-muted-foreground text-sm leading-relaxed", "{seed.answer}" }
                }
                if shows_streamed {
                    p { class: "text-sm leading-relaxed",
                        StreamedText {
                            text: seed.answer,
                            is_streaming: is_answering,
                            is_active,
                            word_ms: ANSWER_WORD_MS,
                        }
                    }
                }
            }
        }
    }
}
