use leptos::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::StreamedText;

use super::approval_card::{ApprovalCard, RequestView, request_view_of};
use super::call_row::CallRow;
use super::data::{OPERATOR, ResultKind, SeedId, StepId, TurnSeed, seed_of, step_seed_of};
use super::result_cards::ResultCard;
use super::session::{ANSWER_WORD_MS, Decision, StepRun, StepStatus, Turn, TurnStage};
use super::thinking_row::ThinkingRow;

/// The operator's tile, beside each of its turns.
#[component]
pub fn OperatorTile() -> impl IntoView {
    let color = series_color_of(OPERATOR.series);
    view! { <MeshTile seed=OPERATOR.name color=color size=MeshTileSize::Lg /> }
}

fn result_kind_of(run: StepRun) -> Option<ResultKind> {
    if run.status != StepStatus::Done {
        return None;
    }
    let seed = step_seed_of(run.id);
    seed.result
}

fn run_in(steps: &[StepRun], id: StepId) -> Option<StepRun> {
    let found = steps.iter().find(|run| run.id == id);
    found.copied()
}

fn is_last_in(steps: &[StepRun], id: StepId) -> bool {
    let last = steps.last();
    last.is_some_and(|run| run.id == id)
}

fn has_answer_of(stage: TurnStage) -> bool {
    matches!(stage, TurnStage::Answering | TurnStage::Done)
}

/// A step of the turn. It reads its run live, so a step that ends stays in
/// place and shows what it produced.
fn step_of(first: StepRun, turn: Signal<Turn>) -> impl IntoView {
    let id = first.id;
    let run = Memo::new(move |_| {
        let found = turn.with(|current| run_in(&current.steps, id));
        found.unwrap_or(first)
    });
    let is_last = Memo::new(move |_| turn.with(|current| is_last_in(&current.steps, id)));
    let result = move || {
        let kind = result_kind_of(run.get());
        kind.map(|kind| view! { <ResultCard kind=kind /> })
    };

    view! { <CallRow run=run is_last=is_last>{result}</CallRow> }
}

/// A canned turn answers at once, in a quieter tone. The others stream
/// their answer word by word.
fn answer_of(
    seed: &'static TurnSeed,
    is_answering: Signal<bool>,
    is_active: Signal<bool>,
) -> AnyView {
    if seed.id == SeedId::Canned {
        let answer =
            view! { <p class="text-muted-foreground text-sm leading-relaxed">{seed.answer}</p> };
        return answer.into_any();
    }
    view! {
        <p class="text-sm leading-relaxed">
            <StreamedText
                text=seed.answer.to_string()
                is_streaming=is_answering
                is_active=is_active
                word_ms=ANSWER_WORD_MS
            />
        </p>
    }
    .into_any()
}

/// The operator's side of a turn: its thought, the calls it made with what
/// they produced, its request and its answer.
#[component]
pub fn AgentTurn(
    #[prop(into)] turn: Signal<Turn>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] is_active: Signal<bool>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let first = turn.get_untracked();
    let seed = seed_of(first.seed_id);
    let stage = Memo::new(move |_| turn.with(|current| current.stage));
    let stage = Signal::from(stage);
    let thought_ended_at = Signal::derive(move || turn.with(|current| current.thought_ended_at));
    let has_steps = move || turn.with(|current| !current.steps.is_empty());
    let steps = move || turn.with(|current| current.steps.clone());
    let request = Memo::new(move |_| turn.with(request_view_of));
    let request = Signal::from(request);
    let has_request = move || request.get() != RequestView::None;
    let has_answer = move || has_answer_of(stage.get());
    let is_answering = Signal::derive(move || stage.get() == TurnStage::Answering);
    let thinking = seed.thought.map(|text| {
        view! {
            <ThinkingRow
                text=text
                stage=stage
                effort=first.effort
                is_active=is_active
                started_at=first.started_at
                thought_ended_at=thought_ended_at
            />
        }
    });

    view! {
        <div class="flex items-start gap-2.5">
            <OperatorTile />
            <div class="flex min-w-0 flex-1 flex-col gap-3 pt-1">
                <span class="sr-only">{OPERATOR.name}</span>
                {thinking}
                <Show when=has_steps>
                    <ol aria-label="What the agent did" class="flex flex-col">
                        <For each=steps key=|run| run.id children=move |run| step_of(run, turn) />
                    </ol>
                </Show>
                <Show when=has_request>
                    <ApprovalCard request=request pressed=pressed on_decide=on_decide />
                </Show>
                <Show when=has_answer>{answer_of(seed, is_answering, is_active)}</Show>
            </div>
        </div>
    }
}
