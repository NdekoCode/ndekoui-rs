use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{BellIcon, BellOffIcon, CheckCheckIcon, HashIcon};
use ndekoui_gpui::prelude::*;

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

    fn dot(self) -> Look {
        match self {
            Self::Online => Look::new().bg(theme().success),
            Self::Away => Look::new().bg(theme().warning),
            Self::Offline => Look::new().bg(theme().muted_foreground.opacity(0.6)),
        }
    }
}

#[derive(Clone)]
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

fn name_look_of(is_loud: bool, is_muted: bool) -> Look {
    if is_muted {
        return Look::new()
            .text_color(theme().muted_foreground)
            .min_w_0()
            .flex_1()
            .truncate()
            .font_weight(FontWeight::NORMAL)
            .opacity(0.7);
    }
    if is_loud {
        return Look::new()
            .min_w_0()
            .flex_1()
            .truncate()
            .font_weight(FontWeight::SEMIBOLD);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_0()
        .flex_1()
        .truncate()
        .font_weight(FontWeight::NORMAL)
}

fn summary_of(total: u32) -> String {
    match total {
        0 => "All caught up".to_string(),
        1 => "1 unread message".to_string(),
        _ => format!("{total} unread messages"),
    }
}

fn count_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .pointer_events_none()
        .absolute()
        .top_1p5()
        .right_2()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1p5()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("menu-item", |look| look.opacity(0.0))
        .group_hover("menu-item", |look| look.opacity(0.0))
}

fn presence_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().sidebar)
        .absolute()
        .right_neg_0p5()
        .bottom_neg_0p5()
        .size_2()
        .rounded_full()
}

struct RoomMark {
    key: Key,
    room: &'static Room,
}

component!(RoomMark);

impl RoomMark {
    #[track_caller]
    pub fn new(room: &'static Room) -> Self {
        Self {
            key: Key::here(),
            room,
        }
    }
}

impl RenderOnce for RoomMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { room, .. } = self;

        match room.kind {
            RoomKind::Channel => HashIcon::new().into_any_element(),
            RoomKind::Direct(presence) => div()
                .look(Look::new().relative().flex().flex_shrink_0())
                .child(Avatar::new().look(Look::new().size_5()).seed(room.name))
                .child(
                    div()
                        .look(cn([presence_look(), presence.dot()]))
                        .child(div().look(Look::new().sr_only()).child(presence.label())),
                )
                .into_any_element(),
        }
    }
}

struct RoomRow {
    key: Key,
    room: &'static Room,
    active: Signal<&'static str>,
    unread: Signal<Vec<(&'static str, u32)>>,
    muted: Signal<Vec<&'static str>>,
}

component!(RoomRow);

impl RoomRow {
    #[track_caller]
    pub fn new(
        room: &'static Room,
        active: Signal<&'static str>,
        unread: Signal<Vec<(&'static str, u32)>>,
        muted: Signal<Vec<&'static str>>,
    ) -> Self {
        Self {
            key: Key::here(),
            room,
            active,
            unread,
            muted,
        }
    }
}

impl RenderOnce for RoomRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            room,
            active,
            unread,
            muted,
            ..
        } = self;

        let active = active;
        let unread = unread;
        let muted = muted;
        let is_muted = muted.read().contains(&room.id);
        let count = unread_for(&unread.read(), room.id);
        let has_count = count > 0 && !is_muted;
        let open = {
            let active = active.clone();
            let room = room;
            move |_: ClickEvent| {
                active.set(room.id);
                mark_read(&mut unread.write(), room.id);
            }
        };
        SidebarMenuItem::new()
            .child(
                SidebarMenuButton::new()
                    .look(Look::new().pr_9())
                    .is_active(active() == room.id)
                    .on_click(open)
                    .child(RoomMark::new(room))
                    .child(
                        div()
                            .look(name_look_of(has_count, is_muted))
                            .child(room.name),
                    )
                    .when(is_muted, |parent| {
                        parent.child(BellOffIcon::new().look(Look::new().size_3p5()))
                    }),
            )
            .when(has_count, |parent| {
                parent.child(
                    div()
                        .look(count_look())
                        .child(count.to_string())
                        .child(div().look(Look::new().sr_only()).child(" unread")),
                )
            })
            .child(
                SidebarMenuAction::new()
                    .label(format!("{} {}", mute_label_of(is_muted), room.name))
                    .shows_on_hover(true)
                    .pressed(is_muted)
                    .on_click(move |_| {
                        let next = toggled(&muted.peek(), room.id);
                        muted.set(next);
                    })
                    .map(|parent| {
                        if is_muted {
                            return parent.child(BellIcon::new());
                        }
                        parent.child(BellOffIcon::new())
                    }),
            )
    }
}

struct RoomPane {
    key: Key,
    room: &'static Room,
}

roots!(RoomPane);

impl RoomPane {
    #[track_caller]
    pub fn new(room: &'static Room) -> Self {
        Self {
            key: Key::here(),
            room,
        }
    }
}

impl RenderRoots for RoomPane {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { room, .. } = self;

        Roots::new()
            .child(
                PageBar::new().title(room.name).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .hidden()
                                .truncate()
                                .text_xs()
                                .line_height(rems(1.0))
                                .sm(|look| look.block()),
                        )
                        .child(room.topic),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .justify_end()
                            .gap_4()
                            .overflow_y_scroll()
                            .px_4()
                            .pb_5(),
                    )
                    .role(Role::List)
                    .children(room.notes.iter().map(|note| {
                        div()
                            .id(note.text)
                            .look(Look::new().flex().gap_2p5())
                            .child(Avatar::new().look(Look::new().size_7()).seed(note.author))
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(note.author),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_size(px(13.0)))
                                            .child(note.text),
                                    ),
                            )
                    })),
            )
    }
}

pub struct Sidebar15 {
    key: Key,
}

component!(Sidebar15);
ndekoui_gpui::default_new!(Sidebar15);

#[allow(dead_code)]
impl Sidebar15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "general");
        let unread = use_signal(window, cx, first_unread);
        let muted = use_signal(window, cx, || vec!["random"]);
        let total = total_of(&unread.read(), &muted.read());
        let is_quiet = total == 0;
        DemoFrame::new()
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .contained(true)
                    .breakpoint(SidebarBreakpoint::Compact)
                    .child(
                        Sidebar::new()
                            .label("Team rooms")
                            .child(
                                SidebarHeader::new()
                                    .child(BrandRow::new().name("Halden"))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .h_7()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_2()
                                                    .px_2(),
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
                                                    .child(summary_of(total)),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .mr_neg_1(),
                                                    )
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::IconSm)
                                                    .disabled(is_quiet)
                                                    .aria_label("Mark everything as read")
                                                    .on_click({
                                                        let unread = unread.clone();
                                                        move |_| mark_all_read(&mut unread.write())
                                                    })
                                                    .child(CheckCheckIcon::new()),
                                            ),
                                    ),
                            )
                            .child(
                                SidebarContent::new()
                                    .child(
                                        SidebarGroup::new()
                                            .look(Look::new().py_1())
                                            .child(SidebarGroupLabel::new().child("Channels"))
                                            .child(SidebarMenu::new().children(
                                                CHANNELS.iter().map(|room| {
                                                    RoomRow::new(room, active, unread, muted)
                                                        .key(room.id)
                                                }),
                                            )),
                                    )
                                    .child(
                                        SidebarGroup::new()
                                            .look(Look::new().py_1())
                                            .child(
                                                SidebarGroupLabel::new().child("Direct messages"),
                                            )
                                            .child(SidebarMenu::new().children(PEOPLE.iter().map(
                                                |room| {
                                                    RoomRow::new(room, active, unread, muted)
                                                        .key(room.id)
                                                },
                                            ))),
                                    ),
                            ),
                    )
                    .child(
                        SidebarInset::new()
                            .children(RoomPane::new(room_of(active())).roots(window, cx)),
                    ),
            )
            .child(LiveRegion::new().message(summary_of(total)))
    }
}
