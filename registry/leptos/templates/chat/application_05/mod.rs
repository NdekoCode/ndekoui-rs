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

use leptos::prelude::*;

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

/// The conversation as the list holds it now, renamed once its first
/// message is sent; the one the pane was made with once it is gone.
fn live_conversation_of(conversations: &[Conversation], first: &Conversation) -> Conversation {
    let found = conversations
        .iter()
        .find(|conversation| conversation.id == first.id);
    let live = found.unwrap_or(first);
    live.clone()
}

/// One conversation's pane. It stays mounted, hidden while another is
/// open, so a reply keeps streaming in the background.
#[component]
fn ConversationPane(
    conversation: Conversation,
    conversations: RwSignal<Vec<Conversation>>,
    active_id: RwSignal<String>,
    on_first_message: Callback<(String, String)>,
    on_open_navigation: Callback<()>,
) -> impl IntoView {
    let pane_id = conversation.id.clone();
    let is_hidden = move || active_id.with(|active| *active != pane_id);
    let live = Signal::derive(move || {
        conversations.with(|current| live_conversation_of(current, &conversation))
    });
    view! {
        <div hidden=is_hidden class="flex min-h-0 flex-1 flex-col">
            <ConversationView
                conversation=live
                on_first_message=on_first_message
                on_open_navigation=on_open_navigation
            />
        </div>
    }
}

/// A chat assistant for a team's pages: the conversations in a sidebar
/// that becomes a sheet on phones, a new chat named from its first
/// message, replies that think and stream in, and one reply that reasons
/// and calls its tools before it answers.
#[component]
pub fn Application05() -> impl IntoView {
    let conversations = RwSignal::new(seed_conversations());
    let first_id = conversations.with_untracked(|current| first_id_of(current));
    let active_id = RwSignal::new(first_id);
    let draft_count = RwSignal::new(0_usize);
    let is_navigation_open = RwSignal::new(false);
    let listed_conversations =
        Signal::derive(move || conversations.with(|current| listed_of(current)));

    let open_conversation = Callback::new(move |conversation_id: String| {
        active_id.set(conversation_id);
        is_navigation_open.set(false);
    });
    let start_new_chat = Callback::new(move |()| {
        is_navigation_open.set(false);
        let open_draft = conversations.with_untracked(|current| open_draft_id_of(current));
        if let Some(draft_id) = open_draft {
            active_id.set(draft_id);
            return;
        }
        let draft_number = draft_count.get_untracked() + 1;
        let draft = draft_of(draft_number);
        let draft_id = draft.id.clone();
        draft_count.set(draft_number);
        conversations.update(|current| current.insert(0, draft));
        active_id.set(draft_id);
    });
    let name_conversation =
        Callback::new(move |(conversation_id, title_source): (String, String)| {
            let title = title_of(&title_source);
            conversations.update(|current| name_conversation_in(current, &conversation_id, &title));
        });
    let open_navigation = Callback::new(move |()| is_navigation_open.set(true));
    let change_navigation = Callback::new(move |next: bool| is_navigation_open.set(next));

    view! {
        <div class="bg-sidebar text-foreground flex h-dvh min-h-[30rem] w-full md:p-2">
            <aside aria-label="Conversations" class="hidden w-64 shrink-0 pr-2 md:block">
                <ConversationSidebar
                    conversations=listed_conversations
                    active_id=active_id
                    person=&READER
                    on_select=open_conversation
                    on_new_chat=start_new_chat
                />
            </aside>
            <Sheet open=is_navigation_open on_open_change=change_navigation>
                <SheetContent
                    side=SheetSide::Left
                    show_close_button=false
                    class="bg-sidebar w-72 gap-0 p-2"
                >
                    <SheetTitle class="sr-only">"Conversations"</SheetTitle>
                    <ConversationSidebar
                        conversations=listed_conversations
                        active_id=active_id
                        person=&READER
                        on_select=open_conversation
                        on_new_chat=start_new_chat
                    />
                </SheetContent>
            </Sheet>
            <main class=MAIN>
                <For
                    each=move || conversations.get()
                    key=|conversation| conversation.id.clone()
                    let:conversation
                >
                    <ConversationPane
                        conversation=conversation
                        conversations=conversations
                        active_id=active_id
                        on_first_message=name_conversation
                        on_open_navigation=open_navigation
                    />
                </For>
            </main>
        </div>
    }
}
