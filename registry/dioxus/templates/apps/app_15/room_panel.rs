use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LogInIcon, PhoneIcon, SendIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::focus_later;
use super::face::Face;
use super::model::{Office, Room, Talk, room_of};

pub fn close_room(mut office: Signal<Office>) {
    let selected = office.peek().selected;
    let Some(id) = selected else {
        return;
    };
    office.write().close();
    let name = room_of(id).name;
    focus_later(format!("[data-room=\"{name}\"]"));
}

#[component]
fn RoomAction(room: Room, office: Signal<Office>) -> Element {
    let mut office = office;
    let is_mine = office.read().my_room == room.id;
    let is_full = office.read().is_full(&room);
    let is_knocking = office.read().knock.is_some();
    let is_calling = office.read().call.is_some();
    if !is_mine && is_knocking {
        return rsx! {
            div { class: "flex items-center gap-2",
                p { class: "min-w-0 flex-1 text-[13px]", "Waiting for an answer" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| office.write().stop_knocking(),
                    "Stop waiting"
                }
            }
        };
    }
    if !is_mine {
        return rsx! {
            Button {
                disabled: is_full,
                onclick: move |_| office.write().enter(room.id),
                LogInIcon {}
                if is_full {
                    "Room is full"
                } else {
                    "Go to {room.name}"
                }
            }
        };
    }
    if room.is_quiet() {
        return rsx! {
            p { class: "text-muted-foreground text-xs", "Calls are off in this room, messages still work." }
        };
    }
    if is_calling {
        return rsx! {
            p { class: "text-primary-ink text-[13px] font-medium", "You are in the call" }
        };
    }
    rsx! {
        Button { onclick: move |_| office.write().join_call(),
            PhoneIcon {}
            "Join the call"
        }
    }
}

#[component]
fn TalkLine(talk: Talk) -> Element {
    rsx! {
        li { class: "flex flex-col transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            span { class: "text-muted-foreground text-xs", "{talk.who}" }
            span { class: "text-[13px] wrap-anywhere", "{talk.text}" }
        }
    }
}

#[component]
fn RoomTalk(room: Room, office: Signal<Office>) -> Element {
    let mut office = office;
    let talks = office.read().talks_in(room.id);
    let is_mine = office.read().my_room == room.id;
    let is_typing = is_mine && office.read().has_company_typing();
    let draft = office.read().draft.clone();
    let is_blank = draft.trim().is_empty();
    let send = move |event: FormEvent| {
        event.prevent_default();
        office.write().send();
    };
    rsx! {
        section { "aria-label": "Messages", class: "flex min-h-0 flex-1 flex-col gap-3",
            h3 { class: "text-muted-foreground text-xs font-medium", "Said in this room" }
            ul { "aria-live": "polite", class: "flex min-h-24 flex-1 flex-col gap-3 overflow-y-auto",
                if talks.is_empty() {
                    li { class: "text-muted-foreground text-[13px]", "Nothing yet today." }
                }
                for talk in talks {
                    TalkLine { key: "{talk.id}", talk }
                }
                if is_typing {
                    li { class: "text-muted-foreground text-xs", "Someone is typing" }
                }
            }
            if is_mine {
                form {
                    onsubmit: send,
                    onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                    class: "flex gap-1.5",
                    Input {
                        aria_label: "Write to the room",
                        placeholder: "Write to the room",
                        autocomplete: "off",
                        value: draft,
                        on_value_change: move |text: String| office.write().draft = text,
                    }
                    Button {
                        r#type: "submit",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        disabled: is_blank,
                        aria_label: "Send",
                        SendIcon {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn RoomPanel(room: Room, office: Signal<Office>) -> Element {
    let people = office.read().people_in(room.id);
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-4 p-4",
            div { class: "flex items-start gap-2",
                div { class: "min-w-0 flex-1",
                    h2 { class: "truncate text-base font-semibold", "{room.name}" }
                    p { class: "text-muted-foreground text-xs", "{room.hint}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Close the room details",
                    onclick: move |_| close_room(office),
                    XIcon {}
                }
            }
            RoomAction { room, office }
            if !people.is_empty() {
                ul { "aria-label": "People in this room", class: "flex max-h-44 flex-col gap-2.5 overflow-y-auto",
                    for person in people {
                        li { key: "{person.id}", class: "flex items-center gap-2.5",
                            Face { name: person.name, status: person.status }
                            div { class: "min-w-0 flex-1",
                                p { class: "truncate text-[13px] font-medium", "{person.name}" }
                                p { class: "text-muted-foreground truncate text-xs", "{person.status.label()}, {person.doing}" }
                            }
                        }
                    }
                }
            }
            RoomTalk { room, office }
        }
    }
}
