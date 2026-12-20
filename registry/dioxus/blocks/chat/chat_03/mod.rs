pub mod data;
pub mod presence;
pub mod reply_sources;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FeatherIcon, RotateCcwIcon};
use ndekoui_dioxus::json::JsonObject;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// The reasoning: its words streaming in during a run, the whole text
/// once it is done.
#[component]
fn ReasoningBody(is_running: bool, segments: Vec<StreamSegment>) -> Element {
    if is_running {
        return rsx! {
            ResponseStreamSegments { segments }
        };
    }
    rsx! { "{REASONING}" }
}

/// One tool call, opening its height as it comes and closing it as it goes.
/// A row that leaves keeps what it last showed, as React keeps a leaving
/// child's last render.
#[component]
fn ToolRow(
    tool: ToolCall,
    presence: PresenceRow,
    motion: PresenceMotion,
    step: RunStep,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let mut shown = use_hook(|| CopyValue::new(tool_part_of(&tool, step)));
    let is_leaving = !has_appeared(&tool, step);
    if !is_leaving {
        let current = tool_part_of(&tool, step);
        shown.set(current);
    }
    let tool_part = shown.cloned();
    rsx! {
        li {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "pb-2",
                Tool { tool_part }
            }
        }
    }
}

/// A reply that thinks, calls its tools one by one, then answers with its
/// sources, and can run again.
#[component]
pub fn Chat03() -> Element {
    let mut step = use_signal(|| FINISHED_STEP);
    let mut reasoning_source = use_signal(String::new);
    let timers = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let current_step = step();
    let is_running = current_step < FINISHED_STEP;
    let is_finished = !is_running;
    let visible_tools = visible_tools_of(current_step);
    let text_source = reasoning_source();
    let reasoning_stream = use_text_stream(TextStreamOptions {
        mode: StreamMode::Fade,
        segment_delay: Some(REASONING_WORD_MS),
        ..TextStreamOptions::new(text_source)
    });
    let stream_to_run = reasoning_stream.clone();
    let run_again = move |_: MouseEvent| {
        if is_running {
            return;
        }
        step.set(0);
        reasoning_source.set(REASONING.to_string());
        stream_to_run.start_streaming();
        for entry in RUN_SCHEDULE {
            let next = entry.step;
            let mut at_step = step;
            let move_on = move || at_step.set(next);
            timers.schedule(move_on, entry.at_ms);
        }
    };
    let thinking_key = is_running.to_string();
    let tool_list = use_presence_list(
        &visible_tools,
        |tool: &ToolCall| tool.id,
        PresenceMode::Sync,
    );
    let tool_rows = tool_list.rows();
    let answer_presence = use_presence(is_finished, row_motion);
    let segments = reasoning_stream.segments.clone();

    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full px-4 py-8 sm:px-6 sm:py-10",
            div { class: "mx-auto flex max-w-2xl flex-col gap-6",
                Message { class: "justify-end",
                    MessageContent { class: "max-w-[85%] sm:max-w-[75%]", text: QUESTION }
                    MessageAvatar { alt: ASKER.name, class: "hidden sm:inline-flex" }
                }

                Message {
                    MessageGlyph { FeatherIcon {} }
                    div { class: "min-w-0 flex-1 space-y-3 pt-1.5",
                        Reasoning { is_streaming: is_running,
                            ReasoningTrigger {
                                Swap { swap_key: thinking_key,
                                    if is_running {
                                        TextLoader { text: "Thinking" }
                                    }
                                    if is_finished {
                                        "{THOUGHT_LABEL}"
                                    }
                                }
                            }
                            ReasoningContent {
                                ReasoningBody { is_running, segments }
                            }
                        }

                        ul { aria_label: "Tool calls", class: "flex flex-col",
                            for row in tool_rows {
                                ToolRow {
                                    key: "{row.key}",
                                    tool: row.item,
                                    presence: row.presence,
                                    motion: row_motion,
                                    step: current_step,
                                }
                            }
                        }

                        if answer_presence.is_mounted() {
                            div {
                                class: "-mx-1 overflow-hidden px-1",
                                style: answer_presence.style(),
                                "data-ndekoui-presence": answer_presence.mark(),
                                onmounted: move |event| answer_presence.on_mounted(event),
                                div { class: "space-y-4 pb-1",
                                    MessageContent {
                                        markdown: true,
                                        variant: MessageVariant::Plain,
                                        text: ANSWER,
                                    }
                                    ReplySources {}
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: run_again,
                                        class: "text-muted-foreground -ms-2",
                                        RotateCcwIcon {}
                                        "Run again"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
