use dioxus::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::approval_card::ApprovalCard;
use super::cited_answer::CitedAnswer;
use super::data::{
    ASSISTANT_NAME, ASSISTANT_SERIES, ChatLine, FOLLOW_UP_REPLY, LIVE_ID, LIVE_SUGGESTIONS, NEW_ID,
    NEW_SUGGESTIONS, Speaker, chat_of,
};
use super::session::{ChatState, Decision, RequestView, Stage, request_view_of, shows_answer_of};
use super::thinking_block::ThinkingBlock;
use super::work_line::WorkLine;

const SUGGESTION: &str = "bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/25 w-full cursor-pointer rounded-lg px-3 py-2 text-start text-[13px] transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-[0.97]";

fn is_stopped_mid_answer(state: &ChatState) -> bool {
    let is_stopped = state.stage == Stage::Stopped;
    let was_answering = state.stopped_from == Some(Stage::Answering);
    is_stopped && was_answering
}

/// The assistant's tile.
#[component]
fn AssistantTile() -> Element {
    let color = series_color_of(ASSISTANT_SERIES);
    rsx! {
        MeshTile { seed: ASSISTANT_NAME, color, size: MeshTileSize::Lg }
    }
}

/// What the person wrote, on the end side.
#[component]
fn PersonBubble(#[props(into)] text: String) -> Element {
    rsx! {
        p { class: "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed",
            "{text}"
        }
    }
}

/// A line the assistant wrote, beside its tile.
#[component]
fn AssistantLine(text: &'static str) -> Element {
    rsx! {
        div { class: "flex items-start gap-2.5",
            AssistantTile {}
            p { class: "min-w-0 flex-1 pt-1 text-sm leading-relaxed", "{text}" }
        }
    }
}

/// A message sent outside the scripted run, and the reply that says so.
#[component]
fn CannedReply(text: String) -> Element {
    rsx! {
        PersonBubble { text }
        div { class: "flex items-start gap-2.5",
            AssistantTile {}
            p { class: "text-muted-foreground min-w-0 flex-1 pt-1 text-sm leading-relaxed",
                "{FOLLOW_UP_REPLY}"
            }
        }
    }
}

fn line_of(line: &ChatLine) -> Element {
    if line.from == Speaker::Person {
        return rsx! {
            PersonBubble { text: line.text }
        };
    }
    rsx! {
        AssistantLine { text: line.text }
    }
}

/// A chat with nothing in it yet, with questions to start from.
#[component]
fn EmptyChat(
    suggestions: &'static [&'static str],
    on_suggest: EventHandler<&'static str>,
) -> Element {
    rsx! {
        div { class: "m-auto flex w-full max-w-md flex-col items-center gap-5 py-6 text-center",
            div { class: "flex flex-col items-center gap-1.5",
                h2 { class: "text-base font-semibold text-balance", "Ask about your shipments" }
                p { class: "text-muted-foreground max-w-xs text-[13px] leading-relaxed text-balance",
                    "The plan, every tool call and the cost of the run show in the details while the answer is written."
                }
            }
            ul {
                aria_label: "Suggested questions",
                class: "flex w-full flex-col gap-1.5",
                for text in suggestions.iter().copied() {
                    li { key: "{text}", class: "flex",
                        button {
                            r#type: "button",
                            onclick: move |_| on_suggest.call(text),
                            class: SUGGESTION,
                            "{text}"
                        }
                    }
                }
            }
        }
    }
}

/// The chat that holds the run: the question, then the assistant's
/// thought, its work, its request and its answer.
#[component]
fn LiveChat(
    state: ChatState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
    can_show_details: bool,
    on_show_details: EventHandler<()>,
    on_suggest: EventHandler<&'static str>,
) -> Element {
    let Some(question) = state.question.clone() else {
        return rsx! {
            EmptyChat { suggestions: LIVE_SUGGESTIONS, on_suggest }
        };
    };
    let stage = state.stage;
    let request_view = request_view_of(&state);
    let shows_request = request_view != RequestView::None;
    let shows_plan = !state.plan.is_empty();
    let shows_answer = shows_answer_of(&state);
    let is_answering = stage == Stage::Answering;
    let is_streaming = is_answering || is_stopped_mid_answer(&state);
    let is_running = is_answering && is_active;
    rsx! {
        PersonBubble { text: question }
        div { class: "flex items-start gap-2.5",
            AssistantTile {}
            div { class: "flex min-w-0 flex-1 flex-col gap-3 pt-1",
                span { class: "sr-only", "{ASSISTANT_NAME}" }
                ThinkingBlock {
                    stage,
                    is_active,
                    started_at: state.started_at,
                    thought_ended_at: state.thought_ended_at,
                }
                if shows_plan {
                    WorkLine {
                        plan: state.plan.clone(),
                        stage,
                        started_at: state.started_at,
                        ended_at: state.ended_at,
                        can_show_details,
                        on_show_details,
                    }
                }
                if shows_request {
                    ApprovalCard { view: request_view, pressed, on_decide }
                }
                if shows_answer {
                    CitedAnswer {
                        is_streaming,
                        is_running,
                        demo_lit_source: state.demo_lit_source,
                    }
                }
            }
        }
        for (index, text) in state.follow_ups.iter().enumerate() {
            CannedReply { key: "{index}", text: text.clone() }
        }
    }
}

/// The conversation of the open chat, following its last line while the
/// person has not scrolled away.
#[component]
pub fn Thread(
    state: ChatState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
    can_show_details: bool,
    on_show_details: EventHandler<()>,
    on_suggest: EventHandler<&'static str>,
) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let active_id = state.active_id;
    let is_live = active_id == LIVE_ID;
    let is_new = active_id == NEW_ID;
    let is_writable = is_live || is_new;
    let is_past = !is_writable;
    let has_new_lines = !state.new_lines.is_empty();
    let shows_new_empty = is_new && !has_new_lines;
    let new_lines = state.new_lines.clone();
    let past_lines = chat_of(active_id).lines;
    rsx! {
        div {
            onmounted: move |event| follow.on_mounted(event),
            onscroll: move |event| follow.update_pinned(event),
            class: "min-h-0 flex-1 overflow-y-auto",
            div {
                onresize: move |_| follow.follow(),
                class: "mx-auto flex min-h-full w-full max-w-2xl flex-col gap-5 px-4 py-5",
                if is_live {
                    LiveChat {
                        state,
                        pressed,
                        is_active,
                        on_decide,
                        can_show_details,
                        on_show_details,
                        on_suggest,
                    }
                }
                if shows_new_empty {
                    EmptyChat { suggestions: NEW_SUGGESTIONS, on_suggest }
                }
                if is_new {
                    for (index, text) in new_lines.into_iter().enumerate() {
                        CannedReply { key: "{index}", text }
                    }
                }
                if is_past {
                    for line in past_lines {
                        {line_of(line)}
                    }
                }
            }
        }
    }
}
