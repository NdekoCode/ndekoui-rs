pub mod data;
pub mod presence;
pub mod reply_actions;
pub mod turns;
pub mod use_copied;

use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::FileTextIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::ui::chat_container::{
    ChatContainerContent, ChatContainerContext, ChatContainerRoot,
};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::chat_response_stream::{
    StreamMode, StreamSegment, TextStream, TextStreamOptions, use_text_stream,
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

fn change_feedback(mut feedback: Signal<FeedbackByTurn>, id: String, choice: Option<Feedback>) {
    feedback.with_mut(|current| with_feedback(current, id, choice));
}

/// The state of the conversation that sending, streaming and stopping
/// change together.
#[derive(Clone, Copy)]
struct Conversation {
    turns: Signal<Vec<ChatTurn>>,
    draft: Signal<String>,
    active_id: Signal<Option<String>>,
    active_text: Signal<String>,
    is_thinking: Signal<bool>,
    sent_count: Signal<usize>,
    thinking_timer: Timeouts,
    chat_ref: Signal<Option<ChatContainerContext>>,
}

impl Conversation {
    fn settle(&self, id: &str, status: ReplyStatus, text: &str) {
        let mut turns = self.turns;
        turns.with_mut(|current| with_reply(current, id, status, text));
        let mut active_id = self.active_id;
        active_id.set(None);
        let mut active_text = self.active_text;
        active_text.set(String::new());
    }

    fn finish_reply(&self) {
        let active = self.active_id.peek().clone();
        let Some(id) = active else {
            return;
        };
        let text = self.active_text.peek().clone();
        self.settle(&id, ReplyStatus::Done, &text);
    }

    fn start_reply(&self, stream: &TextStream, id: &str, text: &str) {
        let mut is_thinking = self.is_thinking;
        is_thinking.set(false);
        let mut turns = self.turns;
        turns.with_mut(|current| with_reply(current, id, ReplyStatus::Streaming, ""));
        let mut active_text = self.active_text;
        active_text.set(text.to_string());
        stream.start_streaming();
    }

    fn send(&self, stream: TextStream) {
        let text = self.draft.peek().trim().to_string();
        let is_empty = text.is_empty();
        if is_empty {
            return;
        }
        let is_busy = self.active_id.peek().is_some();
        if is_busy {
            return;
        }
        let count = *self.sent_count.peek();
        let user_id = format!("sent-{count}-user");
        let reply_id = format!("sent-{count}-reply");
        let reply = reply_at(count);
        let user_turn = ChatTurn::User(UserTurn { id: user_id, text });
        let reply_turn = ChatTurn::Assistant(AssistantTurn {
            id: reply_id.clone(),
            status: ReplyStatus::Thinking,
            text: String::new(),
        });
        let mut turns = self.turns;
        turns.with_mut(|current| {
            current.push(user_turn);
            current.push(reply_turn);
        });
        let mut draft = self.draft;
        draft.set(String::new());
        let mut sent_count = self.sent_count;
        sent_count.set(count + 1);
        let mut active_id = self.active_id;
        active_id.set(Some(reply_id.clone()));
        let mut is_thinking = self.is_thinking;
        is_thinking.set(true);
        let chat = *self.chat_ref.peek();
        if let Some(chat) = chat {
            chat.scroll_to_bottom();
        }
        let conversation = *self;
        let start = move || conversation.start_reply(&stream, &reply_id, reply);
        self.thinking_timer.schedule(start, THINKING_MS);
    }

    fn stop(&self, stream: &TextStream) {
        let active = self.active_id.peek().clone();
        let Some(id) = active else {
            return;
        };
        let is_thinking_now = *self.is_thinking.peek();
        if is_thinking_now {
            self.thinking_timer.clear_all();
            let mut is_thinking = self.is_thinking;
            is_thinking.set(false);
            let mut turns = self.turns;
            turns.with_mut(|current| without_turn(current, &id));
            let mut active_id = self.active_id;
            active_id.set(None);
            return;
        }
        stream.pause();
        self.settle(&id, ReplyStatus::Stopped, &stream.displayed_text);
    }
}

/// One turn of the conversation, opening its height as it comes and
/// closing it as it goes.
#[component]
fn TurnRow(
    turn: ChatTurn,
    presence: PresenceRow,
    motion: PresenceMotion,
    segments: Vec<StreamSegment>,
    feedback: Signal<FeedbackByTurn>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let body = match turn {
        ChatTurn::User(user) => rsx! {
            UserMessage { turn: user }
        },
        ChatTurn::Assistant(reply) => {
            let id = reply.id.clone();
            let choice = feedback.read().get(&id).copied();
            rsx! {
                AssistantMessage {
                    turn: reply,
                    segments,
                    feedback: choice,
                    on_feedback: move |next: Option<Feedback>| change_feedback(feedback, id.clone(), next),
                }
            }
        }
    };
    rsx! {
        div {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "pb-6", {body} }
        }
    }
}

/// A conversation about a page: the reader's questions and the assistant's
/// replies, each reply thinking, then streaming in word by word, with a
/// composer that sends on Enter and stops a reply on its way.
#[component]
pub fn Chat01() -> Element {
    let turns = use_signal(seed_turns);
    let mut draft = use_signal(String::new);
    let active_id: Signal<Option<String>> = use_signal(|| None);
    let active_text = use_signal(String::new);
    let is_thinking = use_signal(|| false);
    let sent_count = use_signal(|| 0_usize);
    let feedback: Signal<FeedbackByTurn> = use_signal(HashMap::new);
    let thinking_timer = use_timeouts();
    let chat_ref: Signal<Option<ChatContainerContext>> = use_signal(|| None);
    let conversation = Conversation {
        turns,
        draft,
        active_id,
        active_text,
        is_thinking,
        sent_count,
        thinking_timer,
        chat_ref,
    };
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let is_busy = active_id.read().is_some();
    let finish_reply = use_callback(move |()| conversation.finish_reply());
    let text_source = active_text();
    let stream = use_text_stream(TextStreamOptions {
        mode: StreamMode::Fade,
        segment_delay: Some(WORD_DELAY_MS),
        on_complete: Some(finish_reply),
        ..TextStreamOptions::new(text_source)
    });
    let turns_now = turns.read();
    let rows = use_presence_list(
        &turns_now,
        |turn: &ChatTurn| turn.id().to_string(),
        PresenceMode::Sync,
    );
    let list_rows = rows.rows();
    let segments = stream.segments.clone();
    let stream_to_send = stream.clone();
    let stream_to_stop = stream.clone();

    rsx! {
        div { class: "bg-background text-foreground flex h-dvh min-h-[30rem] w-full flex-col",
            header { class: "flex h-14 shrink-0 items-center gap-2.5 px-4 sm:px-6",
                span { class: "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)] [&_svg]:size-4",
                    FileTextIcon {}
                }
                div { class: "min-w-0",
                    h1 { class: "truncate text-sm font-medium", "{PAGE.title}" }
                    p { class: "text-muted-foreground truncate text-xs",
                        "{PAGE.space} · Ask Quillstone about this page"
                    }
                }
            }

            ChatContainerRoot { context_ref: chat_ref, class: "flex-1",
                ChatContainerContent { class: "mx-auto max-w-2xl px-4 pt-4 pb-2 sm:px-6",
                    for row in list_rows {
                        TurnRow {
                            key: "{row.key}",
                            turn: row.item,
                            presence: row.presence,
                            motion: row_motion,
                            segments: segments.clone(),
                            feedback,
                        }
                    }
                }
                div { class: "pointer-events-none absolute inset-x-0 bottom-3 flex justify-center",
                    ScrollButton { wrapper_class: "pointer-events-auto" }
                }
            }

            div { class: "shrink-0 px-4 pb-4 sm:px-6",
                div { class: "mx-auto w-full max-w-2xl",
                    PromptInput {
                        value: draft(),
                        on_value_change: move |next_value: String| draft.set(next_value),
                        is_loading: is_busy,
                        on_submit: move |()| conversation.send(stream_to_send.clone()),
                        PromptInputTextarea {
                            aria_label: "Message Quillstone",
                            placeholder: "Ask about this page",
                        }
                        PromptInputActions { class: "justify-between ps-2",
                            p { class: "text-muted-foreground hidden items-center gap-1.5 text-xs sm:flex",
                                KbdGroup {
                                    Kbd { "Shift" }
                                    Kbd { "Enter" }
                                }
                                "for a new line"
                            }
                            PromptInputSubmit {
                                on_stop: move |()| conversation.stop(&stream_to_stop),
                                class: "ms-auto",
                            }
                        }
                    }
                }
            }
        }
    }
}
