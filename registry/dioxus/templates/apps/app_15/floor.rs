use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CoffeeIcon, LeafIcon, LockIcon, PhoneIcon, VolumeXIcon};

use super::data::ROOMS;
use super::face::Face;
use super::model::{ME, Office, Room, RoomId, people_text_of};

const ROOM: &str = "bg-card focus-visible:ring-ring/25 flex cursor-pointer flex-col items-start gap-2 overflow-hidden rounded-xl p-3 text-left outline-none transition-[background-color,box-shadow] duration-200 focus-visible:ring-[3px] @3xl/floor:absolute @3xl/floor:top-(--y) @3xl/floor:left-(--x) @3xl/floor:h-(--h) @3xl/floor:w-(--w)";

const PERSON: &str = "transition-[opacity,scale] duration-300 starting:scale-75 starting:opacity-0 motion-reduce:transition-none";

fn room_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "ring-primary shadow-[0_1px_2px_rgb(0_0_0/0.04)] ring-2";
    }
    "hairline-ring ring-border hover:bg-foreground/[0.02]"
}

#[component]
fn RoomGlyph(id: RoomId) -> Element {
    match id {
        RoomId::Library => rsx! {
            VolumeXIcon {}
        },
        RoomId::Focus => rsx! {
            LockIcon {}
        },
        RoomId::Kitchen => rsx! {
            CoffeeIcon {}
        },
        RoomId::Garden => rsx! {
            LeafIcon {}
        },
        _ => rsx! {},
    }
}

#[component]
fn RoomTile(room: Room, office: Signal<Office>) -> Element {
    let mut office = office;
    let people = office.read().people_in(room.id);
    let count = office.read().head_count(room.id);
    let is_mine = office.read().my_room == room.id;
    let is_selected = office.read().selected == Some(room.id);
    let status = office.read().status;
    let has_call = is_mine && office.read().call.is_some();
    rsx! {
        button {
            r#type: "button",
            "data-room": room.name,
            style: room.style(),
            aria_pressed: "{is_selected}",
            onclick: move |_| office.write().select(room.id),
            class: cn(&[ROOM, room_look_of(is_selected)]),
            span { class: "flex w-full items-center gap-1.5 text-[13px] font-medium",
                span { class: "truncate", "{room.name}" }
                span { "aria-hidden": "true", class: "text-muted-foreground [&_svg]:size-3.5",
                    RoomGlyph { id: room.id }
                }
                if has_call {
                    PhoneIcon { class: "text-primary-ink ml-auto size-3.5" }
                }
            }
            span { class: "text-muted-foreground -mt-2 text-xs tabular-nums", "{people_text_of(count)}" }
            span { class: "flex flex-wrap gap-1.5 @3xl/floor:my-auto",
                if is_mine {
                    span { class: cn(&["ring-primary rounded-full ring-2", PERSON]),
                        Face { name: ME, status, class: "size-9" }
                    }
                }
                for person in people {
                    span { key: "{person.id}", title: person.name, class: PERSON,
                        Face { name: person.name, status: person.status, class: "size-9" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Floor(office: Signal<Office>) -> Element {
    rsx! {
        div { class: "@container/floor min-h-0 flex-1 overflow-y-auto p-3",
            div { role: "group", aria_label: "Floor plan", class: "relative grid gap-2 @lg/floor:grid-cols-2 @3xl/floor:block @3xl/floor:h-full @3xl/floor:min-h-[30rem]",
                for room in ROOMS {
                    RoomTile { key: "{room.name}", room, office }
                }
            }
        }
    }
}
