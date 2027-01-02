use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::format_cost;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::json_view::JsonView;
use crate::components::ui::streamed_text::StreamedText;

use super::capitalized::capitalized;
use super::model::Step;
use super::run::{Run, StepExchange, StepRun, StepStatus, WORD_MS, exchange_of, has_run};
use super::state_mark::{StateMark, state_words_of};

fn note_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
        .line_height(relative(1.625))
}

const NOT_RUN: &str = "This step has not run yet. Test run sends a sample email through the flow";

fn section_look() -> Look {
    Look::new().flex().flex_col().gap_1p5()
}

fn section_title_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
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

fn readable_text_of(text: Option<String>, is_readable: bool) -> Option<String> {
    if !is_readable {
        return None;
    }
    text
}

fn word_ms_of() -> u32 {
    WORD_MS as u32
}

fn step_run_of<'a>(run: &'a Run, step: &Step) -> Option<&'a StepRun> {
    if !has_run(run) {
        return None;
    }
    run.steps.get(step.id())
}

fn note_of(line: &'static str) -> AnyElement {
    div().look(note_look()).child(line).into_any_element()
}

fn step_output_of(
    step: &Step,
    run: &Run,
    step_run: &StepRun,
    exchange: StepExchange,
    is_active: bool,
) -> AnyElement {
    let is_streaming = run.streaming_id.as_deref() == Some(step.id());
    let has_result = is_settled(step_run);
    let is_readable = is_streaming || has_result;
    if is_trying_again(step_run.status) {
        return div()
            .look(
                Look::new()
                    .text_color(theme().destructive_ink)
                    .text_size(px(13.0))
                    .line_height(relative(1.625)),
            )
            .child("The first try failed. The step is trying once more")
            .into_any_element();
    }
    if step_run.status == StepStatus::Waiting {
        return note_of("It waits for your answer on the canvas");
    }
    if let Some(text) = readable_text_of(exchange.text, is_readable) {
        let streams = std::iter::once(run.token);
        let word_ms = word_ms_of();
        return div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .rounded(theme().radius_lg)
                    .p_2p5()
                    .text_size(px(13.0))
                    .line_height(relative(1.625))
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .children(streams.map(|token| {
                StreamedText::new()
                    .key(token.to_string())
                    .text(text.clone())
                    .is_streaming(is_streaming)
                    .is_active(is_active)
                    .word_ms(word_ms)
            }))
            .into_any_element();
    }
    if !has_result {
        return note_of("Still at work");
    }
    JsonView::new().value(exchange.output).into_any_element()
}

pub struct LastRunPanel {
    key: Key,
    step: Step,
    run: Run,
    is_active: bool,
}

component!(LastRunPanel);

#[allow(dead_code)]
impl LastRunPanel {
    #[track_caller]
    pub fn new(step: Step, run: Run) -> Self {
        Self {
            key: Key::here(),
            step,
            run,
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for LastRunPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            run,
            is_active,
            ..
        } = self;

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
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_2()
                            .gap_y_1()
                            .text_size(px(13.0)),
                    )
                    .child(StateMark::new().step_run(step_run))
                    .child(div().look(Look::new().min_w_0().flex_1()).child(state_line))
                    .when(has_cost, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(div().look(Look::new().sr_only()).child("Cost"))
                                .child(cost)
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Illustrative"),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .look(section_look())
                    .child(div().look(section_title_look()).child("Input"))
                    .child(JsonView::new().value(input)),
            )
            .child(
                div()
                    .look(section_look())
                    .child(div().look(section_title_look()).child("Output"))
                    .child(output),
            )
            .into_any_element()
    }
}
