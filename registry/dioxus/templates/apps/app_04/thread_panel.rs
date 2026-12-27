use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::words::count_of;

use super::composer::Composer;
use super::dom::reveal_later;
use super::message_row::MessageRow;
use super::model::{Message, Place};
use super::parts::TypingNote;
use super::store::Store;

#[component]
pub fn ThreadPanel(store: Store, parent: u32) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let target = use_memo(move || {
        let chat = store.read();
        let last = chat
            .thread
            .and_then(|id| chat.replies_to(id).last().copied());
        chat.found.or(last)
    });
    use_effect(move || {
        if let Some(id) = target() {
            let selector = format!("[data-thread-log] [data-message=\"{id}\"]");
            reveal_later(selector, *should_reduce_motion.peek());
        }
    });

    let chat = store.read();
    let Some(message) = chat.message_of(parent).cloned() else {
        return rsx! {};
    };
    let replies = chat.replies_to(parent);
    let messages: Vec<Message> = replies
        .iter()
        .filter_map(|id| chat.message_of(*id).cloned())
        .collect();
    let count = count_of(replies.len(), "reply", Some("replies"));
    let typing = chat.is_typing(Place::Thread).map(|person| person.name);
    rsx! {
        div { "data-thread-log": "true", class: "min-h-0 flex-1 overflow-y-auto px-1 pt-3 pb-2",
            ul {
                MessageRow { store, message, is_grouped: false }
            }
            p { class: "text-muted-foreground px-3 pt-3 pb-1 text-xs tabular-nums", "{count}" }
            ol { aria_label: "Replies", class: "flex flex-col",
                for reply in messages {
                    MessageRow {
                        key: "{reply.id}",
                        store,
                        is_grouped: chat.follows_same_author(&replies, reply.id),
                        message: reply,
                    }
                }
            }
        }
        div { class: "shrink-0 px-3 pb-3",
            TypingNote { name: typing }
            Composer { store, place: Place::Thread, placeholder: "Reply" }
        }
    }
}
