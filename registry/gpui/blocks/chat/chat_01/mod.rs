pub mod data;
pub mod presence;
pub mod reply_actions;
pub mod turns;
pub mod use_copied;

use std::collections::HashMap;

use ndekoui_gpui::icons::FileTextIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

fn change_feedback(feedback: Signal<FeedbackByTurn>, id: String, choice: Option<Feedback>) {
    feedback.with_mut(|current| with_feedback(current, id, choice));
}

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
        let turns = self.turns;
        turns.with_mut(|current| with_reply(current, id, status, text));
        let active_id = self.active_id;
        active_id.set(None);
        let active_text = self.active_text;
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
        let is_thinking = self.is_thinking;
        is_thinking.set(false);
        let turns = self.turns;
        turns.with_mut(|current| with_reply(current, id, ReplyStatus::Streaming, ""));
        let active_text = self.active_text;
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
        let turns = self.turns;
        turns.with_mut(|current| {
            current.push(user_turn);
            current.push(reply_turn);
        });
        let draft = self.draft;
        draft.set(String::new());
        let sent_count = self.sent_count;
        sent_count.set(count + 1);
        let active_id = self.active_id;
        active_id.set(Some(reply_id.clone()));
        let is_thinking = self.is_thinking;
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
            let is_thinking = self.is_thinking;
            is_thinking.set(false);
            let turns = self.turns;
            turns.with_mut(|current| without_turn(current, &id));
            let active_id = self.active_id;
            active_id.set(None);
            return;
        }
        stream.pause();
        self.settle(&id, ReplyStatus::Stopped, &stream.displayed_text);
    }
}

struct TurnRow {
    key: Key,
    turn: ChatTurn,
    presence: PresenceRow,
    motion: PresenceMotion,
    segments: Vec<StreamSegment>,
    feedback: Signal<FeedbackByTurn>,
}

component!(TurnRow);

impl TurnRow {
    #[track_caller]
    pub fn new(
        turn: ChatTurn,
        presence: PresenceRow,
        motion: PresenceMotion,
        segments: Vec<StreamSegment>,
        feedback: Signal<FeedbackByTurn>,
    ) -> Self {
        Self {
            key: Key::here(),
            turn,
            presence,
            motion,
            segments,
            feedback,
        }
    }
}

impl RenderOnce for TurnRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            turn,
            presence,
            motion,
            segments,
            feedback,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let body = match turn {
            ChatTurn::User(user) => UserMessage::new(user).into_any_element(),
            ChatTurn::Assistant(reply) => {
                let id = reply.id.clone();
                let choice = feedback.read().get(&id).copied();
                AssistantMessage::new(reply, segments)
                    .when_some(choice, |parent, feedback| parent.feedback(feedback))
                    .on_feedback(move |next: Option<Feedback>| {
                        change_feedback(feedback, id.clone(), next)
                    })
                    .into_any_element()
            }
        };
        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(div().look(Look::new().pb_6()).child(body))
            .carried(presence)
    }
}

pub struct Chat01 {
    key: Key,
}

component!(Chat01);
ndekoui_gpui::default_new!(Chat01);

#[allow(dead_code)]
impl Chat01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chat01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let turns = use_signal(window, cx, seed_turns);
        let draft = use_signal(window, cx, String::new);
        let active_id: Signal<Option<String>> = use_signal(window, cx, || None);
        let active_text = use_signal(window, cx, String::new);
        let is_thinking = use_signal(window, cx, || false);
        let sent_count = use_signal(window, cx, || 0_usize);
        let feedback: Signal<FeedbackByTurn> = use_signal(window, cx, HashMap::new);
        let thinking_timer = use_timeouts(window, cx);
        let chat_ref: Signal<Option<ChatContainerContext>> = use_signal(window, cx, || None);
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
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let is_busy = active_id.read().is_some();
        let finish_reply = use_callback(window, cx, {
            let conversation = conversation.clone();
            move |()| conversation.finish_reply()
        });
        let text_source = active_text();
        let stream = use_text_stream(
            window,
            cx,
            TextStreamOptions {
                mode: StreamMode::Fade,
                segment_delay: Some(WORD_DELAY_MS),
                on_complete: Some(finish_reply),
                ..TextStreamOptions::new(text_source)
            },
        );
        let turns_now = turns.read();
        let rows = use_presence_list(
            window,
            cx,
            &turns_now,
            |turn: &ChatTurn| turn.id().to_string(),
            PresenceMode::Sync,
        );
        let list_rows = rows.rows();
        let segments = stream.segments.clone();
        let stream_to_send = stream.clone();
        let stream_to_stop = stream.clone();

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(30.0))
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .gap_2p5()
                            .px_4()
                            .sm(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .gem_plate(theme().primary)
                                    .flex()
                                    .size_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg)
                                    .svg_look(|look| look.size_4()),
                            )
                            .child(FileTextIcon::new()),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(PAGE.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!(
                                        "{} · Ask Quillstone about this page",
                                        PAGE.space
                                    )),
                            ),
                    ),
            )
            .child(
                ChatContainerRoot::new()
                    .look(Look::new().flex_1())
                    .context_ref(Some(chat_ref))
                    .child(
                        ChatContainerContent::new()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .max_w(rems(42.0))
                                    .px_4()
                                    .pt_4()
                                    .pb_2()
                                    .sm(|look| look.px_6()),
                            )
                            .children(list_rows.into_iter().map(|row| {
                                TurnRow::new(
                                    row.item,
                                    row.presence,
                                    row_motion,
                                    segments.clone(),
                                    feedback,
                                )
                                .key(row.key.clone())
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .pointer_events_none()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .bottom_3()
                                    .flex()
                                    .justify_center(),
                            )
                            .child(ScrollButton::new().wrapper_look(Look::new())),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex_shrink_0()
                            .px_4()
                            .pb_4()
                            .sm(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(Look::new().mx_auto().w_full().max_w(rems(42.0)))
                            .child(
                                PromptInput::new()
                                    .value(draft())
                                    .on_value_change(move |next_value: String| {
                                        draft.set(next_value)
                                    })
                                    .is_loading(is_busy)
                                    .on_submit({
                                        let conversation = conversation.clone();
                                        move |()| conversation.send(stream_to_send.clone())
                                    })
                                    .child(
                                        PromptInputTextarea::new()
                                            .aria_label("Message Quillstone")
                                            .placeholder("Ask about this page"),
                                    )
                                    .child(
                                        PromptInputActions::new()
                                            .look(Look::new().justify_between().pl_2())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .hidden()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .sm(|look| look.flex()),
                                                    )
                                                    .child(
                                                        KbdGroup::new()
                                                            .child(Kbd::new().child("Shift"))
                                                            .child(Kbd::new().child("Enter")),
                                                    )
                                                    .child("for a new line"),
                                            )
                                            .child(
                                                PromptInputSubmit::new()
                                                    .look(Look::new().ml_auto())
                                                    .on_stop(move |()| {
                                                        conversation.stop(&stream_to_stop)
                                                    }),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
