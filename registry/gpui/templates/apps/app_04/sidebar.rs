use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, HashIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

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

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn profile_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn show_room(store: Store, id: u32) {
    act(store, |chat| chat.show(id));
    focus_later("[aria-label=\"Back to the channels\"]");
}

fn row_tone_of(is_open: bool, is_unread: bool) -> Look {
    if is_open {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .font_weight(FontWeight::MEDIUM);
    }
    if is_unread {
        return Look::new()
            .font_weight(FontWeight::SEMIBOLD)
            .hover(|look| look.bg(theme().foreground.opacity(0.04)));
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .text_color(theme().foreground)
        })
}

struct RoomRow {
    key: Key,
    store: Store,
    room: Room,
}

component!(RoomRow);

impl RoomRow {
    #[track_caller]
    pub fn new(store: Store, room: Room) -> Self {
        Self {
            key: Key::here(),
            store,
            room,
        }
    }
}

impl RenderOnce for RoomRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, room, .. } = self;

        let id = room.id;
        let is_open = store.read().open == id;
        let is_unread = room.unread > 0;
        div().child(
            html::button()
                .look(cn([
                    row_look(),
                    Look::new().h_9(),
                    row_tone_of(is_open, is_unread),
                ]))
                .when(is_open, |parent| parent.aria_current("page"))
                .on_click({
                    let store = store.clone();
                    move |_| show_room(store, id)
                })
                .map(|parent| {
                    if let Some(person) = room.person {
                        return parent
                            .child(Face::new(store).look(Look::new().size_6()).person(person));
                    }
                    parent.child(
                        HashIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .mx_1()
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                })
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().truncate())
                        .child(room.name.clone()),
                )
                .when(is_unread, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary)
                                    .text_color(theme().primary_foreground)
                                    .h(rems(1.125))
                                    .min_w(rems(1.125))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .px_1()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(room.unread.to_string())
                            .child(div().look(Look::new().sr_only()).child(" unread")),
                    )
                }),
        )
    }
}

struct Profile {
    key: Key,
    store: Store,
}

component!(Profile);

impl Profile {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Profile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let presence = store.read().presence;
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(profile_look())
                    .aria_label(format!(
                        "Change your status, now {}",
                        presence_name_of(presence)
                    ))
                    .child(Face::new(store).look(Look::new().size_8()).person(ME))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(PEOPLE[ME].name),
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
                                    .child(presence_name_of(presence)),
                            ),
                    )
                    .child(
                        ChevronDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .children(PRESENCES.into_iter().map(|choice| {
                        DropdownMenuItem::new()
                            .key(presence_name_of(choice))
                            .on_click({
                                let choice = choice.clone();
                                let store = store.clone();
                                move |_| act(store, |chat| chat.presence = choice)
                            })
                            .child(div().look(cn([
                                Look::new().size_2().rounded_full(),
                                presence_tone_of(choice),
                            ])))
                            .child(
                                div()
                                    .look(Look::new().flex_1())
                                    .child(presence_name_of(choice)),
                            )
                            .when(choice == presence, |parent| parent.child(CheckIcon::new()))
                    })),
            )
    }
}

struct RoomGroup {
    key: Key,
    store: Store,
    title: &'static str,
    rooms: Vec<Room>,
}

component!(RoomGroup);

impl RoomGroup {
    #[track_caller]
    pub fn new(store: Store, rooms: Vec<Room>) -> Self {
        Self {
            key: Key::here(),
            store,
            title: "",
            rooms,
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }
}

impl RenderOnce for RoomGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            title,
            rooms,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_1())
            .role(Role::Navigation)
            .aria_label(title)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .children(
                        rooms
                            .into_iter()
                            .map(|room| RoomRow::new(store, room.clone()).key(room.id.to_string())),
                    ),
            )
    }
}

struct Hits {
    key: Key,
    store: Store,
}

component!(Hits);

impl Hits {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Hits {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let chat = store.read();
        let hits: Vec<Message> = chat
            .hits()
            .iter()
            .filter_map(|id| chat.message_of(*id).cloned())
            .collect();
        if hits.is_empty() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .px_2()
                        .py_10()
                        .text_center()
                        .text_size(px(13.0))
                        .balance(),
                )
                .child("No message matches. Try a name or fewer words.")
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_px())
            .role(Role::List)
            .aria_label("Found messages")
            .children(hits.into_iter().map(|hit| {
                div().id(hit.id.to_string()).child(
                    html::button()
                        .look(cn([
                            row_look(),
                            Look::new()
                                .items_start()
                                .py_2()
                                .hover(|look| look.bg(theme().foreground.opacity(0.04))),
                        ]))
                        .on_click({
                            let hit = hit.clone();
                            let store = store.clone();
                            move |_| act(store, |chat| chat.go_to_hit(hit.id))
                        })
                        .child(
                            Avatar::new()
                                .look(Look::new().size_6().flex_shrink_0())
                                .seed(PEOPLE[hit.author].name),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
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
                                            "{} in {}",
                                            PEOPLE[hit.author].name,
                                            chat.room_label(hit.room)
                                        )),
                                )
                                .child(
                                    div()
                                        .look(Look::new().line_clamp(2))
                                        .child(preview_of(&hit)),
                                ),
                        ),
                )
            }))
            .into_any_element()
    }
}

pub struct Sidebar {
    key: Key,
    store: Store,
}

component!(Sidebar);

#[allow(dead_code)]
impl Sidebar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let query = store.read().query.clone();
        let rooms = store.read().rooms.clone();
        let (direct, channels): (Vec<Room>, Vec<Room>) =
            rooms.into_iter().partition(|room| room.person.is_some());
        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                if html::key_of(&event) == WebKey::Escape {
                    act(store, |chat| chat.query = String::new());
                }
            }
        };
        let is_searching = !query.trim().is_empty();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .p_3(),
            )
            .child(Profile::new(store))
            .child(
                div()
                    .look(Look::new().relative())
                    .role(Role::Search)
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .top_1_2()
                                .left_2p5()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8())
                            .r#type("search")
                            .data("chat-search", true)
                            .aria_label("Search messages and people")
                            .placeholder("Search messages")
                            .value(query)
                            .on_value_change({
                                let store = store.clone();
                                move |text: String| act(store, |chat| chat.query = text)
                            })
                            .on_key_down(press),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_4()
                            .overflow_y_scroll()
                            .px_1(),
                    )
                    .map(|parent| {
                        if is_searching {
                            return parent.child(Hits::new(store));
                        }
                        parent
                            .child(RoomGroup::new(store, channels).title("Channels"))
                            .child(RoomGroup::new(store, direct).title("Direct messages"))
                    }),
            )
    }
}
