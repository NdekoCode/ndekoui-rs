use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FileTextIcon, MenuIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::{
    ChatContainerContent, ChatContainerContext, ChatContainerRoot,
};
use crate::components::ui::chat_response_stream::{
    StreamMode, StreamSegment, TextStream, TextStreamOptions, use_text_stream,
};
use crate::components::ui::chat_scroll_button::ScrollButton;

use super::composer::{Composer, SentPrompt};
use super::data::{
    AssistantTurn, ChatTurn, Conversation, Feedback, PRODUCT_NAME, PageContext, ReplyStatus,
    THINKING_MS, UserTurn, WORD_DELAY_MS,
};
use super::presence::row_presence_of;
use super::reasoning_reply::ReasoningReply;
use super::turns::{AssistantMessage, UserMessage};

type FeedbackByTurn = HashMap<String, Feedback>;

const COMPOSER_AREA: &str = "shrink-0 px-4 pb-4 sm:px-6";

const COMPOSER_AREA_START: &str = "flex-1 pb-10";

const COMPOSER_WIDTH: &str = "mx-auto w-full";

const COMPOSER_WIDTH_TURNS: &str = "max-w-2xl";

const COMPOSER_WIDTH_START: &str = "max-w-xl";

fn reply_at(replies: &'static [&'static str], count: usize) -> &'static str {
    let index = count % replies.len();
    replies[index]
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

/// What names a new chat: the text sent, or the first file when only files
/// were sent.
fn title_source_of(prompt: &SentPrompt) -> String {
    let has_text = !prompt.text.is_empty();
    if has_text {
        return prompt.text.clone();
    }
    let first = prompt.attachments.first();
    let name = first.map(|attachment| attachment.name.clone());
    name.unwrap_or_default()
}

fn placeholder_of(page: Option<PageContext>) -> String {
    if page.is_some() {
        return "Ask about this page".to_string();
    }
    format!("Ask {PRODUCT_NAME} to draft, rewrite or summarise")
}

fn class_when(condition: bool, class: &'static str) -> &'static str {
    if condition {
        return class;
    }
    ""
}

/// What a send needs to know of the conversation it belongs to.
#[derive(Clone)]
struct SendTarget {
    conversation_id: String,
    replies: &'static [&'static str],
    is_draft: bool,
}

/// The state of the conversation that sending, streaming and stopping
/// change together.
#[derive(Clone, Copy)]
struct ConversationState {
    turns: Signal<Vec<ChatTurn>>,
    active_id: Signal<Option<String>>,
    active_text: Signal<String>,
    is_thinking: Signal<bool>,
    sent_count: Signal<usize>,
    thinking_timer: Timeouts,
    chat_ref: Signal<Option<ChatContainerContext>>,
}

impl ConversationState {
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

    fn send(
        &self,
        stream: TextStream,
        target: SendTarget,
        prompt: SentPrompt,
        on_first_message: EventHandler<(String, String)>,
    ) {
        let is_busy = self.active_id.peek().is_some();
        if is_busy {
            return;
        }
        let SendTarget {
            conversation_id,
            replies,
            is_draft,
        } = target;
        let count = *self.sent_count.peek();
        let prefix = format!("{conversation_id}-sent-{count}");
        let user_id = format!("{prefix}-user");
        let reply_id = format!("{prefix}-reply");
        let reply = reply_at(replies, count);
        if is_draft {
            let title_source = title_source_of(&prompt);
            on_first_message.call((conversation_id, title_source));
        }
        let SentPrompt { text, attachments } = prompt;
        let user_turn = ChatTurn::User(UserTurn {
            id: user_id,
            text,
            attachments,
        });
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

/// The page the conversation is about, as the header shows it.
#[component]
fn PageHeading(page: PageContext) -> Element {
    rsx! {
        span { class: "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)] [&_svg]:size-4",
            FileTextIcon {}
        }
        div { class: "min-w-0",
            h1 { class: "truncate text-sm font-medium", "{page.title}" }
            p { class: "text-muted-foreground truncate text-xs",
                "{page.space} · Ask {PRODUCT_NAME} about this page"
            }
        }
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
        ChatTurn::Reasoning(_) => rsx! {
            ReasoningReply {}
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

/// One conversation: its header, its turns, each reply thinking, then
/// streaming in word by word, and the composer. A new chat starts empty,
/// with suggestions, and takes its name from the first message.
#[component]
pub fn ConversationView(
    conversation: Conversation,
    on_first_message: EventHandler<(String, String)>,
    on_open_navigation: EventHandler<()>,
) -> Element {
    let turns = use_signal(|| conversation.turns.clone());
    let active_id: Signal<Option<String>> = use_signal(|| None);
    let active_text = use_signal(String::new);
    let is_thinking = use_signal(|| false);
    let sent_count = use_signal(|| 0_usize);
    let feedback: Signal<FeedbackByTurn> = use_signal(HashMap::new);
    let thinking_timer = use_timeouts();
    let chat_ref: Signal<Option<ChatContainerContext>> = use_signal(|| None);
    let state = ConversationState {
        turns,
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
    let finish_reply = use_callback(move |()| state.finish_reply());
    let text_source = active_text();
    let stream = use_text_stream(TextStreamOptions {
        mode: StreamMode::Fade,
        segment_delay: Some(WORD_DELAY_MS),
        on_complete: Some(finish_reply),
        ..TextStreamOptions::new(text_source)
    });
    let turns_now = turns.read();
    let has_turns = !turns_now.is_empty();
    let is_start = !has_turns;
    let rows = use_presence_list(
        &turns_now,
        |turn: &ChatTurn| turn.id().to_string(),
        PresenceMode::Sync,
    );
    let list_rows = rows.rows();
    let segments = stream.segments.clone();
    let stream_to_send = stream.clone();
    let stream_to_stop = stream.clone();
    let page = conversation.page;
    let target = SendTarget {
        conversation_id: conversation.id.clone(),
        replies: conversation.replies,
        is_draft: conversation.is_draft,
    };
    let start_class = class_when(is_start, COMPOSER_AREA_START);
    let composer_area_class = cn(&[COMPOSER_AREA, start_class]);
    let turns_width = class_when(has_turns, COMPOSER_WIDTH_TURNS);
    let start_width = class_when(is_start, COMPOSER_WIDTH_START);
    let composer_width_class = cn(&[COMPOSER_WIDTH, turns_width, start_width]);

    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-2.5 px-4 sm:px-6",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Open conversations",
                onclick: move |_| on_open_navigation.call(()),
                class: "text-muted-foreground -ms-1.5 md:hidden",
                MenuIcon {}
            }
            if let Some(page) = page {
                PageHeading { page }
            } else {
                h1 { class: "min-w-0 truncate text-sm font-medium", "{conversation.title}" }
            }
        }

        if has_turns {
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
        }

        if is_start {
            div { class: "flex flex-1 flex-col justify-end px-4 pb-5 sm:px-6",
                div { class: "mx-auto w-full max-w-xl space-y-1.5 text-center",
                    h2 { class: "text-xl font-semibold text-balance sm:text-2xl",
                        "Draft with {PRODUCT_NAME}"
                    }
                    p { class: "text-muted-foreground text-sm text-balance",
                        "Attach notes or a page, pick a model and say what you need"
                    }
                }
            }
        }

        div { class: composer_area_class,
            div { class: composer_width_class,
                Composer {
                    is_busy,
                    placeholder: placeholder_of(page),
                    with_suggestions: is_start,
                    on_send: move |prompt: SentPrompt| {
                        state.send(stream_to_send.clone(), target.clone(), prompt, on_first_message)
                    },
                    on_stop: move |()| state.stop(&stream_to_stop),
                }
            }
        }
    }
}
