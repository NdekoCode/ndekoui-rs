use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronLeftIcon, HashIcon};
use ndekoui_gpui::prelude::*;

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

struct RoomHeader {
    key: Key,
    store: Store,
    room: Room,
}

component!(RoomHeader);

impl RoomHeader {
    #[track_caller]
    pub fn new(store: Store, room: Room) -> Self {
        Self {
            key: Key::here(),
            store,
            room,
        }
    }
}

impl RenderOnce for RoomHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, room, .. } = self;

        let topic = topic_of(&room);
        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(3.5))
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .at_container(px(896.0), |look| look.px_5()),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Back to the channels")
                    .on_click({
                        let store = store.clone();
                        move |_| leave_room(store)
                    })
                    .child(ChevronLeftIcon::new()),
            )
            .map(|parent| {
                if let Some(person) = room.person {
                    return parent
                        .child(Face::new(store).look(Look::new().size_7()).person(person));
                }
                parent.child(
                    HashIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
            })
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(room.name.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(topic),
                    ),
            )
    }
}

struct NewDivider {
    key: Key,
}

component!(NewDivider);

impl NewDivider {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NewDivider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().items_center().gap_3().px_3().pt_3())
            .child(div().look(Look::new().bg(theme().primary.opacity(0.3)).h_px().flex_1()))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().primary_ink)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("New since your last visit"),
            )
            .child(div().look(Look::new().bg(theme().primary.opacity(0.3)).h_px().flex_1()))
    }
}

struct LogEntry {
    key: Key,
    store: Store,
    message: Message,
    is_new: bool,
    is_grouped: bool,
}

roots!(LogEntry);

impl LogEntry {
    #[track_caller]
    pub fn new(store: Store, message: Message) -> Self {
        Self {
            key: Key::here(),
            store,
            message,
            is_new: false,
            is_grouped: false,
        }
    }

    pub fn is_new(mut self, is_new: bool) -> Self {
        self.is_new = is_new;
        self
    }

    pub fn is_grouped(mut self, is_grouped: bool) -> Self {
        self.is_grouped = is_grouped;
        self
    }
}

impl RenderRoots for LogEntry {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            store,
            message,
            is_new,
            is_grouped,
            ..
        } = self;

        Roots::new()
            .when(is_new, |parent| parent.child(NewDivider::new()))
            .child(
                MessageRow::new(store, message)
                    .is_grouped(is_grouped)
                    .has_thread(true),
            )
    }
}

pub struct Conversation {
    key: Key,
    store: Store,
}

roots!(Conversation);

#[allow(dead_code)]
impl Conversation {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderRoots for Conversation {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { store, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let target = use_memo(window, cx, {
            let store = store.clone();
            move || {
                let chat = store.read();
                let last = chat.room_messages().last().copied();
                let found = chat.found.filter(|_| chat.thread.is_none());
                (chat.open, found.or(last))
            }
        });
        use_effect(window, cx, move || {
            let (_, message) = target();
            if let Some(id) = message {
                let selector = format!("[data-room-log] [data-message=\"{id}\"]");
                reveal_later(selector, *should_reduce_motion.peek());
            }
        });

        let chat = store.read();
        let Some(room) = chat.room().cloned() else {
            return Roots::new();
        };
        let ids = chat.room_messages();
        let messages: Vec<Message> = ids
            .iter()
            .filter_map(|id| chat.message_of(*id).cloned())
            .collect();
        let typing = chat.is_typing(Place::Room).map(|person| person.name);
        let label = chat.room_label(room.id);
        Roots::new()
            .child(RoomHeader::new(store, room))
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .min_h_full()
                                    .w_full()
                                    .max_w(rems(48.0))
                                    .flex_col()
                                    .justify_end()
                                    .px_1()
                                    .pt_6()
                                    .pb_1()
                                    .at_container(px(896.0), |look| look.px_3()),
                            )
                            .child(
                                html::tag()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .data("room-log", true)
                                    .aria_label(format!("Messages in {label}"))
                                    .children(messages.into_iter().flat_map(|message| {
                                        LogEntry::new(store, message.clone())
                                            .key(message.id.to_string())
                                            .is_new(chat.new_from == Some(message.id))
                                            .is_grouped(chat.follows_same_author(&ids, message.id))
                                            .roots(window, cx)
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_shrink_0()
                            .px_3()
                            .pb_3(),
                    )
                    .child(TypingNote::new().when_some(typing, |parent, name| parent.name(name)))
                    .child(
                        Composer::new(store, Place::Room).placeholder(format!("Message {label}")),
                    ),
            )
    }
}
