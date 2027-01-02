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

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::conversation_list::ConversationSidebar;
use self::conversation_view::ConversationView;
use self::data::{
    Conversation, NEW_CHAT_REPLIES, NEW_CHAT_TITLE, READER, TITLE_WORD_LIMIT, seed_conversations,
};

fn pane_look(is_hidden: bool) -> Look {
    let look = Look::new().flex().min_h_0().flex_1().flex_col();
    if is_hidden {
        return look.hidden();
    }
    look
}

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .md(|look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn title_of(text: &str) -> String {
    let words = text.split_whitespace();
    let shown: Vec<&str> = words.take(TITLE_WORD_LIMIT).collect();
    shown.join(" ")
}

fn listed_of(conversations: &[Conversation]) -> Vec<Conversation> {
    let listed = conversations
        .iter()
        .filter(|conversation| !conversation.is_draft);
    listed.cloned().collect()
}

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

fn panes_of(conversations: &[Conversation], active_id: &str) -> Vec<(Conversation, bool)> {
    let mut panes = Vec::new();
    for conversation in conversations {
        let is_hidden = conversation.id != active_id;
        panes.push((conversation.clone(), is_hidden));
    }
    panes
}

pub struct Application05 {
    key: Key,
}

component!(Application05);
ndekoui_gpui::default_new!(Application05);

#[allow(dead_code)]
impl Application05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let conversations = use_signal(window, cx, seed_conversations);
        let active_id = use_signal(window, cx, || first_id_of(&conversations.peek()));
        let draft_count = use_signal(window, cx, || 0_usize);
        let is_navigation_open = use_signal(window, cx, || false);
        let listed_conversations = listed_of(&conversations.read());
        let current_id = active_id();
        let panes = panes_of(&conversations.read(), &current_id);

        let open_conversation = use_callback(window, cx, {
            let active_id = active_id.clone();
            let is_navigation_open = is_navigation_open.clone();
            move |conversation_id: String| {
                active_id.set(conversation_id);
                is_navigation_open.set(false);
            }
        });
        let start_new_chat = use_callback(window, cx, {
            let conversations = conversations.clone();
            let is_navigation_open = is_navigation_open.clone();
            move |()| {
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
            }
        });
        let name_conversation = use_callback(
            window,
            cx,
            move |(conversation_id, title_source): (String, String)| {
                let title = title_of(&title_source);
                conversations
                    .with_mut(|current| name_conversation_in(current, &conversation_id, &title));
            },
        );
        let open_navigation = use_callback(window, cx, {
            let is_navigation_open = is_navigation_open.clone();
            move |()| is_navigation_open.set(true)
        });

        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(30.0))
                    .w_full()
                    .md(|look| look.p_2()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .w_64()
                            .flex_shrink_0()
                            .pr_2()
                            .md(|look| look.block()),
                    )
                    .role(Role::Complementary)
                    .aria_label("Conversations")
                    .child(
                        ConversationSidebar::new(listed_conversations.clone(), &READER)
                            .active_id(current_id.clone())
                            .on_select({
                                let open_conversation = open_conversation.clone();
                                move |event| open_conversation.call(event)
                            })
                            .on_new_chat({
                                let start_new_chat = start_new_chat.clone();
                                move |event| start_new_chat.call(event)
                            }),
                    ),
            )
            .child(
                Sheet::new()
                    .open(is_navigation_open())
                    .on_open_change(move |next: bool| is_navigation_open.set(next))
                    .child(
                        SheetContent::new()
                            .look(Look::new().bg(theme().sidebar).w_72().gap_0().p_2())
                            .side(SheetSide::Left)
                            .show_close_button(false)
                            .child(
                                SheetTitle::new()
                                    .look(Look::new().sr_only())
                                    .child("Conversations"),
                            )
                            .child(
                                ConversationSidebar::new(listed_conversations, &READER)
                                    .active_id(current_id)
                                    .on_select(move |event| open_conversation.call(event))
                                    .on_new_chat(move |event| start_new_chat.call(event)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(main_look())
                    .role(Role::Main)
                    .children(panes.into_iter().map(|(conversation, is_hidden)| {
                        div()
                            .id(conversation.id.clone())
                            .look(pane_look(is_hidden))
                            .children(
                                ConversationView::new(conversation.clone())
                                    .on_first_message({
                                        let name_conversation = name_conversation.clone();
                                        move |event| name_conversation.call(event)
                                    })
                                    .on_open_navigation({
                                        let open_navigation = open_navigation.clone();
                                        move |event| open_navigation.call(event)
                                    })
                                    .roots(window, cx),
                            )
                    })),
            )
    }
}
