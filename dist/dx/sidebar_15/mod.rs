use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, BellOffIcon, CheckCheckIcon, HashIcon};

use crate::components::sidebar_15::parts::demo::{BrandRow, DemoFrame, PageBar};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem,
    SidebarProvider,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Presence {
    Online,
    Away,
    Offline,
}

impl Presence {
    fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Away => "Away",
            Self::Offline => "Offline",
        }
    }

    fn dot(self) -> &'static str {
        match self {
            Self::Online => "bg-success",
            Self::Away => "bg-warning",
            Self::Offline => "bg-muted-foreground/60",
        }
    }
}

struct Note {
    author: &'static str,
    text: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoomKind {
    Channel,
    Direct(Presence),
}

struct Room {
    id: &'static str,
    name: &'static str,
    kind: RoomKind,
    topic: &'static str,
    unread: u32,
    notes: &'static [Note],
}

impl PartialEq for Room {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

static CHANNELS: [Room; 5] = [
    Room {
        id: "general",
        name: "general",
        kind: RoomKind::Channel,
        topic: "News for everyone",
        unread: 0,
        notes: &[
            Note {
                author: "Naomi Adler",
                text: "The store opens at 8 on Monday.",
            },
            Note {
                author: "Ilan Brook",
                text: "I will bring the keys.",
            },
        ],
    },
    Room {
        id: "warehouse",
        name: "warehouse",
        kind: RoomKind::Channel,
        topic: "Stock, parcels and returns",
        unread: 5,
        notes: &[
            Note {
                author: "Rosa Lind",
                text: "Shelf 14 is counted, two boxes missing.",
            },
            Note {
                author: "Ilan Brook",
                text: "One is on the packing table.",
            },
        ],
    },
    Room {
        id: "design",
        name: "design",
        kind: RoomKind::Channel,
        topic: "Catalogue and photos",
        unread: 1,
        notes: &[Note {
            author: "Mika Sorel",
            text: "The autumn cover has a new crop.",
        }],
    },
    Room {
        id: "suppliers",
        name: "suppliers",
        kind: RoomKind::Channel,
        topic: "Calls and price lists",
        unread: 0,
        notes: &[Note {
            author: "Naomi Adler",
            text: "Kestrel moved the call to 13:30.",
        }],
    },
    Room {
        id: "random",
        name: "random",
        kind: RoomKind::Channel,
        topic: "Anything else",
        unread: 12,
        notes: &[Note {
            author: "Mika Sorel",
            text: "Who left a cactus on my desk?",
        }],
    },
];

static PEOPLE: [Room; 4] = [
    Room {
        id: "rosa",
        name: "Rosa Lind",
        kind: RoomKind::Direct(Presence::Online),
        topic: "Photo and studio",
        unread: 2,
        notes: &[
            Note {
                author: "Rosa Lind",
                text: "Can you look at the last three photos?",
            },
            Note {
                author: "Rosa Lind",
                text: "The blue one is my favourite.",
            },
        ],
    },
    Room {
        id: "ilan",
        name: "Ilan Brook",
        kind: RoomKind::Direct(Presence::Online),
        topic: "Warehouse",
        unread: 0,
        notes: &[Note {
            author: "Ilan Brook",
            text: "Thanks for the list.",
        }],
    },
    Room {
        id: "mika",
        name: "Mika Sorel",
        kind: RoomKind::Direct(Presence::Away),
        topic: "Design",
        unread: 0,
        notes: &[Note {
            author: "Mika Sorel",
            text: "Back after lunch.",
        }],
    },
    Room {
        id: "tove",
        name: "Tove Amsel",
        kind: RoomKind::Direct(Presence::Offline),
        topic: "Accounting",
        unread: 0,
        notes: &[Note {
            author: "Tove Amsel",
            text: "The invoices are filed.",
        }],
    },
];

fn room_of(id: &str) -> &'static Room {
    let mut rooms = CHANNELS.iter().chain(PEOPLE.iter());
    let found = rooms.find(|room| room.id == id);
    found.unwrap_or(&CHANNELS[0])
}

fn first_unread() -> Vec<(&'static str, u32)> {
    let rooms = CHANNELS.iter().chain(PEOPLE.iter());
    rooms.map(|room| (room.id, room.unread)).collect()
}

fn unread_for(unread: &[(&'static str, u32)], id: &str) -> u32 {
    let found = unread.iter().find(|(room_id, _)| *room_id == id);
    match found {
        Some((_, count)) => *count,
        None => 0,
    }
}

fn mark_read(unread: &mut [(&'static str, u32)], id: &str) {
    for (room_id, count) in unread.iter_mut() {
        if *room_id == id {
            *count = 0;
        }
    }
}

fn mark_all_read(unread: &mut [(&'static str, u32)]) {
    for (_, count) in unread.iter_mut() {
        *count = 0;
    }
}

fn total_of(unread: &[(&'static str, u32)], muted: &[&'static str]) -> u32 {
    let heard = unread.iter().filter(|(id, _)| !muted.contains(id));
    heard.map(|(_, count)| *count).sum()
}

fn toggled(muted: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let is_muted = muted.contains(&id);
    let mut next = muted.to_vec();
    if is_muted {
        next.retain(|muted_id| *muted_id != id);
        return next;
    }
    next.push(id);
    next
}

fn mute_label_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

fn name_class_of(is_loud: bool, is_muted: bool) -> &'static str {
    if is_muted {
        return "text-muted-foreground min-w-0 flex-1 truncate font-normal opacity-70";
    }
    if is_loud {
        return "min-w-0 flex-1 truncate font-semibold";
    }
    "text-muted-foreground min-w-0 flex-1 truncate font-normal"
}

fn summary_of(total: u32) -> String {
    match total {
        0 => "All caught up".to_string(),
        1 => "1 unread message".to_string(),
        _ => format!("{total} unread messages"),
    }
}

const COUNT: &str = "bg-primary text-primary-foreground pointer-events-none absolute top-1.5 right-2 flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-[11px] font-medium tabular-nums transition-opacity duration-150 group-focus-within/menu-item:opacity-0 group-hover/menu-item:opacity-0 pointer-coarse:right-9 pointer-coarse:opacity-100!";

const PRESENCE: &str = "ring-sidebar absolute -right-0.5 -bottom-0.5 size-2 rounded-full ring-2";

#[component]
fn RoomMark(room: &'static Room) -> Element {
    match room.kind {
        RoomKind::Channel => rsx! {
            HashIcon {}
        },
        RoomKind::Direct(presence) => rsx! {
            span { class: "relative flex shrink-0",
                Avatar { seed: room.name, class: "size-5" }
                span { class: cn(&[PRESENCE, presence.dot()]),
                    span { class: "sr-only", "{presence.label()}" }
                }
            }
        },
    }
}

#[component]
fn RoomRow(
    room: &'static Room,
    active: Signal<&'static str>,
    unread: Signal<Vec<(&'static str, u32)>>,
    muted: Signal<Vec<&'static str>>,
) -> Element {
    let mut active = active;
    let mut unread = unread;
    let mut muted = muted;
    let is_muted = muted.read().contains(&room.id);
    let count = unread_for(&unread.read(), room.id);
    let has_count = count > 0 && !is_muted;
    let open = move |_: MouseEvent| {
        active.set(room.id);
        mark_read(&mut unread.write(), room.id);
    };
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton { is_active: active() == room.id, class: "pr-9", onclick: open,
                RoomMark { room }
                span { class: name_class_of(has_count, is_muted), "{room.name}" }
                if is_muted {
                    BellOffIcon { class: "size-3.5" }
                }
            }
            if has_count {
                span { class: COUNT,
                    "{count}"
                    span { class: "sr-only", " unread" }
                }
            }
            SidebarMenuAction {
                label: "{mute_label_of(is_muted)} {room.name}",
                shows_on_hover: true,
                pressed: is_muted,
                onclick: move |_| {
                    let next = toggled(&muted.peek(), room.id);
                    muted.set(next);
                },
                if is_muted {
                    BellIcon {}
                } else {
                    BellOffIcon {}
                }
            }
        }
    }
}

#[component]
fn RoomPane(room: &'static Room) -> Element {
    rsx! {
        PageBar { title: room.name,
            span { class: "text-muted-foreground hidden truncate text-xs sm:block", "{room.topic}" }
        }
        ul { class: "flex flex-1 flex-col justify-end gap-4 overflow-y-auto px-4 pb-5",
            for note in room.notes.iter() {
                li { key: "{note.text}", class: "flex gap-2.5",
                    Avatar { seed: note.author, class: "size-7" }
                    div { class: "min-w-0",
                        p { class: "text-[13px] font-medium", "{note.author}" }
                        p { class: "text-[13px]", "{note.text}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar15() -> Element {
    let active = use_signal(|| "general");
    let mut unread = use_signal(first_unread);
    let muted = use_signal(|| vec!["random"]);
    let total = total_of(&unread.read(), &muted.read());
    let is_quiet = total == 0;
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Team rooms",
                    SidebarHeader {
                        BrandRow { name: "Halden" }
                        div { class: "flex h-7 items-center justify-between gap-2 px-2",
                            p { class: "text-muted-foreground truncate text-xs", "{summary_of(total)}" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                class: "text-muted-foreground -mr-1",
                                disabled: is_quiet,
                                aria_label: "Mark everything as read",
                                onclick: move |_| mark_all_read(&mut unread.write()),
                                CheckCheckIcon {}
                            }
                        }
                    }
                    SidebarContent {
                        SidebarGroup { class: "py-1",
                            SidebarGroupLabel { "Channels" }
                            SidebarMenu {
                                for room in CHANNELS.iter() {
                                    RoomRow { key: "{room.id}", room, active, unread, muted }
                                }
                            }
                        }
                        SidebarGroup { class: "py-1",
                            SidebarGroupLabel { "Direct messages" }
                            SidebarMenu {
                                for room in PEOPLE.iter() {
                                    RoomRow { key: "{room.id}", room, active, unread, muted }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    RoomPane { room: room_of(active()) }
                }
            }
            LiveRegion { message: summary_of(total) }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
