use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{MessageSquareIcon, SmileIcon, TrashIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::composer::{ROOM_FIELD, THREAD_FIELD};
use super::data::{ME, PEOPLE};
use super::dom::focus_later;
use super::model::{Body, Message, REACTIONS, Reaction, names_of, reaction_name_of, words_of};
use super::parts::{Face, reaction_icon_of};
use super::store::{Store, act};
use super::voice_bubble::VoiceBubble;

fn row_look() -> Look {
    Look::new()
        .group("message")
        .relative()
        .flex()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .transition(Moves::COLORS, 200, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
}

fn tools_look() -> Look {
    Look::new()
        .bg(theme().popover)
        .ring(theme().hairline, theme().border)
        .absolute()
        .top_neg_3()
        .right_3()
        .z(10)
        .flex()
        .rounded_full()
        .p_0p5()
        .opacity(0.0)
        .shadow_css(&[BoxShadow::new(px(0.0), px(2.0), black().opacity(0.16))
            .blur_radius(px(8.0))
            .spread_radius(px(-2.0))])
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("message", |look| look.opacity(1.0))
        .group_hover("message", |look| look.opacity(1.0))
        .has_data("aria-expanded", |look| look.opacity(1.0))
}

fn reaction_look() -> Look {
    Look::new()
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded_full()
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(
            Moves::COLORS | Moves::MOVE | Moves::OPACITY,
            150,
            Curve::Default,
        )
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .starting(|look| look.opacity(0.0))
        .svg_look(|look| look.size_3p5())
}

fn reaction_tone_of(is_mine: bool) -> Look {
    if is_mine {
        return Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.08)))
}

fn open_thread(store: Store, id: u32) {
    act(store, |chat| chat.open_thread(id));
    focus_later("[data-sheet-close=\"thread\"]");
}

fn delete_message(store: Store, id: u32, is_in_room: bool) {
    act(store, |chat| chat.delete(id));
    if is_in_room {
        focus_later(ROOM_FIELD);
        return;
    }
    focus_later(THREAD_FIELD);
}

fn row_tone_of(is_found: bool, is_grouped: bool) -> Look {
    match (is_found, is_grouped) {
        (true, _) => Look::new()
            .bg(theme().primary.opacity(0.1))
            .py_2()
            .hover(|look| look.bg(theme().primary.opacity(0.1))),
        (false, true) => Look::new().py_0p5(),
        (false, false) => Look::new().mt_2().py_1p5(),
    }
}

struct Tools {
    key: Key,
    store: Store,
    id: u32,
    is_mine: bool,
    has_thread: bool,
}

component!(Tools);

impl Tools {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
            is_mine: false,
            has_thread: false,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }

    pub fn is_mine(mut self, is_mine: bool) -> Self {
        self.is_mine = is_mine;
        self
    }

    pub fn has_thread(mut self, has_thread: bool) -> Self {
        self.has_thread = has_thread;
        self
    }
}

impl RenderOnce for Tools {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            id,
            is_mine,
            has_thread,
            ..
        } = self;

        let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        div()
            .look(tools_look())
            .role(Role::Group)
            .aria_label("Message actions")
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(cn([trigger, Look::new().size_7().rounded_full()]))
                            .aria_label("Add a reaction")
                            .child(SmileIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(9.0)))
                            .children(REACTIONS.into_iter().map(|reaction| {
                                DropdownMenuItem::new()
                                    .key(reaction_name_of(reaction))
                                    .on_click({
                                        let id = id.clone();
                                        let reaction = reaction.clone();
                                        let store = store.clone();
                                        move |_| act(store, |chat| chat.react(id, reaction))
                                    })
                                    .child((reaction_icon_of(reaction)).draw().into_any_element())
                                    .child(reaction_name_of(reaction))
                            })),
                    ),
            )
            .when(has_thread, |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().size_7().rounded_full())
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label("Reply in a thread")
                        .on_click({
                            let id = id.clone();
                            let store = store.clone();
                            move |_| open_thread(store, id)
                        })
                        .child(MessageSquareIcon::new()),
                )
            })
            .when(is_mine, |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().size_7().rounded_full())
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label("Delete my message")
                        .on_click(move |_| delete_message(store, id, has_thread))
                        .child(TrashIcon::new()),
                )
            })
    }
}

struct Reactions {
    key: Key,
    store: Store,
    id: u32,
    reactions: Vec<(Reaction, Vec<usize>)>,
}

component!(Reactions);

impl Reactions {
    #[track_caller]
    pub fn new(store: Store, reactions: Vec<(Reaction, Vec<usize>)>) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
            reactions,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for Reactions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            id,
            reactions,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_wrap().gap_1().pt_1p5())
            .children(reactions.into_iter().map(|(reaction, people)| {
                html::button()
                    .key(reaction_name_of(reaction))
                    .look(cn([
                        reaction_look(),
                        reaction_tone_of(people.contains(&ME)),
                    ]))
                    .aria_pressed(people.contains(&ME))
                    .aria_label(format!(
                        "{}, {}",
                        reaction_name_of(reaction),
                        names_of(&people)
                    ))
                    .title(names_of(&people))
                    .on_click({
                        let id = id.clone();
                        let reaction = reaction.clone();
                        let store = store.clone();
                        move |_| act(store, |chat| chat.react(id, reaction))
                    })
                    .child((reaction_icon_of(reaction)).draw().into_any_element())
                    .child(people.len().to_string())
            }))
    }
}

struct Words {
    key: Key,
    text: String,
}

component!(Words);

impl Words {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for Words {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        html::sentence()
            .look(
                Look::new()
                    .text_size(px(15.0))
                    .line_height(rems(1.5))
                    .whitespace_normal(),
            )
            .children(
                words_of(&text)
                    .into_iter()
                    .enumerate()
                    .map(|(index, (is_mention, part))| {
                        if is_mention {
                            return div()
                                .id(index)
                                .look(
                                    Look::new()
                                        .bg(theme().primary.opacity(0.1))
                                        .text_color(theme().primary_ink)
                                        .rounded(theme().radius_sm)
                                        .px_0p5()
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(part)
                                .into_any_element();
                        }
                        part.into_any_element()
                    }),
            )
    }
}

pub struct MessageRow {
    key: Key,
    store: Store,
    message: Message,
    is_grouped: bool,
    has_thread: bool,
}

component!(MessageRow);

#[allow(dead_code)]
impl MessageRow {
    #[track_caller]
    pub fn new(store: Store, message: Message) -> Self {
        Self {
            key: Key::here(),
            store,
            message,
            is_grouped: false,
            has_thread: false,
        }
    }

    pub fn is_grouped(mut self, is_grouped: bool) -> Self {
        self.is_grouped = is_grouped;
        self
    }

    pub fn has_thread(mut self, has_thread: bool) -> Self {
        self.has_thread = has_thread;
        self
    }
}

impl RenderOnce for MessageRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            message,
            is_grouped,
            has_thread,
            ..
        } = self;

        let id = message.id;
        let author = message.author;
        let is_found = store.read().found == Some(id);
        let replies = store.read().replies_to(id).len();
        let shows_replies = has_thread && replies > 0;
        html::tag()
            .look(cn([row_look(), row_tone_of(is_found, is_grouped)]))
            .data(format!("message={id}"), true)
            .map(|parent| {
                if is_grouped {
                    return parent.child(div().look(Look::new().w_8().flex_shrink_0()));
                }
                parent.child(Face::new(store).look(Look::new().size_8()).person(author))
            })
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .when(!is_grouped, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().items_baseline().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .truncate()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(PEOPLE[author].name),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(message.time.clone()),
                                ),
                        )
                    })
                    .child(match message.body {
                        Body::Text(text) => Words::new().text(text).into_any_element(),
                        Body::Voice(_) => VoiceBubble::new(store).id(id).into_any_element(),
                    })
                    .when(!message.reactions.is_empty(), |parent| {
                        parent.child(Reactions::new(store, message.reactions).id(id))
                    })
                    .when(shows_replies, |parent| {
                        parent.child(
                            html::button()
                                .look(
                                    Look::new()
                                        .text_color(theme().primary_ink)
                                        .mt_1()
                                        .flex()
                                        .h_6()
                                        .cursor_pointer()
                                        .items_center()
                                        .gap_1p5()
                                        .rounded(theme().radius_md)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .hover(|look| look.underline())
                                        .focus_visible(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        }),
                                )
                                .on_click({
                                    let id = id.clone();
                                    let store = store.clone();
                                    move |_| open_thread(store, id)
                                })
                                .child(MessageSquareIcon::new().look(Look::new().size_3p5()))
                                .child(count_of(replies, "reply", Some("replies"))),
                        )
                    }),
            )
            .child(
                Tools::new(store)
                    .id(id)
                    .is_mine(author == ME)
                    .has_thread(has_thread),
            )
    }
}
