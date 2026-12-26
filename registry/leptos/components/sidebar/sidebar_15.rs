use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, BellOffIcon, CheckCheckIcon, HashIcon};

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageBar};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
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
fn RoomMark(room: &'static Room) -> impl IntoView {
    match room.kind {
        RoomKind::Channel => view! { <HashIcon /> }.into_any(),
        RoomKind::Direct(presence) => view! {
            <span class="relative flex shrink-0">
                <Avatar seed=room.name class="size-5" />
                <span class=cn(&[PRESENCE, presence.dot()])>
                    <span class="sr-only">{presence.label()}</span>
                </span>
            </span>
        }
        .into_any(),
    }
}

#[component]
fn RoomRow(
    room: &'static Room,
    active: RwSignal<&'static str>,
    unread: RwSignal<Vec<(&'static str, u32)>>,
    muted: RwSignal<Vec<&'static str>>,
) -> impl IntoView {
    let is_active = Signal::derive(move || active.get() == room.id);
    let is_muted = Signal::derive(move || muted.with(|muted| muted.contains(&room.id)));
    let count = Signal::derive(move || unread.with(|unread| unread_for(unread, room.id)));
    let has_count = Signal::derive(move || count.get() > 0 && !is_muted.get());
    let open = move |_: ev::MouseEvent| {
        active.set(room.id);
        unread.update(|unread| mark_read(unread, room.id));
    };
    let toggle_mute = move |_: ev::MouseEvent| {
        muted.update(|muted| *muted = toggled(muted, room.id));
    };
    let mute_label = Signal::derive(move || {
        let action = mute_label_of(is_muted.get());
        format!("{action} {}", room.name)
    });
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton is_active=is_active class="pr-9" on_click=open>
                <RoomMark room=room />
                <span class=move || name_class_of(has_count.get(), is_muted.get())>
                    {room.name}
                </span>
                <Show when=move || is_muted.get()>
                    <BellOffIcon class="size-3.5" />
                </Show>
            </SidebarMenuButton>
            <Show when=move || has_count.get()>
                <span class=COUNT>
                    {move || count.get()} <span class="sr-only">" unread"</span>
                </span>
            </Show>
            <SidebarMenuAction
                label=mute_label
                shows_on_hover=true
                pressed=is_muted
                on_click=toggle_mute
            >
                <Show when=move || is_muted.get() fallback=|| view! { <BellOffIcon /> }>
                    <BellIcon />
                </Show>
            </SidebarMenuAction>
        </SidebarMenuItem>
    }
}

#[component]
fn RoomPane(room: &'static Room) -> impl IntoView {
    let notes = room.notes.iter().map(|note| {
        view! {
            <li class="flex gap-2.5">
                <Avatar seed=note.author class="size-7" />
                <div class="min-w-0">
                    <p class="text-[13px] font-medium">{note.author}</p>
                    <p class="text-[13px]">{note.text}</p>
                </div>
            </li>
        }
    });
    view! {
        <PageBar title=room.name>
            <span class="text-muted-foreground hidden truncate text-xs sm:block">{room.topic}</span>
        </PageBar>
        <ul class="flex flex-1 flex-col justify-end gap-4 overflow-y-auto px-4 pb-5">
            {notes.collect_view()}
        </ul>
    }
}

#[component]
pub fn Sidebar15() -> impl IntoView {
    let active = RwSignal::new("general");
    let unread = RwSignal::new(first_unread());
    let muted = RwSignal::new(vec!["random"]);
    let total = Memo::new(move |_| {
        let muted = muted.get();
        unread.with(|unread| total_of(unread, &muted))
    });
    let summary = Signal::derive(move || summary_of(total.get()));
    let is_quiet = Signal::derive(move || total.get() == 0);
    let read_all = move |_: ev::MouseEvent| unread.update(|unread| mark_all_read(unread));
    let room_rows = move |rooms: &'static [Room]| {
        let rows = rooms.iter().map(move |room| {
            view! { <RoomRow room=room active=active unread=unread muted=muted /> }
        });
        rows.collect_view()
    };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Team rooms">
                    <SidebarHeader>
                        <BrandRow name="Halden" />
                        <div class="flex h-7 items-center justify-between gap-2 px-2">
                            <p class="text-muted-foreground truncate text-xs">
                                {move || summary.get()}
                            </p>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                class="text-muted-foreground -mr-1"
                                disabled=is_quiet
                                attr:aria-label="Mark everything as read"
                                on_click=read_all
                            >
                                <CheckCheckIcon />
                            </Button>
                        </div>
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup class="py-1">
                            <SidebarGroupLabel>"Channels"</SidebarGroupLabel>
                            <SidebarMenu>{room_rows(&CHANNELS)}</SidebarMenu>
                        </SidebarGroup>
                        <SidebarGroup class="py-1">
                            <SidebarGroupLabel>"Direct messages"</SidebarGroupLabel>
                            <SidebarMenu>{room_rows(&PEOPLE)}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                </Sidebar>
                <SidebarInset>
                    {move || view! { <RoomPane room=room_of(active.get()) /> }}
                </SidebarInset>
            </SidebarProvider>
            <LiveRegion message=summary />
        </DemoFrame>
    }
}
