use std::collections::HashMap;

use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{FileTextIcon, MenuIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

fn composer_area_look() -> Look {
    Look::new()
        .flex_shrink_0()
        .px_4()
        .pb_4()
        .sm(|look| look.px_6())
}

fn composer_area_start_look() -> Look {
    Look::new().flex_1().pb_10()
}

fn composer_width_look() -> Look {
    Look::new().mx_auto().w_full()
}

fn composer_width_turns_look() -> Look {
    Look::new().max_w(rems(42.0))
}

fn composer_width_start_look() -> Look {
    Look::new().max_w(rems(36.0))
}

fn reply_at(replies: &'static [&'static str], count: usize) -> &'static str {
    let index = count % replies.len();
    replies[index]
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

fn look_when(condition: bool, look: Look) -> Look {
    if condition {
        return look;
    }
    Look::new()
}

#[derive(Clone)]
struct SendTarget {
    conversation_id: String,
    replies: &'static [&'static str],
    is_draft: bool,
}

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
        let turns = self.turns;
        turns.with_mut(|current| {
            current.push(user_turn);
            current.push(reply_turn);
        });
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

struct PageHeading {
    key: Key,
    page: PageContext,
}

roots!(PageHeading);

impl PageHeading {
    #[track_caller]
    pub fn new(page: PageContext) -> Self {
        Self {
            key: Key::here(),
            page,
        }
    }
}

impl RenderRoots for PageHeading {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { page, .. } = self;

        Roots::new()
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
                            .child(page.title),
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
                                "{} · Ask {PRODUCT_NAME} about this page",
                                page.space
                            )),
                    ),
            )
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
            ChatTurn::Reasoning(_) => ReasoningReply::new().into_any_element(),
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

pub struct ConversationView {
    key: Key,
    conversation: Conversation,
    on_first_message: EventHandler<(String, String)>,
    on_open_navigation: EventHandler<()>,
}

roots!(ConversationView);

#[allow(dead_code)]
impl ConversationView {
    #[track_caller]
    pub fn new(conversation: Conversation) -> Self {
        Self {
            key: Key::here(),
            conversation,
            on_first_message: Callback::new(|_| {}),
            on_open_navigation: Callback::new(|_| {}),
        }
    }

    pub fn on_first_message(
        mut self,
        on_first_message: impl Fn((String, String)) + 'static,
    ) -> Self {
        self.on_first_message = Callback::new(on_first_message);
        self
    }

    pub fn on_open_navigation(mut self, on_open_navigation: impl Fn(()) + 'static) -> Self {
        self.on_open_navigation = Callback::new(on_open_navigation);
        self
    }
}

impl RenderRoots for ConversationView {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            conversation,
            on_first_message,
            on_open_navigation,
            ..
        } = self;

        let turns = use_signal(window, cx, || conversation.turns.clone());
        let active_id: Signal<Option<String>> = use_signal(window, cx, || None);
        let active_text = use_signal(window, cx, String::new);
        let is_thinking = use_signal(window, cx, || false);
        let sent_count = use_signal(window, cx, || 0_usize);
        let feedback: Signal<FeedbackByTurn> = use_signal(window, cx, HashMap::new);
        let thinking_timer = use_timeouts(window, cx);
        let chat_ref: Signal<Option<ChatContainerContext>> = use_signal(window, cx, || None);
        let state = ConversationState {
            turns,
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
            let state = state.clone();
            move |()| state.finish_reply()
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
        let has_turns = !turns_now.is_empty();
        let is_start = !has_turns;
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
        let page = conversation.page;
        let target = SendTarget {
            conversation_id: conversation.id.clone(),
            replies: conversation.replies,
            is_draft: conversation.is_draft,
        };
        let start_look = look_when(is_start, composer_area_start_look());
        let own_composer_area_look = cn([composer_area_look(), start_look]);
        let turns_width = look_when(has_turns, composer_width_turns_look());
        let start_width = look_when(is_start, composer_width_start_look());
        let own_composer_width_look = cn([composer_width_look(), turns_width, start_width]);

        Roots::new()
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
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_neg_1p5()
                                    .md(|look| look.hidden()),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Open conversations")
                            .on_click(move |_| on_open_navigation.call(()))
                            .child(MenuIcon::new()),
                    )
                    .map(|parent| {
                        if let Some(page) = page {
                            return parent
                                .children(PageHeading::new(page).roots(window, cx));
                        }
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(conversation.title.clone()),
                            )
                    }),
            )
            .when(
                has_turns,
                |parent| {
                    parent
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
                                        .children(
                                            list_rows
                                                .into_iter()
                                                .map(|row| {
                                                    TurnRow::new(
                                                            row.item,
                                                            row.presence,
                                                            row_motion,
                                                            segments.clone(),
                                                            feedback,
                                                        )
                                                        .key(row.key.clone())
                                                }),
                                        ),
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
                },
            )
            .when(
                is_start,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .justify_end()
                                        .px_4()
                                        .pb_5()
                                        .sm(|look| look.px_6()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .mx_auto()
                                                .w_full()
                                                .max_w(rems(36.0))
                                                .flex()
                                                .flex_col()
                                                .gap_y_1p5()
                                                .text_center(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_xl()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance()
                                                        .sm(|look| look.text_2xl().line_height(rems(2.0))),
                                                )
                                                .child(format!("Draft with {PRODUCT_NAME}")),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .balance(),
                                                )
                                                .child(
                                                    "Attach notes or a page, pick a model and say what you need",
                                                ),
                                        ),
                                ),
                        )
                },
            )
            .child(
                div()
                    .look(own_composer_area_look)
                    .child(
                        div()
                            .look(own_composer_width_look)
                            .child(
                                Composer::new()
                                    .is_busy(is_busy)
                                    .placeholder(placeholder_of(page))
                                    .with_suggestions(is_start)
                                    .on_send({
                                        let state = state.clone();
                                        move |prompt: SentPrompt| {
                                            state
                                                .send(
                                                    stream_to_send.clone(),
                                                    target.clone(),
                                                    prompt,
                                                    on_first_message.clone(),
                                                )
                                        }
                                    })
                                    .on_stop(move |()| state.stop(&stream_to_stop)),
                            ),
                    ),
            )
    }
}
