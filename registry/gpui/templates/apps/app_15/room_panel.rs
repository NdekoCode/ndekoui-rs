use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::{LogInIcon, PhoneIcon, SendIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::focus_later;
use super::face::Face;
use super::model::{Office, Room, Talk, room_of};

pub fn close_room(office: Signal<Office>) {
    let selected = office.peek().selected;
    let Some(id) = selected else {
        return;
    };
    office.write().close();
    let name = room_of(id).name;
    focus_later(format!("[data-room=\"{name}\"]"));
}

struct RoomAction {
    key: Key,
    room: Room,
    office: Signal<Office>,
}

component!(RoomAction);

impl RoomAction {
    #[track_caller]
    pub fn new(room: Room, office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            room,
            office,
        }
    }
}

impl RenderOnce for RoomAction {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { room, office, .. } = self;

        let office = office;
        let is_mine = office.read().my_room == room.id;
        let is_full = office.read().is_full(&room);
        let is_knocking = office.read().knock.is_some();
        let is_calling = office.read().call.is_some();
        if !is_mine && is_knocking {
            return div()
                .look(Look::new().flex().items_center().gap_2())
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().text_size(px(13.0)))
                        .child("Waiting for an answer"),
                )
                .child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| office.write().stop_knocking())
                        .child("Stop waiting"),
                )
                .into_any_element();
        }
        if !is_mine {
            return Button::new()
                .disabled(is_full)
                .on_click({
                    let room = room.clone();
                    move |_| office.write().enter(room.id)
                })
                .child(LogInIcon::new())
                .map(|parent| {
                    if is_full {
                        return parent.child("Room is full");
                    }
                    parent.child(format!("Go to {}", room.name))
                })
                .into_any_element();
        }
        if room.is_quiet() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Calls are off in this room, messages still work.")
                .into_any_element();
        }
        if is_calling {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().primary_ink)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child("You are in the call")
                .into_any_element();
        }
        Button::new()
            .on_click(move |_| office.write().join_call())
            .child(PhoneIcon::new())
            .child("Join the call")
            .into_any_element()
    }
}

struct TalkLine {
    key: Key,
    talk: Talk,
}

component!(TalkLine);

impl TalkLine {
    #[track_caller]
    pub fn new(talk: Talk) -> Self {
        Self {
            key: Key::here(),
            talk,
        }
    }
}

impl RenderOnce for TalkLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { talk, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(0.25)).opacity(0.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(talk.who),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)))
                    .child(talk.text.clone()),
            )
    }
}

struct RoomTalk {
    key: Key,
    room: Room,
    office: Signal<Office>,
}

component!(RoomTalk);

impl RoomTalk {
    #[track_caller]
    pub fn new(room: Room, office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            room,
            office,
        }
    }
}

impl RenderOnce for RoomTalk {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { room, office, .. } = self;

        let office = office;
        let talks = office.read().talks_in(room.id);
        let is_mine = office.read().my_room == room.id;
        let is_typing = is_mine && office.read().has_company_typing();
        let draft = office.read().draft.clone();
        let is_blank = draft.trim().is_empty();
        let send = {
            let office = office.clone();
            move |_: FormEvent| {
                prevent_default();
                office.write().send();
            }
        };
        div()
            .look(Look::new().flex().min_h_0().flex_1().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Messages")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Said in this room"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_24()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .overflow_y_scroll(),
                    )
                    .role(Role::List)
                    .when(talks.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child("Nothing yet today."),
                        )
                    })
                    .children(
                        talks
                            .into_iter()
                            .map(|talk| TalkLine::new(talk.clone()).key(talk.id.to_string())),
                    )
                    .when(is_typing, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Someone is typing"),
                        )
                    }),
            )
            .when(is_mine, |parent| {
                parent.child(control::form(
                    send,
                    html::tag()
                        .look(Look::new().flex().gap_1p5())
                        .on_key_down(move |_: KeyDownEvent| stop_propagation())
                        .child(
                            Input::new()
                                .aria_label("Write to the room")
                                .placeholder("Write to the room")
                                .value(draft)
                                .on_value_change(move |text: String| {
                                    office.write().draft = text;
                                }),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Icon)
                                .disabled(is_blank)
                                .aria_label("Send")
                                .child(SendIcon::new()),
                        ),
                ))
            })
    }
}

pub struct RoomPanel {
    key: Key,
    room: Room,
    office: Signal<Office>,
}

component!(RoomPanel);

#[allow(dead_code)]
impl RoomPanel {
    #[track_caller]
    pub fn new(room: Room, office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            room,
            office,
        }
    }
}

impl RenderOnce for RoomPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { room, office, .. } = self;

        let people = office.read().people_in(room.id);
        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .min_h_0()
                    .flex_col()
                    .gap_4()
                    .p_4(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(room.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(room.hint),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Close the room details")
                            .on_click({
                                let office = office.clone();
                                move |_| close_room(office)
                            })
                            .child(XIcon::new()),
                    ),
            )
            .child(RoomAction::new(room, office))
            .when(!people.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .max_h(rems(11.0))
                                .flex_col()
                                .gap_2p5()
                                .overflow_y_scroll(),
                        )
                        .role(Role::List)
                        .aria_label("People in this room")
                        .children(people.into_iter().map(|person| {
                            div()
                                .id(person.id.to_string())
                                .look(Look::new().flex().items_center().gap_2p5())
                                .child(Face::new(person.status).name(person.name))
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(person.name),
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
                                                .child(format!(
                                                    "{}, {}",
                                                    person.status.label(),
                                                    person.doing
                                                )),
                                        ),
                                )
                        })),
                )
            })
            .child(RoomTalk::new(room, office))
    }
}
