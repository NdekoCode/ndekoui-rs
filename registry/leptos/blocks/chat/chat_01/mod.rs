pub mod data;
pub mod presence;
pub mod reply_actions;
pub mod turns;
pub mod use_copied;

use std::collections::HashMap;

use leptos::prelude::*;
use ndekoui_leptos::icons::FileTextIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::chat_container::{
    ChatContainerContent, ChatContainerContext, ChatContainerRoot,
};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::chat_response_stream::{
    StreamMode, StreamSegment, TextSource, TextStreamOptions, use_text_stream,
};
use crate::components::ui::chat_scroll_button::ScrollButton;
use crate::components::ui::kbd::{Kbd, KbdGroup};

use self::data::{
    AssistantTurn, ChatTurn, Feedback, PAGE, REPLIES, ReplyStatus, THINKING_MS, UserTurn,
    WORD_DELAY_MS, seed_turns,
};
use self::presence::row_presence_of;
use self::turns::{AssistantMessage, UserMessage};

type FeedbackByTurn = HashMap<String, Feedback>;

fn reply_at(count: usize) -> &'static str {
    let index = count % REPLIES.len();
    REPLIES[index]
}

/// Turns the turn `id` into a reply with `status` and `text`.
fn with_reply(turns: &mut [ChatTurn], id: &str, status: ReplyStatus, text: &str) {
    for turn in turns.iter_mut() {
        if turn.id() != id {
            continue;
        }
        let updated = AssistantTurn {
            id: id.to_string(),
            status,
            text: text.to_string(),
        };
        *turn = ChatTurn::Assistant(updated);
    }
}

fn without_turn(turns: &mut Vec<ChatTurn>, id: &str) {
    turns.retain(|turn| turn.id() != id);
}

fn with_feedback(current: &mut FeedbackByTurn, id: String, choice: Option<Feedback>) {
    let Some(choice) = choice else {
        current.remove(&id);
        return;
    };
    current.insert(id, choice);
}

fn reply_with_id(turn: &ChatTurn, id: &str) -> Option<AssistantTurn> {
    let ChatTurn::Assistant(reply) = turn else {
        return None;
    };
    if reply.id != id {
        return None;
    }
    Some(reply.clone())
}

/// The reply as the list holds it. A reply leaves only while it thinks, as
/// it came, so a leaving row shows the reply it was made with.
fn live_reply_of(turns: &[ChatTurn], first: &AssistantTurn) -> AssistantTurn {
    let found = turns.iter().find_map(|turn| reply_with_id(turn, &first.id));
    found.unwrap_or_else(|| first.clone())
}

/// One turn of the conversation, opening its height as it comes and
/// closing it as it goes.
#[component]
fn TurnRow(
    turn: ChatTurn,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    turns: RwSignal<Vec<ChatTurn>>,
    segments: Signal<Vec<StreamSegment>>,
    feedback: RwSignal<FeedbackByTurn>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let body = match turn {
        ChatTurn::User(user) => view! { <UserMessage turn=user /> }.into_any(),
        ChatTurn::Assistant(first) => {
            let id = first.id.clone();
            let read_id = id.clone();
            let reply = Memo::new(move |_| turns.with(|current| live_reply_of(current, &first)));
            let choice =
                Signal::derive(move || feedback.with(|current| current.get(&read_id).copied()));
            let change_feedback = Callback::new(move |next: Option<Feedback>| {
                let turn_id = id.clone();
                feedback.update(|current| with_feedback(current, turn_id, next));
            });
            view! {
                <AssistantMessage
                    turn=reply
                    segments=segments
                    feedback=choice
                    on_feedback=change_feedback
                />
            }
            .into_any()
        }
    };
    view! {
        <div
            class="-mx-1 overflow-hidden px-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="pb-6">{body}</div>
        </div>
    }
}

/// A conversation about a page: the reader's questions and the assistant's
/// replies, each reply thinking, then streaming in word by word, with a
/// composer that sends on Enter and stops a reply on its way.
#[component]
pub fn Chat01() -> impl IntoView {
    let turns = RwSignal::new(seed_turns());
    let draft = RwSignal::new(String::new());
    let active_id: RwSignal<Option<String>> = RwSignal::new(None);
    let active_text = RwSignal::new(String::new());
    let is_thinking = RwSignal::new(false);
    let sent_count = RwSignal::new(0_usize);
    let feedback: RwSignal<FeedbackByTurn> = RwSignal::new(HashMap::new());
    let thinking_timer = use_timeouts();
    let chat_ref: RwSignal<Option<ChatContainerContext>> = RwSignal::new(None);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_busy = Signal::derive(move || active_id.with(Option::is_some));

    let settle = move |id: String, status: ReplyStatus, text: String| {
        turns.update(|current| with_reply(current, &id, status, &text));
        active_id.set(None);
        active_text.set(String::new());
    };
    // Runs inside the stream's effect: its reads stay untracked.
    let finish_reply = Callback::new(move |()| {
        let Some(id) = active_id.get_untracked() else {
            return;
        };
        let text = active_text.get_untracked();
        settle(id, ReplyStatus::Done, text);
    });
    let text_source = Signal::derive(move || TextSource::Text(active_text.get()));
    let stream = use_text_stream(TextStreamOptions {
        mode: Signal::stored(StreamMode::Fade),
        segment_delay: Signal::stored(Some(WORD_DELAY_MS)),
        on_complete: Some(finish_reply),
        ..TextStreamOptions::new(text_source)
    });

    let start_reply = move |id: String, text: &'static str| {
        is_thinking.set(false);
        turns.update(|current| with_reply(current, &id, ReplyStatus::Streaming, ""));
        active_text.set(text.to_string());
        stream.start_streaming();
    };
    let send = move || {
        let text = draft.with_untracked(|value| value.trim().to_string());
        let is_empty = text.is_empty();
        if is_empty {
            return;
        }
        if is_busy.get_untracked() {
            return;
        }
        let count = sent_count.get_untracked();
        let user_id = format!("sent-{count}-user");
        let reply_id = format!("sent-{count}-reply");
        let reply = reply_at(count);
        let user_turn = ChatTurn::User(UserTurn { id: user_id, text });
        let reply_turn = ChatTurn::Assistant(AssistantTurn {
            id: reply_id.clone(),
            status: ReplyStatus::Thinking,
            text: String::new(),
        });
        turns.update(|current| {
            current.push(user_turn);
            current.push(reply_turn);
        });
        draft.set(String::new());
        sent_count.set(count + 1);
        active_id.set(Some(reply_id.clone()));
        is_thinking.set(true);
        if let Some(chat) = chat_ref.get_untracked() {
            chat.scroll_to_bottom();
        }
        thinking_timer.schedule(move || start_reply(reply_id, reply), THINKING_MS);
    };
    let stop = move || {
        let Some(id) = active_id.get_untracked() else {
            return;
        };
        if is_thinking.get_untracked() {
            thinking_timer.clear_all();
            is_thinking.set(false);
            turns.update(|current| without_turn(current, &id));
            active_id.set(None);
            return;
        }
        stream.pause();
        let shown = stream.displayed_text.get_untracked();
        settle(id, ReplyStatus::Stopped, shown);
    };
    let rows = use_presence_list(
        turns,
        |turn: &ChatTurn| turn.id().to_string(),
        PresenceMode::Sync,
    );
    let segments = stream.segments;
    let current_draft = Signal::derive(move || Some(draft.get()));
    let change_draft = move |next_value: String| draft.set(next_value);

    view! {
        <div class="bg-background text-foreground flex h-dvh min-h-[30rem] w-full flex-col">
            <header class="flex h-14 shrink-0 items-center gap-2.5 px-4 sm:px-6">
                <span
                    class="gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)] [&_svg]:size-4"
                >
                    <FileTextIcon />
                </span>
                <div class="min-w-0">
                    <h1 class="truncate text-sm font-medium">{PAGE.title}</h1>
                    <p class="text-muted-foreground truncate text-xs">
                        {PAGE.space} " · Ask Quillstone about this page"
                    </p>
                </div>
            </header>

            <ChatContainerRoot context_ref=chat_ref class="flex-1">
                <ChatContainerContent class="mx-auto max-w-2xl px-4 pt-4 pb-2 sm:px-6">
                    <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                        <TurnRow
                            turn=row.item
                            presence=row.presence
                            motion=row_motion
                            turns=turns
                            segments=segments
                            feedback=feedback
                        />
                    </For>
                </ChatContainerContent>
                <div class="pointer-events-none absolute inset-x-0 bottom-3 flex justify-center">
                    <ScrollButton wrapper_class="pointer-events-auto" />
                </div>
            </ChatContainerRoot>

            <div class="shrink-0 px-4 pb-4 sm:px-6">
                <div class="mx-auto w-full max-w-2xl">
                    <PromptInput
                        value=current_draft
                        on_value_change=change_draft
                        is_loading=is_busy
                        on_submit=send
                    >
                        <PromptInputTextarea
                            attr:aria-label="Message Quillstone"
                            attr:placeholder="Ask about this page"
                        />
                        <PromptInputActions class="justify-between ps-2">
                            <p
                                class="text-muted-foreground hidden items-center gap-1.5 text-xs sm:flex"
                            >
                                <KbdGroup>
                                    <Kbd>"Shift"</Kbd>
                                    <Kbd>"Enter"</Kbd>
                                </KbdGroup>
                                "for a new line"
                            </p>
                            <PromptInputSubmit on_stop=stop class="ms-auto" />
                        </PromptInputActions>
                    </PromptInput>
                </div>
            </div>
        </div>
    }
}
