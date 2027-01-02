use ndekoui_gpui::icons::FeatherIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_loader::TextLoader;
use crate::components::ui::chat_message::{
    Message, MessageAvatar, MessageContent, MessageGlyph, MessageVariant,
};
use crate::components::ui::chat_response_stream::{ResponseStreamSegments, StreamSegment};

use super::attachment_list::AttachmentList;
use super::data::{AssistantTurn, Feedback, READER, ReplyStatus, UserTurn};
use super::presence::fade_presence;
use super::reply_actions::ReplyActions;

fn is_settled_of(status: ReplyStatus) -> bool {
    let is_done = status == ReplyStatus::Done;
    let is_stopped = status == ReplyStatus::Stopped;
    is_done || is_stopped
}

pub struct UserMessage {
    key: Key,
    turn: UserTurn,
}

component!(UserMessage);

#[allow(dead_code)]
impl UserMessage {
    #[track_caller]
    pub fn new(turn: UserTurn) -> Self {
        Self {
            key: Key::here(),
            turn,
        }
    }
}

impl RenderOnce for UserMessage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { turn, .. } = self;

        let UserTurn {
            text, attachments, ..
        } = turn;
        let has_text = !text.is_empty();
        let has_attachments = !attachments.is_empty();
        Message::new()
            .look(Look::new().justify_end())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .max_w(relative(0.85))
                            .min_w_0()
                            .flex_col()
                            .items_end()
                            .gap_2()
                            .sm(|look| look.max_w_3_4()),
                    )
                    .when(has_attachments, |parent| {
                        parent
                            .child(AttachmentList::new(attachments).look(Look::new().justify_end()))
                    })
                    .when(has_text, |parent| {
                        parent.child(MessageContent::new().text(text))
                    }),
            )
            .child(
                MessageAvatar::new()
                    .look(Look::new().hidden().sm(|look| look.flex()))
                    .alt(READER.name),
            )
    }
}

pub struct AssistantMessage {
    key: Key,
    turn: AssistantTurn,
    segments: Vec<StreamSegment>,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
}

component!(AssistantMessage);

#[allow(dead_code)]
impl AssistantMessage {
    #[track_caller]
    pub fn new(turn: AssistantTurn, segments: Vec<StreamSegment>) -> Self {
        Self {
            key: Key::here(),
            turn,
            segments,
            feedback: None,
            on_feedback: Callback::new(|_| {}),
        }
    }

    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.feedback = Some(feedback);
        self
    }

    pub fn on_feedback(mut self, on_feedback: impl Fn(Option<Feedback>) + 'static) -> Self {
        self.on_feedback = Callback::new(on_feedback);
        self
    }
}

impl RenderOnce for AssistantMessage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            turn,
            segments,
            feedback,
            on_feedback,
            ..
        } = self;

        let status = turn.status;
        let is_thinking = status == ReplyStatus::Thinking;
        let is_streaming = status == ReplyStatus::Streaming;
        let is_stopped = status == ReplyStatus::Stopped;
        let is_settled = is_settled_of(status);
        let stopped_presence = use_presence(window, cx, is_stopped, fade_presence());
        let actions_presence = use_presence(window, cx, is_settled, fade_presence());
        let text = turn.text;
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
                            .gap_y_2()
                            .pt_1(),
                    )
                    .when(is_thinking, |parent| {
                        parent.child(TextLoader::new().text("Thinking"))
                    })
                    .when(is_streaming, |parent| {
                        parent.child(
                            MessageContent::new()
                                .variant(MessageVariant::Plain)
                                .child(ResponseStreamSegments::new().segments(segments)),
                        )
                    })
                    .when(is_settled, |parent| {
                        parent.child(
                            MessageContent::new()
                                .variant(MessageVariant::Plain)
                                .text(text.clone()),
                        )
                    })
                    .when(stopped_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                    stopped_presence.look(),
                                ]))
                                .child("Stopped")
                                .carried(stopped_presence),
                        )
                    })
                    .when(actions_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(actions_presence.look())
                                .child(
                                    ReplyActions::new()
                                        .text(text)
                                        .when_some(feedback, |parent, feedback| {
                                            parent.feedback(feedback)
                                        })
                                        .on_feedback(move |event| on_feedback.call(event)),
                                )
                                .carried(actions_presence),
                        )
                    }),
            )
    }
}
