pub mod account_menu;
pub mod attachment_list;
pub mod composer;
pub mod conversation_list;
pub mod conversation_view;
pub mod data;
pub mod model_picker;
pub mod presence;
pub mod reasoning_reply;
pub mod reply_actions;
pub mod reply_sources;
pub mod sidebar_parts;
pub mod turns;
pub mod use_copied;

use dioxus::prelude::*;

use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::conversation_list::ConversationSidebar;
use self::conversation_view::ConversationView;
use self::data::{
    Conversation, NEW_CHAT_REPLIES, NEW_CHAT_TITLE, READER, TITLE_WORD_LIMIT, seed_conversations,
};

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The first words of a message, as a new chat is named.
fn title_of(text: &str) -> String {
    let words = text.split_whitespace();
    let shown: Vec<&str> = words.take(TITLE_WORD_LIMIT).collect();
    shown.join(" ")
}

/// The conversations the sidebar lists: every one but an unsent new chat.
fn listed_of(conversations: &[Conversation]) -> Vec<Conversation> {
    let listed = conversations
        .iter()
        .filter(|conversation| !conversation.is_draft);
    listed.cloned().collect()
}

/// Names the conversation `conversation_id` with `title`, which lists it.
fn name_conversation_in(conversations: &mut [Conversation], conversation_id: &str, title: &str) {
    for conversation in conversations.iter_mut() {
        if conversation.id != conversation_id {
            continue;
        }
        conversation.title = title.to_string();
        conversation.is_draft = false;
    }
}

fn draft_of(draft_number: usize) -> Conversation {
    Conversation {
        id: format!("chat-{draft_number}"),
        title: NEW_CHAT_TITLE.to_string(),
        page: None,
        turns: Vec::new(),
        replies: NEW_CHAT_REPLIES,
        is_draft: true,
    }
}

fn open_draft_id_of(conversations: &[Conversation]) -> Option<String> {
    let open_draft = conversations
        .iter()
        .find(|conversation| conversation.is_draft);
    open_draft.map(|conversation| conversation.id.clone())
}

fn first_id_of(conversations: &[Conversation]) -> String {
    let first = conversations.first();
    let id = first.map(|conversation| conversation.id.clone());
    id.unwrap_or_default()
}

/// Each conversation with whether its pane hides: every pane stays
/// mounted, so a reply keeps streaming in the background.
fn panes_of(conversations: &[Conversation], active_id: &str) -> Vec<(Conversation, bool)> {
    let mut panes = Vec::new();
    for conversation in conversations {
        let is_hidden = conversation.id != active_id;
        panes.push((conversation.clone(), is_hidden));
    }
    panes
}

/// A chat assistant for a team's pages: the conversations in a sidebar
/// that becomes a sheet on phones, a new chat named from its first
/// message, replies that think and stream in, and one reply that reasons
/// and calls its tools before it answers.
#[component]
pub fn Application05() -> Element {
    let mut conversations = use_signal(seed_conversations);
    let mut active_id = use_signal(|| first_id_of(&conversations.peek()));
    let mut draft_count = use_signal(|| 0_usize);
    let mut is_navigation_open = use_signal(|| false);
    let listed_conversations = listed_of(&conversations.read());
    let current_id = active_id();
    let panes = panes_of(&conversations.read(), &current_id);

    let open_conversation = use_callback(move |conversation_id: String| {
        active_id.set(conversation_id);
        is_navigation_open.set(false);
    });
    let start_new_chat = use_callback(move |()| {
        is_navigation_open.set(false);
        let open_draft = open_draft_id_of(&conversations.peek());
        if let Some(draft_id) = open_draft {
            active_id.set(draft_id);
            return;
        }
        let draft_number = *draft_count.peek() + 1;
        let draft = draft_of(draft_number);
        let draft_id = draft.id.clone();
        draft_count.set(draft_number);
        conversations.with_mut(|current| current.insert(0, draft));
        active_id.set(draft_id);
    });
    let name_conversation =
        use_callback(move |(conversation_id, title_source): (String, String)| {
            let title = title_of(&title_source);
            conversations
                .with_mut(|current| name_conversation_in(current, &conversation_id, &title));
        });
    let open_navigation = use_callback(move |()| is_navigation_open.set(true));

    rsx! {
        div { class: "bg-sidebar text-foreground flex h-dvh min-h-[30rem] w-full md:p-2",
            aside {
                aria_label: "Conversations",
                class: "hidden w-64 shrink-0 pr-2 md:block",
                ConversationSidebar {
                    conversations: listed_conversations.clone(),
                    active_id: current_id.clone(),
                    person: &READER,
                    on_select: open_conversation,
                    on_new_chat: start_new_chat,
                }
            }
            Sheet {
                open: is_navigation_open(),
                on_open_change: move |next: bool| is_navigation_open.set(next),
                SheetContent {
                    side: SheetSide::Left,
                    show_close_button: false,
                    class: "bg-sidebar w-72 gap-0 p-2",
                    SheetTitle { class: "sr-only", "Conversations" }
                    ConversationSidebar {
                        conversations: listed_conversations,
                        active_id: current_id,
                        person: &READER,
                        on_select: open_conversation,
                        on_new_chat: start_new_chat,
                    }
                }
            }
            main { class: MAIN,
                for (conversation, is_hidden) in panes {
                    div {
                        key: "{conversation.id}",
                        hidden: is_hidden,
                        class: "flex min-h-0 flex-1 flex-col",
                        ConversationView {
                            conversation: conversation.clone(),
                            on_first_message: name_conversation,
                            on_open_navigation: open_navigation,
                        }
                    }
                }
            }
        }
    }
}
