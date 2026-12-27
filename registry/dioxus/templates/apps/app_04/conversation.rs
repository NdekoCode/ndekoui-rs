use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, HashIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::composer::Composer;
use super::data::PEOPLE;
use super::dom::{focus_later, reveal_later};
use super::message_row::MessageRow;
use super::model::{Message, Place, Room};
use super::parts::{Face, TypingNote};
use super::store::{Store, act};

fn topic_of(room: &Room) -> &'static str {
    let Some(person) = room.person else {
        return room.topic;
    };
    PEOPLE[person].role
}

fn leave_room(store: Store) {
    act(store, |chat| chat.is_chatting = false);
    focus_later("[aria-label=\"Channels and people\"] [aria-current=\"page\"]");
}

#[component]
fn RoomHeader(store: Store, room: Room) -> Element {
    let topic = topic_of(&room);
    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-2 px-3 @4xl:px-5",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "@4xl:hidden",
                aria_label: "Back to the channels",
                onclick: move |_| leave_room(store),
                ChevronLeftIcon {}
            }
            if let Some(person) = room.person {
                Face { store, person, class: "size-7" }
            } else {
                HashIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
            div { class: "min-w-0 flex-1",
                h1 { class: "truncate text-sm font-semibold", "{room.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{topic}" }
            }
        }
    }
}

#[component]
fn NewDivider() -> Element {
    rsx! {
        li { class: "flex items-center gap-3 px-3 pt-3",
            span { class: "bg-primary/30 h-px flex-1" }
            span { class: "text-primary-ink text-xs font-medium", "New since your last visit" }
            span { class: "bg-primary/30 h-px flex-1" }
        }
    }
}

#[component]
fn LogEntry(store: Store, message: Message, is_new: bool, is_grouped: bool) -> Element {
    rsx! {
        if is_new {
            NewDivider {}
        }
        MessageRow { store, message, is_grouped, has_thread: true }
    }
}

#[component]
pub fn Conversation(store: Store) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let target = use_memo(move || {
        let chat = store.read();
        let last = chat.room_messages().last().copied();
        let found = chat.found.filter(|_| chat.thread.is_none());
        (chat.open, found.or(last))
    });
    use_effect(move || {
        let (_, message) = target();
        if let Some(id) = message {
            let selector = format!("[data-room-log] [data-message=\"{id}\"]");
            reveal_later(selector, *should_reduce_motion.peek());
        }
    });

    let chat = store.read();
    let Some(room) = chat.room().cloned() else {
        return rsx! {};
    };
    let ids = chat.room_messages();
    let messages: Vec<Message> = ids
        .iter()
        .filter_map(|id| chat.message_of(*id).cloned())
        .collect();
    let typing = chat.is_typing(Place::Room).map(|person| person.name);
    let label = chat.room_label(room.id);
    rsx! {
        RoomHeader { store, room }
        div { class: "min-h-0 flex-1 overflow-y-auto",
            div { class: "mx-auto flex min-h-full w-full max-w-3xl flex-col justify-end px-1 pt-6 pb-1 @4xl:px-3",
                ol { "data-room-log": "true", aria_label: "Messages in {label}", class: "flex flex-col",
                    for message in messages {
                        LogEntry {
                            key: "{message.id}",
                            store,
                            is_new: chat.new_from == Some(message.id),
                            is_grouped: chat.follows_same_author(&ids, message.id),
                            message,
                        }
                    }
                }
            }
        }
        div { class: "mx-auto w-full max-w-3xl shrink-0 px-3 pb-3",
            TypingNote { name: typing }
            Composer { store, place: Place::Room, placeholder: "Message {label}" }
        }
    }
}
