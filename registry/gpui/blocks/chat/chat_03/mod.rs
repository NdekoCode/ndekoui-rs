pub mod data;
pub mod presence;
pub mod reply_sources;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{FeatherIcon, RotateCcwIcon};
use ndekoui_gpui::json::JsonObject;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_loader::TextLoader;
use crate::components::ui::chat_message::{
    Message, MessageAvatar, MessageContent, MessageGlyph, MessageVariant,
};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chat_reasoning::{Reasoning, ReasoningContent, ReasoningTrigger};
use crate::components::ui::chat_response_stream::{
    ResponseStreamSegments, StreamMode, StreamSegment, TextStreamOptions, use_text_stream,
};
use crate::components::ui::chat_tool::{Tool, ToolPart, ToolState};

use self::data::{
    ANSWER, ASKER, FINISHED_STEP, QUESTION, REASONING, REASONING_WORD_MS, RUN_SCHEDULE, RunStep,
    THOUGHT_LABEL, ToolCall, tool_calls,
};
use self::presence::row_presence_of;
use self::reply_sources::ReplySources;

fn tool_state_of(tool: &ToolCall, step: RunStep) -> ToolState {
    let is_done = step >= tool.done_at;
    if is_done {
        return ToolState::OutputAvailable;
    }
    ToolState::InputAvailable
}

fn output_of(tool: &ToolCall, state: ToolState) -> Option<JsonObject> {
    let is_done = state == ToolState::OutputAvailable;
    if is_done {
        return Some(tool.output.clone());
    }
    None
}

fn tool_part_of(tool: &ToolCall, step: RunStep) -> ToolPart {
    let state = tool_state_of(tool, step);
    ToolPart {
        r#type: tool.r#type.to_string(),
        state,
        input: Some(tool.input.clone()),
        output: output_of(tool, state),
        tool_call_id: Some(tool.tool_call_id.to_string()),
        error_text: None,
    }
}

fn has_appeared(tool: &ToolCall, step: RunStep) -> bool {
    step >= tool.appears_at
}

fn visible_tools_of(step: RunStep) -> Vec<ToolCall> {
    let tools = tool_calls().into_iter();
    tools.filter(|tool| has_appeared(tool, step)).collect()
}

struct ReasoningBody {
    key: Key,
    is_running: bool,
    segments: Vec<StreamSegment>,
}

component!(ReasoningBody);

impl ReasoningBody {
    #[track_caller]
    pub fn new(segments: Vec<StreamSegment>) -> Self {
        Self {
            key: Key::here(),
            is_running: false,
            segments,
        }
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }
}

impl RenderOnce for ReasoningBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_running,
            segments,
            ..
        } = self;

        if is_running {
            return ResponseStreamSegments::new()
                .segments(segments)
                .into_any_element();
        }
        REASONING.into_any_element()
    }
}

struct ToolRow {
    key: Key,
    tool: ToolCall,
    presence: PresenceRow,
    motion: PresenceMotion,
    step: RunStep,
}

component!(ToolRow);

impl ToolRow {
    #[track_caller]
    pub fn new(tool: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            tool,
            presence,
            motion,
            step: 0,
        }
    }

    pub fn step(mut self, step: RunStep) -> Self {
        self.step = step;
        self
    }
}

impl RenderOnce for ToolRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tool,
            presence,
            motion,
            step,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let shown = use_hook(window, cx, || CopyValue::new(tool_part_of(&tool, step)));
        let is_leaving = !has_appeared(&tool, step);
        if !is_leaving {
            let current = tool_part_of(&tool, step);
            shown.set(current);
        }
        let tool_part = shown.cloned();
        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(Look::new().pb_2())
                    .child(Tool::new().tool_part(tool_part)),
            )
            .carried(presence)
    }
}

pub struct Chat03 {
    key: Key,
}

component!(Chat03);
ndekoui_gpui::default_new!(Chat03);

#[allow(dead_code)]
impl Chat03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chat03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || FINISHED_STEP);
        let reasoning_source = use_signal(window, cx, String::new);
        let timers = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let current_step = step();
        let is_running = current_step < FINISHED_STEP;
        let is_finished = !is_running;
        let visible_tools = visible_tools_of(current_step);
        let text_source = reasoning_source();
        let reasoning_stream = use_text_stream(
            window,
            cx,
            TextStreamOptions {
                mode: StreamMode::Fade,
                segment_delay: Some(REASONING_WORD_MS),
                ..TextStreamOptions::new(text_source)
            },
        );
        let stream_to_run = reasoning_stream.clone();
        let run_again = {
            let is_running = is_running.clone();
            move |_: ClickEvent| {
                if is_running {
                    return;
                }
                step.set(0);
                reasoning_source.set(REASONING.to_string());
                stream_to_run.start_streaming();
                for entry in RUN_SCHEDULE {
                    let next = entry.step;
                    let at_step = step;
                    let move_on = move || at_step.set(next);
                    timers.schedule(move_on, entry.at_ms);
                }
            }
        };
        let thinking_key = is_running.to_string();
        let tool_list = use_presence_list(
            window,
            cx,
            &visible_tools,
            |tool: &ToolCall| tool.id,
            PresenceMode::Sync,
        );
        let tool_rows = tool_list.rows();
        let answer_presence = use_presence(window, cx, is_finished, row_motion);
        let segments = reasoning_stream.segments.clone();

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full()
                    .px_4()
                    .py_8()
                    .sm(|look| look.px_6().py_10()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_6(),
                    )
                    .child(
                        Message::new()
                            .look(Look::new().justify_end())
                            .child(
                                MessageContent::new()
                                    .look(
                                        Look::new()
                                            .max_w(relative(0.85))
                                            .sm(|look| look.max_w_3_4()),
                                    )
                                    .text(QUESTION),
                            )
                            .child(
                                MessageAvatar::new()
                                    .look(Look::new().hidden().sm(|look| look.flex()))
                                    .alt(ASKER.name),
                            ),
                    )
                    .child(
                        Message::new()
                            .child(MessageGlyph::new().child(FeatherIcon::new()))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .gap_y_3()
                                            .pt_1p5(),
                                    )
                                    .child(
                                        Reasoning::new()
                                            .is_streaming(is_running)
                                            .child(ReasoningTrigger::new().child(
                                                Swap::new().swap_key(thinking_key).content({
                                                    let is_running = is_running.clone();
                                                    move || {
                                                        Roots::new()
                                                            .when(is_running, |parent| {
                                                                parent.child(
                                                                    TextLoader::new()
                                                                        .text("Thinking"),
                                                                )
                                                            })
                                                            .when(is_finished, |parent| {
                                                                parent.child(THOUGHT_LABEL)
                                                            })
                                                    }
                                                }),
                                            ))
                                            .child(ReasoningContent::new().child(
                                                ReasoningBody::new(segments).is_running(is_running),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col())
                                            .role(Role::List)
                                            .aria_label("Tool calls")
                                            .children(tool_rows.into_iter().map(|row| {
                                                ToolRow::new(row.item, row.presence, row_motion)
                                                    .key(row.key)
                                                    .step(current_step)
                                            })),
                                    )
                                    .when(answer_presence.is_mounted(), |parent| {
                                        parent.child(
                                            div()
                                                .look(cn([
                                                    Look::new().mx_neg_1().overflow_hidden().px_1(),
                                                    answer_presence.look(),
                                                ]))
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .flex_col()
                                                                .gap_y_4()
                                                                .pb_1(),
                                                        )
                                                        .child(
                                                            MessageContent::new()
                                                                .markdown(true)
                                                                .variant(MessageVariant::Plain)
                                                                .text(ANSWER),
                                                        )
                                                        .child(ReplySources::new())
                                                        .child(
                                                            Button::new()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .w_fit()
                                                                        .ml_neg_2(),
                                                                )
                                                                .r#type("button")
                                                                .variant(ButtonVariant::Ghost)
                                                                .size(ButtonSize::Sm)
                                                                .on_click(run_again)
                                                                .child(RotateCcwIcon::new())
                                                                .child("Run again"),
                                                        ),
                                                )
                                                .carried(answer_presence),
                                        )
                                    }),
                            ),
                    ),
            )
    }
}
