use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;

use super::composer::Composer;
use super::dom::reveal_later;
use super::message_row::MessageRow;
use super::model::{Message, Place};
use super::parts::TypingNote;
use super::store::Store;

pub struct ThreadPanel {
    key: Key,
    store: Store,
    parent: u32,
}

roots!(ThreadPanel);

#[allow(dead_code)]
impl ThreadPanel {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            parent: 0,
        }
    }

    pub fn parent(mut self, parent: u32) -> Self {
        self.parent = parent;
        self
    }
}

impl RenderRoots for ThreadPanel {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { store, parent, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let target = use_memo(window, cx, {
            let store = store.clone();
            move || {
                let chat = store.read();
                let last = chat
                    .thread
                    .and_then(|id| chat.replies_to(id).last().copied());
                chat.found.or(last)
            }
        });
        use_effect(window, cx, move || {
            if let Some(id) = target() {
                let selector = format!("[data-thread-log] [data-message=\"{id}\"]");
                reveal_later(selector, *should_reduce_motion.peek());
            }
        });

        let chat = store.read();
        let Some(message) = chat.message_of(parent).cloned() else {
            return Roots::new();
        };
        let replies = chat.replies_to(parent);
        let messages: Vec<Message> = replies
            .iter()
            .filter_map(|id| chat.message_of(*id).cloned())
            .collect();
        let count = count_of(replies.len(), "reply", Some("replies"));
        let typing = chat.is_typing(Place::Thread).map(|person| person.name);
        Roots::new()
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_1()
                            .pt_3()
                            .pb_2(),
                    )
                    .data("thread-log", true)
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::List)
                            .child(MessageRow::new(store, message).is_grouped(false)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_3()
                                    .pt_3()
                                    .pb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .aria_label("Replies")
                            .children(messages.into_iter().map(|reply| {
                                MessageRow::new(store, reply.clone())
                                    .key(reply.id.to_string())
                                    .is_grouped(chat.follows_same_author(&replies, reply.id))
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex_shrink_0().px_3().pb_3())
                    .child(TypingNote::new().when_some(typing, |parent, name| parent.name(name)))
                    .child(Composer::new(store, Place::Thread).placeholder("Reply")),
            )
    }
}
