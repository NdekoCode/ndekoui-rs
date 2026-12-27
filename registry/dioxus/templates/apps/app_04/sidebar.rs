use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, HashIcon, SearchIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::data::{ME, PEOPLE};
use super::dom::{focus_later, hold_typing};
use super::model::{Message, PRESENCES, Room, presence_name_of, preview_of};
use super::parts::{Face, presence_tone_of};
use super::store::{Store, act};

const ROW: &str = "flex w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-md px-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const PROFILE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-lg p-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn show_room(store: Store, id: u32) {
    act(store, |chat| chat.show(id));
    focus_later("[aria-label=\"Back to the channels\"]");
}

fn row_tone_of(is_open: bool, is_unread: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07] font-medium";
    }
    if is_unread {
        return "font-semibold hover:bg-foreground/[0.04]";
    }
    "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground"
}

#[component]
fn RoomRow(store: Store, room: Room) -> Element {
    let id = room.id;
    let is_open = store.read().open == id;
    let is_unread = room.unread > 0;
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-current": is_open.then_some("page"),
                class: cn(&[ROW, "h-9", row_tone_of(is_open, is_unread)]),
                onclick: move |_| show_room(store, id),
                if let Some(person) = room.person {
                    Face { store, person, class: "size-6" }
                } else {
                    HashIcon { class: "text-muted-foreground mx-1 size-4 shrink-0" }
                }
                span { class: "min-w-0 flex-1 truncate", "{room.name}" }
                if is_unread {
                    span { class: "bg-primary text-primary-foreground grid h-4.5 min-w-4.5 place-items-center rounded-full px-1 text-[11px] font-medium tabular-nums",
                        "{room.unread}"
                        span { class: "sr-only", " unread" }
                    }
                }
            }
        }
    }
}

#[component]
fn Profile(store: Store) -> Element {
    let presence = store.read().presence;
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: PROFILE, aria_label: "Change your status, now {presence_name_of(presence)}",
                Face { store, person: ME, class: "size-8" }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", {PEOPLE[ME].name} }
                    span { class: "text-muted-foreground truncate text-xs", {presence_name_of(presence)} }
                }
                ChevronDownIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
            DropdownMenuContent { class: "w-52",
                for choice in PRESENCES {
                    DropdownMenuItem {
                        key: "{presence_name_of(choice)}",
                        onclick: move |_| act(store, |chat| chat.presence = choice),
                        span { class: cn(&["size-2 rounded-full", presence_tone_of(choice)]) }
                        span { class: "flex-1", {presence_name_of(choice)} }
                        if choice == presence {
                            CheckIcon {}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RoomGroup(store: Store, title: &'static str, rooms: Vec<Room>) -> Element {
    rsx! {
        nav { aria_label: title, class: "flex flex-col gap-1",
            h2 { class: "text-muted-foreground px-2 text-xs font-medium", "{title}" }
            ul { class: "flex flex-col gap-px",
                for room in rooms {
                    RoomRow { key: "{room.id}", store, room }
                }
            }
        }
    }
}

#[component]
fn Hits(store: Store) -> Element {
    let chat = store.read();
    let hits: Vec<Message> = chat
        .hits()
        .iter()
        .filter_map(|id| chat.message_of(*id).cloned())
        .collect();
    if hits.is_empty() {
        return rsx! {
            p { class: "text-muted-foreground px-2 py-10 text-center text-[13px] text-balance",
                "No message matches. Try a name or fewer words."
            }
        };
    }
    rsx! {
        ul { aria_label: "Found messages", class: "flex flex-col gap-px",
            for hit in hits {
                li { key: "{hit.id}",
                    button {
                        r#type: "button",
                        class: cn(&[ROW, "hover:bg-foreground/[0.04] items-start py-2"]),
                        onclick: move |_| act(store, |chat| chat.go_to_hit(hit.id)),
                        Avatar { seed: PEOPLE[hit.author].name, class: "size-6 shrink-0" }
                        span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            span { class: "text-muted-foreground truncate text-xs",
                                "{PEOPLE[hit.author].name} in {chat.room_label(hit.room)}"
                            }
                            span { class: "line-clamp-2", {preview_of(&hit)} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar(store: Store) -> Element {
    let query = store.read().query.clone();
    let rooms = store.read().rooms.clone();
    let (direct, channels): (Vec<Room>, Vec<Room>) =
        rooms.into_iter().partition(|room| room.person.is_some());
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Escape {
            act(store, |chat| chat.query = String::new());
        }
    };
    let is_searching = !query.trim().is_empty();
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-4 p-3",
            Profile { store }
            div { role: "search", class: "relative",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    "data-chat-search": "true",
                    aria_label: "Search messages and people",
                    placeholder: "Search messages",
                    class: "ps-8",
                    value: query,
                    on_value_change: move |text: String| act(store, |chat| chat.query = text),
                    onkeydown: press,
                }
            }
            div { class: "-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1",
                if is_searching {
                    Hits { store }
                } else {
                    RoomGroup { store, title: "Channels", rooms: channels }
                    RoomGroup { store, title: "Direct messages", rooms: direct }
                }
            }
        }
    }
}
