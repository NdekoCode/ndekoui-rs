pub mod data;
pub mod presence;
pub mod reply_sources;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FeatherIcon, RotateCcwIcon};
use ndekoui_leptos::json::JsonObject;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_loader::TextLoader;
use crate::components::ui::chat_message::{
    Message, MessageAvatar, MessageContent, MessageGlyph, MessageVariant,
};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chat_reasoning::{Reasoning, ReasoningContent, ReasoningTrigger};
use crate::components::ui::chat_response_stream::{
    ResponseStreamSegments, StreamMode, StreamSegment, TextSource, TextStreamOptions,
    use_text_stream,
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

/// The call as its row shows it. A row that leaves keeps what it last
/// showed, as React keeps a leaving child's last render.
fn shown_part_of(tool: &ToolCall, step: RunStep, previous: Option<&ToolPart>) -> ToolPart {
    let Some(previous) = previous else {
        return tool_part_of(tool, step);
    };
    let is_leaving = !has_appeared(tool, step);
    if is_leaving {
        return previous.clone();
    }
    tool_part_of(tool, step)
}

/// The reasoning: its words streaming in during a run, the whole text
/// once it is done.
#[component]
fn ReasoningBody(
    #[prop(into)] is_running: Signal<bool>,
    segments: Signal<Vec<StreamSegment>>,
) -> impl IntoView {
    move || {
        if is_running.get() {
            return view! { <ResponseStreamSegments segments=segments /> }.into_any();
        }
        view! { {REASONING} }.into_any()
    }
}

/// One tool call, opening its height as it comes and closing it as it goes.
#[component]
fn ToolRow(
    tool: ToolCall,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    #[prop(into)] step: Signal<RunStep>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let tool_part = Memo::new(move |previous: Option<&ToolPart>| {
        let current = step.get();
        shown_part_of(&tool, current, previous)
    });
    view! {
        <li
            class="-mx-1 overflow-hidden px-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="pb-2">
                <Tool tool_part=tool_part />
            </div>
        </li>
    }
}

/// A reply that thinks, calls its tools one by one, then answers with its
/// sources, and can run again.
#[component]
pub fn Chat03() -> impl IntoView {
    let step = RwSignal::new(FINISHED_STEP);
    let reasoning_source = RwSignal::new(String::new());
    let timers = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_running = Signal::derive(move || step.get() < FINISHED_STEP);
    let is_finished = Signal::derive(move || !is_running.get());
    let visible_tools = Signal::derive(move || visible_tools_of(step.get()));
    let text_source = Signal::derive(move || TextSource::Text(reasoning_source.get()));
    let reasoning_stream = use_text_stream(TextStreamOptions {
        mode: Signal::stored(StreamMode::Fade),
        segment_delay: Signal::stored(Some(REASONING_WORD_MS)),
        ..TextStreamOptions::new(text_source)
    });

    let run_again = move |_: ev::MouseEvent| {
        if is_running.get_untracked() {
            return;
        }
        step.set(0);
        reasoning_source.set(REASONING.to_string());
        reasoning_stream.start_streaming();
        for entry in RUN_SCHEDULE {
            let next = entry.step;
            let move_on = move || step.set(next);
            timers.schedule(move_on, entry.at_ms);
        }
    };
    let thinking_key = Signal::derive(move || is_running.get().to_string());
    let tool_rows = use_presence_list(visible_tools, |tool: &ToolCall| tool.id, PresenceMode::Sync);
    let answer_presence = use_presence(is_finished, row_motion);
    let segments = reasoning_stream.segments;

    view! {
        <div class="bg-background text-foreground min-h-dvh w-full px-4 py-8 sm:px-6 sm:py-10">
            <div class="mx-auto flex max-w-2xl flex-col gap-6">
                <Message class="justify-end">
                    <MessageContent class="max-w-[85%] sm:max-w-[75%]" text=QUESTION />
                    <MessageAvatar alt=ASKER.name class="hidden sm:inline-flex" />
                </Message>

                <Message>
                    <MessageGlyph>
                        <FeatherIcon />
                    </MessageGlyph>
                    <div class="min-w-0 flex-1 space-y-3 pt-1.5">
                        <Reasoning is_streaming=is_running>
                            <ReasoningTrigger>
                                <Swap swap_key=thinking_key>
                                    {move || {
                                        is_running.get().then(|| view! { <TextLoader text="Thinking" /> })
                                    }}
                                    {move || is_finished.get().then_some(THOUGHT_LABEL)}
                                </Swap>
                            </ReasoningTrigger>
                            <ReasoningContent>
                                <ReasoningBody is_running=is_running segments=segments />
                            </ReasoningContent>
                        </Reasoning>

                        <ul aria-label="Tool calls" class="flex flex-col">
                            <For each=move || tool_rows.rows() key=|row| row.key let:row>
                                <ToolRow
                                    tool=row.item
                                    presence=row.presence
                                    motion=row_motion
                                    step=step
                                />
                            </For>
                        </ul>

                        <Show when=move || answer_presence.is_mounted()>
                            <div
                                class="-mx-1 overflow-hidden px-1"
                                style=move || answer_presence.style()
                                node_ref=answer_presence.node()
                            >
                                <div class="space-y-4 pb-1">
                                    <MessageContent
                                        markdown=true
                                        variant=MessageVariant::Plain
                                        text=ANSWER
                                    />
                                    <ReplySources />
                                    <Button
                                        r#type="button"
                                        variant=ButtonVariant::Ghost
                                        size=ButtonSize::Sm
                                        on_click=run_again
                                        class="text-muted-foreground -ms-2"
                                    >
                                        <RotateCcwIcon />
                                        "Run again"
                                    </Button>
                                </div>
                            </div>
                        </Show>
                    </div>
                </Message>
            </div>
        </div>
    }
}
