use leptos::prelude::*;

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

fn numbered(texts: &[String]) -> Vec<(usize, String)> {
    let numbered = texts.iter().cloned().enumerate();
    numbered.collect()
}

fn is_stopped_mid_answer(state: &ChatState) -> bool {
    let is_stopped = state.stage == Stage::Stopped;
    let was_answering = state.stopped_from == Some(Stage::Answering);
    is_stopped && was_answering
}

/// The assistant's tile.
#[component]
fn AssistantTile() -> impl IntoView {
    let color = series_color_of(ASSISTANT_SERIES);
    view! { <MeshTile seed=ASSISTANT_NAME color=color size=MeshTileSize::Lg /> }
}

/// What the person wrote, on the end side.
#[component]
fn PersonBubble(#[prop(into)] text: Signal<String>) -> impl IntoView {
    view! {
        <p class="bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed">
            {move || text.get()}
        </p>
    }
}

/// A line the assistant wrote, beside its tile.
#[component]
fn AssistantLine(text: &'static str) -> impl IntoView {
    view! {
        <div class="flex items-start gap-2.5">
            <AssistantTile />
            <p class="min-w-0 flex-1 pt-1 text-sm leading-relaxed">{text}</p>
        </div>
    }
}

/// A message sent outside the scripted run, and the reply that says so.
#[component]
fn CannedReply(text: String) -> impl IntoView {
    view! {
        <PersonBubble text=text />
        <div class="flex items-start gap-2.5">
            <AssistantTile />
            <p class="text-muted-foreground min-w-0 flex-1 pt-1 text-sm leading-relaxed">
                {FOLLOW_UP_REPLY}
            </p>
        </div>
    }
}

fn line_view(line: &ChatLine) -> AnyView {
    if line.from == Speaker::Person {
        return view! { <PersonBubble text=line.text /> }.into_any();
    }
    view! { <AssistantLine text=line.text /> }.into_any()
}

/// A chat with nothing in it yet, with questions to start from.
#[component]
fn EmptyChat(
    suggestions: &'static [&'static str],
    on_suggest: Callback<&'static str>,
) -> impl IntoView {
    let items = suggestions
        .iter()
        .map(|text| {
            let text = *text;
            view! {
                <li class="flex">
                    <button type="button" on:click=move |_| on_suggest.run(text) class=SUGGESTION>
                        {text}
                    </button>
                </li>
            }
        })
        .collect_view();
    view! {
        <div class="m-auto flex w-full max-w-md flex-col items-center gap-5 py-6 text-center">
            <div class="flex flex-col items-center gap-1.5">
                <h2 class="text-base font-semibold text-balance">"Ask about your shipments"</h2>
                <p class="text-muted-foreground max-w-xs text-[13px] leading-relaxed text-balance">
                    "The plan, every tool call and the cost of the run show in the details while the answer is written."
                </p>
            </div>
            <ul aria-label="Suggested questions" class="flex w-full flex-col gap-1.5">
                {items}
            </ul>
        </div>
    }
}

/// The chat that holds the run: the question, then the assistant's
/// thought, its work, its request and its answer.
#[component]
fn LiveChat(
    state: Signal<ChatState>,
    pressed: Signal<Option<&'static str>>,
    is_active: Signal<bool>,
    on_decide: Callback<Decision>,
    can_show_details: Signal<bool>,
    on_show_details: Callback<()>,
    on_suggest: Callback<&'static str>,
) -> impl IntoView {
    let stage = Memo::new(move |_| state.with(|state| state.stage));
    let question = Memo::new(move |_| state.with(|state| state.question.clone()));
    let plan = Memo::new(move |_| state.with(|state| state.plan.clone()));
    let started_at = Memo::new(move |_| state.with(|state| state.started_at));
    let thought_ended_at = Memo::new(move |_| state.with(|state| state.thought_ended_at));
    let ended_at = Memo::new(move |_| state.with(|state| state.ended_at));
    let demo_lit_source = Memo::new(move |_| state.with(|state| state.demo_lit_source));
    let follow_ups = Memo::new(move |_| state.with(|state| numbered(&state.follow_ups)));
    let request_view = Memo::new(move |_| state.with(request_view_of));
    let shows_answer = Memo::new(move |_| state.with(shows_answer_of));
    let shows_plan = move || plan.with(|plan| !plan.is_empty());
    let shows_request = move || request_view.get() != RequestView::None;
    let is_answering = Signal::derive(move || stage.get() == Stage::Answering);
    let is_streaming = Signal::derive(move || {
        let is_stopped_mid = state.with(is_stopped_mid_answer);
        is_answering.get() || is_stopped_mid
    });
    let is_running = Signal::derive(move || is_answering.get() && is_active.get());
    let has_question = move || question.with(Option::is_some);
    let question_text = Signal::derive(move || question.get().unwrap_or_default());
    let empty = move || {
        view! { <EmptyChat suggestions=LIVE_SUGGESTIONS on_suggest=on_suggest /> }
    };
    view! {
        <Show when=has_question fallback=empty>
            <PersonBubble text=question_text />
            <div class="flex items-start gap-2.5">
                <AssistantTile />
                <div class="flex min-w-0 flex-1 flex-col gap-3 pt-1">
                    <span class="sr-only">{ASSISTANT_NAME}</span>
                    <ThinkingBlock
                        stage=stage
                        is_active=is_active
                        started_at=started_at
                        thought_ended_at=thought_ended_at
                    />
                    <Show when=shows_plan>
                        <WorkLine
                            plan=plan
                            stage=stage
                            started_at=started_at
                            ended_at=ended_at
                            can_show_details=can_show_details
                            on_show_details=on_show_details
                        />
                    </Show>
                    <Show when=shows_request>
                        <ApprovalCard view=request_view pressed=pressed on_decide=on_decide />
                    </Show>
                    <Show when=move || shows_answer.get()>
                        <CitedAnswer
                            is_streaming=is_streaming
                            is_running=is_running
                            demo_lit_source=demo_lit_source
                        />
                    </Show>
                </div>
            </div>
            <For each=move || follow_ups.get() key=|entry| entry.0 let:entry>
                <CannedReply text=entry.1 />
            </For>
        </Show>
    }
}

/// The conversation of the open chat, following its last line while the
/// person has not scrolled away.
#[component]
pub fn Thread(
    state: Signal<ChatState>,
    pressed: Signal<Option<&'static str>>,
    is_active: Signal<bool>,
    on_decide: Callback<Decision>,
    can_show_details: Signal<bool>,
    on_show_details: Callback<()>,
    on_suggest: Callback<&'static str>,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let active_id = Memo::new(move |_| state.with(|state| state.active_id));
    let new_lines = Memo::new(move |_| state.with(|state| numbered(&state.new_lines)));
    let is_live = move || active_id.get() == LIVE_ID;
    let is_new = move || active_id.get() == NEW_ID;
    let is_past = move || {
        let is_writable = is_live() || is_new();
        !is_writable
    };
    let shows_new_empty = move || {
        let has_new_lines = new_lines.with(|lines| !lines.is_empty());
        is_new() && !has_new_lines
    };
    let past_lines = move || {
        let chat = chat_of(active_id.get());
        chat.lines.iter().map(line_view).collect_view()
    };
    view! {
        <div
            node_ref=follow.scroller
            on:scroll=move |_| follow.update_pinned()
            class="min-h-0 flex-1 overflow-y-auto"
        >
            <div
                node_ref=follow.content.node()
                class="mx-auto flex min-h-full w-full max-w-2xl flex-col gap-5 px-4 py-5"
            >
                <Show when=is_live>
                    <LiveChat
                        state=state
                        pressed=pressed
                        is_active=is_active
                        on_decide=on_decide
                        can_show_details=can_show_details
                        on_show_details=on_show_details
                        on_suggest=on_suggest
                    />
                </Show>
                <Show when=shows_new_empty>
                    <EmptyChat suggestions=NEW_SUGGESTIONS on_suggest=on_suggest />
                </Show>
                <Show when=is_new>
                    <For each=move || new_lines.get() key=|entry| entry.0 let:entry>
                        <CannedReply text=entry.1 />
                    </For>
                </Show>
                <Show when=is_past>{past_lines}</Show>
            </div>
        </div>
    }
}
