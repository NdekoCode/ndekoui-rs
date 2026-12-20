use dioxus::prelude::*;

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

/// The text of the step, once it streams or has its result.
fn readable_text_of(text: Option<String>, is_readable: bool) -> Option<String> {
    if !is_readable {
        return None;
    }
    text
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

fn note_of(line: &'static str) -> Element {
    rsx! {
        p { class: NOTE, "{line}" }
    }
}

/// What the step gave. An agent that writes prose shows its text, word by word while it
/// streams. Any other step shows its result once it has one.
fn step_output_of(
    step: &Step,
    run: &Run,
    step_run: &StepRun,
    exchange: StepExchange,
    is_active: bool,
) -> Element {
    let is_streaming = run.streaming_id.as_deref() == Some(step.id());
    let has_result = is_settled(step_run);
    let is_readable = is_streaming || has_result;
    if is_trying_again(step_run.status) {
        return rsx! {
            p { class: "text-destructive-ink text-[13px] leading-relaxed",
                "The first try failed. The step is trying once more"
            }
        };
    }
    if step_run.status == StepStatus::Waiting {
        return note_of("It waits for your answer on the canvas");
    }
    if let Some(text) = readable_text_of(exchange.text, is_readable) {
        // A keyed list of one text: a new run mounts a new stream, as React does with `key`.
        let streams = std::iter::once(run.token);
        let word_ms = word_ms_of();
        return rsx! {
            p { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-lg p-2.5 text-[13px] leading-relaxed",
                for token in streams {
                    StreamedText {
                        key: "{token}",
                        text: text.clone(),
                        is_streaming,
                        is_active,
                        word_ms,
                    }
                }
            }
        };
    }
    if !has_result {
        return note_of("Still at work");
    }
    rsx! {
        JsonView { value: exchange.output }
    }
}

/// What the step took and gave in the last test run, its state, time and cost. A text that
/// streams arrives word by word; it starts again for each new run.
#[component]
pub fn LastRunPanel(
    step: Step,
    run: Run,
    /// False off screen: a text that streams holds its place.
    is_active: bool,
) -> Element {
    let Some(step_run) = step_run_of(&run, &step) else {
        return note_of(NOT_RUN);
    };
    if step_run.status == StepStatus::Skipped {
        return note_of("Skipped in the last run: the run did not come this way");
    }
    let step_run = step_run.clone();
    let exchange = exchange_of(&run, &step);
    let input = exchange.input.clone();
    let has_cost = step_run.usd > 0.0;
    let cost = format_cost(step_run.usd);
    let state = state_words_of(&step_run);
    let state_line = capitalized(&state);
    let output = step_output_of(&step, &run, &step_run, exchange, is_active);
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px]",
                StateMark { step_run }
                span { class: "min-w-0 flex-1", "{state_line}" }
                if has_cost {
                    span { class: "text-muted-foreground flex items-center gap-1.5 text-xs tabular-nums",
                        span { class: "sr-only", "Cost" }
                        "{cost}"
                        Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                    }
                }
            }
            section { class: SECTION,
                h3 { class: SECTION_TITLE, "Input" }
                JsonView { value: input }
            }
            section { class: SECTION,
                h3 { class: SECTION_TITLE, "Output" }
                {output}
            }
        }
    }
}
