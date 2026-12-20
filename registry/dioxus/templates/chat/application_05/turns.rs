use dioxus::prelude::*;
use ndekoui_dioxus::icons::FeatherIcon;
use ndekoui_dioxus::motion::use_presence;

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

/// What the reader asked, on the right, with the files they attached.
#[component]
pub fn UserMessage(turn: UserTurn) -> Element {
    let UserTurn {
        text, attachments, ..
    } = turn;
    let has_text = !text.is_empty();
    let has_attachments = !attachments.is_empty();
    rsx! {
        Message { class: "justify-end",
            div { class: "flex max-w-[85%] min-w-0 flex-col items-end gap-2 sm:max-w-[75%]",
                if has_attachments {
                    AttachmentList { attachments, class: "justify-end" }
                }
                if has_text {
                    MessageContent { text }
                }
            }
            MessageAvatar { alt: READER.name, class: "hidden sm:inline-flex" }
        }
    }
}

/// The reply: thinking, then its words streaming in, then the settled text
/// with its actions, and a note when it was stopped.
#[component]
pub fn AssistantMessage(
    turn: AssistantTurn,
    segments: Vec<StreamSegment>,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
) -> Element {
    let status = turn.status;
    let is_thinking = status == ReplyStatus::Thinking;
    let is_streaming = status == ReplyStatus::Streaming;
    let is_stopped = status == ReplyStatus::Stopped;
    let is_settled = is_settled_of(status);
    let stopped_presence = use_presence(is_stopped, fade_presence());
    let actions_presence = use_presence(is_settled, fade_presence());
    let text = turn.text;
    rsx! {
        Message {
            MessageGlyph { FeatherIcon {} }
            div { class: "min-w-0 flex-1 space-y-2 pt-1",
                if is_thinking {
                    TextLoader { text: "Thinking" }
                }
                if is_streaming {
                    MessageContent { variant: MessageVariant::Plain,
                        ResponseStreamSegments { segments }
                    }
                }
                if is_settled {
                    MessageContent { variant: MessageVariant::Plain, text: text.clone() }
                }
                if stopped_presence.is_mounted() {
                    p {
                        class: "text-muted-foreground text-xs",
                        style: stopped_presence.style(),
                        "data-ndekoui-presence": stopped_presence.mark(),
                        onmounted: move |event| stopped_presence.on_mounted(event),
                        "Stopped"
                    }
                }
                if actions_presence.is_mounted() {
                    div {
                        style: actions_presence.style(),
                        "data-ndekoui-presence": actions_presence.mark(),
                        onmounted: move |event| actions_presence.on_mounted(event),
                        ReplyActions { text, feedback, on_feedback }
                    }
                }
            }
        }
    }
}
