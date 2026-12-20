use std::collections::HashMap;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FileTextIcon, MenuIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::{
    ChatContainerContent, ChatContainerContext, ChatContainerRoot,
};
use crate::components::ui::chat_response_stream::{
    StreamMode, StreamSegment, TextSource, TextStreamOptions, use_text_stream,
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

/// The page the conversation is about, as the header shows it.
#[component]
fn PageHeading(page: PageContext) -> impl IntoView {
    view! {
        <span
            class="gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)] [&_svg]:size-4"
        >
            <FileTextIcon />
        </span>
        <div class="min-w-0">
            <h1 class="truncate text-sm font-medium">{page.title}</h1>
            <p class="text-muted-foreground truncate text-xs">
                {page.space} " · Ask " {PRODUCT_NAME} " about this page"
            </p>
        </div>
    }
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
        ChatTurn::Reasoning(_) => view! { <ReasoningReply /> }.into_any(),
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

/// One conversation: its header, its turns, each reply thinking, then
/// streaming in word by word, and the composer. A new chat starts empty,
/// with suggestions, and takes its name from the first message.
#[component]
pub fn ConversationView(
    #[prop(into)] conversation: Signal<Conversation>,
    on_first_message: Callback<(String, String)>,
    on_open_navigation: Callback<()>,
) -> impl IntoView {
    let turns = RwSignal::new(conversation.with_untracked(|current| current.turns.clone()));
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
    let has_turns = Signal::derive(move || turns.with(|current| !current.is_empty()));
    let is_start = Signal::derive(move || !has_turns.get());
    let page = conversation.with_untracked(|current| current.page);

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
    let send = Callback::new(move |prompt: SentPrompt| {
        if is_busy.get_untracked() {
            return;
        }
        let (conversation_id, replies, is_draft) = conversation.with_untracked(|current| {
            let id = current.id.clone();
            (id, current.replies, current.is_draft)
        });
        let count = sent_count.get_untracked();
        let prefix = format!("{conversation_id}-sent-{count}");
        let user_id = format!("{prefix}-user");
        let reply_id = format!("{prefix}-reply");
        let reply = reply_at(replies, count);
        if is_draft {
            let title_source = title_source_of(&prompt);
            on_first_message.run((conversation_id, title_source));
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
        turns.update(|current| {
            current.push(user_turn);
            current.push(reply_turn);
        });
        sent_count.set(count + 1);
        active_id.set(Some(reply_id.clone()));
        is_thinking.set(true);
        if let Some(chat) = chat_ref.get_untracked() {
            chat.scroll_to_bottom();
        }
        thinking_timer.schedule(move || start_reply(reply_id, reply), THINKING_MS);
    });
    let stop = Callback::new(move |()| {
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
    });
    let rows = use_presence_list(
        turns,
        |turn: &ChatTurn| turn.id().to_string(),
        PresenceMode::Sync,
    );
    let segments = stream.segments;
    let open_navigation = move |_: ev::MouseEvent| on_open_navigation.run(());
    let title = move || conversation.with(|current| current.title.clone());
    let heading = match page {
        Some(page) => view! { <PageHeading page=page /> }.into_any(),
        None => view! { <h1 class="min-w-0 truncate text-sm font-medium">{title}</h1> }.into_any(),
    };
    let composer_area_class = move || {
        let start_class = class_when(is_start.get(), COMPOSER_AREA_START);
        cn(&[COMPOSER_AREA, start_class])
    };
    let composer_width_class = move || {
        let turns_class = class_when(has_turns.get(), COMPOSER_WIDTH_TURNS);
        let start_class = class_when(is_start.get(), COMPOSER_WIDTH_START);
        cn(&[COMPOSER_WIDTH, turns_class, start_class])
    };

    view! {
        <header class="flex h-14 shrink-0 items-center gap-2.5 px-4 sm:px-6">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Open conversations"
                on_click=open_navigation
                class="text-muted-foreground -ms-1.5 md:hidden"
            >
                <MenuIcon />
            </Button>
            {heading}
        </header>

        <Show when=move || has_turns.get()>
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
        </Show>

        <Show when=move || is_start.get()>
            <div class="flex flex-1 flex-col justify-end px-4 pb-5 sm:px-6">
                <div class="mx-auto w-full max-w-xl space-y-1.5 text-center">
                    <h2 class="text-xl font-semibold text-balance sm:text-2xl">
                        "Draft with " {PRODUCT_NAME}
                    </h2>
                    <p class="text-muted-foreground text-sm text-balance">
                        "Attach notes or a page, pick a model and say what you need"
                    </p>
                </div>
            </div>
        </Show>

        <div class=composer_area_class>
            <div class=composer_width_class>
                <Composer
                    is_busy=is_busy
                    placeholder=placeholder_of(page)
                    with_suggestions=is_start
                    on_send=send
                    on_stop=stop
                />
            </div>
        </div>
    }
}
