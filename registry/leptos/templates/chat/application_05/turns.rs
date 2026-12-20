use leptos::prelude::*;
use ndekoui_leptos::icons::FeatherIcon;
use ndekoui_leptos::motion::use_presence;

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
pub fn UserMessage(turn: UserTurn) -> impl IntoView {
    let UserTurn {
        text, attachments, ..
    } = turn;
    let has_text = !text.is_empty();
    let has_attachments = !attachments.is_empty();
    let attachment_list = has_attachments
        .then(|| view! { <AttachmentList attachments=attachments class="justify-end" /> });
    let content = has_text.then(|| view! { <MessageContent text=text /> });
    view! {
        <Message class="justify-end">
            <div class="flex max-w-[85%] min-w-0 flex-col items-end gap-2 sm:max-w-[75%]">
                {attachment_list}
                {content}
            </div>
            <MessageAvatar alt=READER.name class="hidden sm:inline-flex" />
        </Message>
    }
}

/// The reply: thinking, then its words streaming in, then the settled text
/// with its actions, and a note when it was stopped.
#[component]
pub fn AssistantMessage(
    #[prop(into)] turn: Signal<AssistantTurn>,
    segments: Signal<Vec<StreamSegment>>,
    feedback: Signal<Option<Feedback>>,
    on_feedback: Callback<Option<Feedback>>,
) -> impl IntoView {
    let status = Memo::new(move |_| turn.with(|turn| turn.status));
    let is_thinking = move || status.get() == ReplyStatus::Thinking;
    let is_streaming = move || status.get() == ReplyStatus::Streaming;
    let is_stopped = Signal::derive(move || status.get() == ReplyStatus::Stopped);
    let is_settled = Signal::derive(move || is_settled_of(status.get()));
    let text = Signal::derive(move || turn.with(|turn| turn.text.clone()));
    let stopped_presence = use_presence(is_stopped, fade_presence());
    let actions_presence = use_presence(is_settled, fade_presence());
    view! {
        <Message>
            <MessageGlyph>
                <FeatherIcon />
            </MessageGlyph>
            <div class="min-w-0 flex-1 space-y-2 pt-1">
                <Show when=is_thinking>
                    <TextLoader text="Thinking" />
                </Show>
                <Show when=is_streaming>
                    <MessageContent variant=MessageVariant::Plain>
                        <ResponseStreamSegments segments=segments />
                    </MessageContent>
                </Show>
                <Show when=move || is_settled.get()>
                    <MessageContent variant=MessageVariant::Plain text=text.get_untracked() />
                </Show>
                <Show when=move || stopped_presence.is_mounted()>
                    <p
                        class="text-muted-foreground text-xs"
                        style=move || stopped_presence.style()
                        node_ref=stopped_presence.node()
                    >
                        "Stopped"
                    </p>
                </Show>
                <Show when=move || actions_presence.is_mounted()>
                    <div
                        style=move || actions_presence.style()
                        node_ref=actions_presence.node()
                    >
                        <ReplyActions text=text feedback=feedback on_feedback=on_feedback />
                    </div>
                </Show>
            </div>
        </Message>
    }
}
