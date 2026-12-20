use leptos::prelude::*;

use crate::components::lib::agent_run::format_cost;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::json_view::JsonView;
use crate::components::ui::streamed_text::StreamedText;

use super::capitalized::capitalized;
use super::model::Step;
use super::run::{Run, StepExchange, StepRun, StepStatus, WORD_MS, exchange_of, has_run};
use super::state_mark::{StateMark, state_words_of};

const NOTE: &str = "text-muted-foreground text-[13px] leading-relaxed";

const NOT_RUN: &str = "This step has not run yet. Test run sends a sample email through the flow";

const SECTION: &str = "flex flex-col gap-1.5";

const SECTION_TITLE: &str = "text-muted-foreground text-xs font-medium";

/// What the panel shows for the step in the last run.
#[derive(Clone, Copy, PartialEq)]
enum PanelShape {
    NotRun,
    Skipped,
    Detail,
}

/// What the Output section shows. A text belongs to its run: a new run streams it again.
#[derive(Clone, Copy, PartialEq)]
enum OutputShape {
    Trying,
    Waiting,
    Text { token: u32 },
    AtWork,
    Result,
}

fn is_settled(step_run: &StepRun) -> bool {
    let is_done = step_run.status == StepStatus::Done;
    let is_denied = step_run.status == StepStatus::Denied;
    is_done || is_denied
}

fn is_trying_again(status: StepStatus) -> bool {
    let has_failed = status == StepStatus::Failed;
    let is_retrying = status == StepStatus::Retrying;
    has_failed || is_retrying
}

fn is_streaming_in(run: &Run, step: &Step) -> bool {
    run.streaming_id.as_deref() == Some(step.id())
}

fn word_ms_of() -> u32 {
    WORD_MS as u32
}

/// What the run left for the step, or None when it has not run.
fn step_run_of<'a>(run: &'a Run, step: &Step) -> Option<&'a StepRun> {
    if !has_run(run) {
        return None;
    }
    run.steps.get(step.id())
}

fn panel_shape_of(run: &Run, step: &Step) -> PanelShape {
    let Some(step_run) = step_run_of(run, step) else {
        return PanelShape::NotRun;
    };
    if step_run.status == StepStatus::Skipped {
        return PanelShape::Skipped;
    }
    PanelShape::Detail
}

/// What the step gave. An agent that writes prose shows its text, word by word while it
/// streams. Any other step shows its result once it has one.
fn output_shape_of(
    step: &Step,
    run: &Run,
    step_run: &StepRun,
    exchange: &StepExchange,
) -> OutputShape {
    if is_trying_again(step_run.status) {
        return OutputShape::Trying;
    }
    if step_run.status == StepStatus::Waiting {
        return OutputShape::Waiting;
    }
    let is_streaming = is_streaming_in(run, step);
    let has_result = is_settled(step_run);
    let is_readable = is_streaming || has_result;
    let has_text = exchange.text.is_some();
    let shows_text = has_text && is_readable;
    if shows_text {
        return OutputShape::Text { token: run.token };
    }
    if !has_result {
        return OutputShape::AtWork;
    }
    OutputShape::Result
}

fn text_of(exchange: &StepExchange) -> String {
    let text = exchange.text.clone();
    text.unwrap_or_default()
}

fn kept_step_run_of(run: &Run, step: &Step, kept: &StepRun) -> StepRun {
    let found = step_run_of(run, step);
    let shown = found.unwrap_or(kept);
    shown.clone()
}

fn state_line_of(step_run: &StepRun) -> String {
    let state = state_words_of(step_run);
    capitalized(&state)
}

fn note_of(line: &'static str) -> AnyView {
    view! { <p class=NOTE>{line}</p> }.into_any()
}

fn cost_of(usd: f64) -> Option<AnyView> {
    let has_cost = usd > 0.0;
    if !has_cost {
        return None;
    }
    let cost = format_cost(usd);
    let line = view! {
        <span class="text-muted-foreground flex items-center gap-1.5 text-xs tabular-nums">
            <span class="sr-only">"Cost"</span>
            {cost}
            <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
        </span>
    };
    Some(line.into_any())
}

/// The state, cost, input and output of a step that ran. `first` is the step's run as it was
/// when the panel opened; it stays shown for the instant the step is gone and the panel not yet.
#[component]
fn RunDetail(
    step: Memo<Step>,
    run: Memo<Run>,
    first: StepRun,
    is_active: Signal<bool>,
) -> impl IntoView {
    let kept = StoredValue::new(first);
    let step_run = Memo::new(move |_| {
        let current = step.get();
        kept.with_value(|kept| run.with(|run| kept_step_run_of(run, &current, kept)))
    });
    let exchange = Memo::new(move |_| {
        let current = step.get();
        run.with(|run| exchange_of(run, &current))
    });
    let output_shape = Memo::new(move |_| {
        let current = step.get();
        let current_run = run.get();
        step_run.with(|step_run| {
            exchange.with(|exchange| output_shape_of(&current, &current_run, step_run, exchange))
        })
    });
    let state_line = move || step_run.with(state_line_of);
    let shown_run = Signal::derive(move || Some(step_run.get()));
    let cost = move || step_run.with(|step_run| cost_of(step_run.usd));
    let input = Signal::derive(move || exchange.with(|exchange| exchange.input.clone()));
    let output = move || match output_shape.get() {
        OutputShape::Trying => view! {
            <p class="text-destructive-ink text-[13px] leading-relaxed">
                "The first try failed. The step is trying once more"
            </p>
        }
        .into_any(),
        OutputShape::Waiting => note_of("It waits for your answer on the canvas"),
        OutputShape::Text { .. } => {
            let text = Signal::derive(move || exchange.with(text_of));
            let is_streaming = Signal::derive(move || {
                let current = step.get();
                run.with(|run| is_streaming_in(run, &current))
            });
            view! {
                <p class="bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-lg p-2.5 text-[13px] leading-relaxed">
                    <StreamedText
                        text=text
                        is_streaming=is_streaming
                        is_active=is_active
                        word_ms=word_ms_of()
                    />
                </p>
            }
            .into_any()
        }
        OutputShape::AtWork => note_of("Still at work"),
        OutputShape::Result => {
            let result = Signal::derive(move || exchange.with(|exchange| exchange.output.clone()));
            view! { <JsonView value=result /> }.into_any()
        }
    };
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px]">
                <StateMark step_run=shown_run />
                <span class="min-w-0 flex-1">{state_line}</span>
                {cost}
            </div>
            <section class=SECTION>
                <h3 class=SECTION_TITLE>"Input"</h3>
                <JsonView value=input />
            </section>
            <section class=SECTION>
                <h3 class=SECTION_TITLE>"Output"</h3>
                {output}
            </section>
        </div>
    }
}

/// What the step took and gave in the last test run, its state, time and cost. A text that
/// streams arrives word by word; it starts again for each new run.
#[component]
pub fn LastRunPanel(
    #[prop(into)] step: Signal<Step>,
    #[prop(into)] run: Signal<Run>,
    /// False off screen: a text that streams holds its place.
    #[prop(into)]
    is_active: Signal<bool>,
) -> impl IntoView {
    let step = Memo::new(move |_| step.get());
    let run = Memo::new(move |_| run.get());
    let shape = Memo::new(move |_| {
        let current = step.get();
        run.with(|run| panel_shape_of(run, &current))
    });
    move || match shape.get() {
        PanelShape::NotRun => note_of(NOT_RUN),
        PanelShape::Skipped => note_of("Skipped in the last run: the run did not come this way"),
        PanelShape::Detail => {
            let current = step.get_untracked();
            let first = run.with_untracked(|run| step_run_of(run, &current).cloned());
            let Some(first) = first else {
                return note_of(NOT_RUN);
            };
            view! { <RunDetail step=step run=run first=first is_active=is_active /> }.into_any()
        }
    }
}
