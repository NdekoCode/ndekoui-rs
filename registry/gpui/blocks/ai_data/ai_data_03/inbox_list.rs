use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::data::{CONVERSATIONS, Conversation, TOPICS, Topic, TopicId};
use super::session::{LiveById, SendStatus};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_start()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn item_look() -> Look {
    Look::new().transition(Moves::OPACITY, 300, Curve::Default)
}

fn topic_dot_look() -> Look {
    Look::new().size_1p5().flex_shrink_0().rounded_full()
}

fn row_tone_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn current_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("true");
    }
    None
}

fn dim_of(is_handled: bool) -> Look {
    if is_handled {
        return Look::new().opacity(0.55);
    }
    Look::new().opacity(1.0)
}

fn topic_dot_of(topic: TopicId) -> Look {
    if topic == TopicId::Urgent {
        return Look::new().bg(theme().destructive);
    }
    Look::new().bg(theme().foreground.opacity(0.25))
}

fn conversations_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "conversation";
    }
    "conversations"
}

fn conversations_of(topic: TopicId) -> Vec<&'static Conversation> {
    let kept = CONVERSATIONS
        .iter()
        .filter(|conversation| conversation.topic == topic);
    kept.collect()
}

fn is_handled_in(live: &LiveById, id: &str) -> bool {
    let found = live.get(id);
    found.is_some_and(|conversation| conversation.status == SendStatus::Handled)
}

fn is_row_pressed(pressed: Option<&'static str>, id: &str) -> bool {
    let press_key = format!("row-{id}");
    pressed == Some(press_key.as_str())
}

fn row_order() -> Vec<&'static str> {
    let rows = TOPICS.iter().flat_map(|topic| conversations_of(topic.id));
    let ids = rows.map(|conversation| conversation.id);
    ids.collect()
}

fn neighbour_of(id: &str, step: isize) -> Option<&'static str> {
    let order = row_order();
    let index = order.iter().position(|candidate| *candidate == id)?;
    let target = index.checked_add_signed(step)?;
    order.get(target).copied()
}

fn arrow_step_of(key: &WebKey) -> Option<isize> {
    if *key == WebKey::ArrowDown {
        return Some(1);
    }
    if *key == WebKey::ArrowUp {
        return Some(-1);
    }
    None
}

fn move_from(event: KeyDownEvent, id: &'static str) {
    let key = html::key_of(&event);
    let Some(step) = arrow_step_of(&key) else {
        return;
    };
    let Some(target) = neighbour_of(id, step) else {
        return;
    };
    prevent_default();
    page::focus_on(&format!("[data-row=\"{target}\"]"));
}

struct ConversationRow {
    key: Key,
    conversation: &'static Conversation,
    is_handled: bool,
    is_selected: bool,
    is_pressed: bool,
    on_open: EventHandler<&'static str>,
}

component!(ConversationRow);

impl ConversationRow {
    #[track_caller]
    pub fn new(conversation: &'static Conversation) -> Self {
        Self {
            key: Key::here(),
            conversation,
            is_handled: false,
            is_selected: false,
            is_pressed: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn is_handled(mut self, is_handled: bool) -> Self {
        self.is_handled = is_handled;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for ConversationRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            conversation,
            is_handled,
            is_selected,
            is_pressed,
            on_open,
            ..
        } = self;

        let id = conversation.id;
        let own_item_look = cn([item_look(), dim_of(is_handled)]);
        let tone = row_tone_of(is_selected);
        let press = pressed_quiet_of(is_pressed);
        let own_row_look = cn([row_look(), tone, press]);
        div().look(own_item_look).child(
            html::button()
                .look(own_row_look)
                .data("row", true)
                .data(format!("row={id}"), true)
                .when_some(current_of(is_selected), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click({
                    let id = id;
                    move |_| on_open.call(id)
                })
                .on_key_down(move |event| move_from(event, id))
                .child(
                    Avatar::new()
                        .look(Look::new().mt_0p5().size_7())
                        .seed(conversation.customer),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_size(px(13.0))
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(conversation.customer),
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
                                        .child(conversation.received_ago),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .line_height(rems(1.25)),
                                )
                                .child(conversation.subject),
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
                                .child(conversation.reason),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .size(px(18.0))
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .self_center(),
                        )
                        .when(is_handled, |parent| {
                            parent.child(
                                DrawnCheck::new()
                                    .tone(DrawnCheckTone::Success)
                                    .entrance(DrawnCheckEntrance::DrawInView)
                                    .pace(DrawnCheckPace::Calm),
                            )
                        }),
                )
                .when(is_handled, |parent| {
                    parent.child(div().look(Look::new().sr_only()).child("Handled"))
                }),
        )
    }
}

struct TopicSection {
    key: Key,
    topic: &'static Topic,
    live: LiveById,
    selected_id: &'static str,
    pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
}

component!(TopicSection);

impl TopicSection {
    #[track_caller]
    pub fn new(topic: &'static Topic) -> Self {
        Self {
            key: Key::here(),
            topic,
            live: Default::default(),
            selected_id: "",
            pressed: None,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn live(mut self, live: LiveById) -> Self {
        self.live = live;
        self
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = selected_id;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for TopicSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            topic,
            live,
            selected_id,
            pressed,
            on_open,
            ..
        } = self;

        let conversations = conversations_of(topic.id);
        let count = conversations.len();
        let dot_look = cn([topic_dot_look(), topic_dot_of(topic.id)]);
        let counted = format!(" {}", conversations_word_of(count));
        div()
            .look(Look::new().flex().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h_6()
                            .items_center()
                            .gap_2()
                            .px_2p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(div().look(dot_look).data("aria-hidden", true))
                    .child(topic.label)
                    .child(
                        html::inline()
                            .look(Look::new().tabular())
                            .child(count.to_string())
                            .child(div().look(Look::new().sr_only()).child(counted)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .children(conversations.into_iter().map(|conversation| {
                        ConversationRow::new(conversation)
                            .key(conversation.id)
                            .is_handled(is_handled_in(&live, conversation.id))
                            .is_selected(conversation.id == selected_id)
                            .is_pressed(is_row_pressed(pressed, conversation.id))
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                    })),
            )
    }
}

pub struct InboxList {
    key: Key,
    live: LiveById,
    selected_id: &'static str,
    pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
}

component!(InboxList);
ndekoui_gpui::default_new!(InboxList);

#[allow(dead_code)]
impl InboxList {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            live: Default::default(),
            selected_id: "",
            pressed: None,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn live(mut self, live: LiveById) -> Self {
        self.live = live;
        self
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = selected_id;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for InboxList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            live,
            selected_id,
            pressed,
            on_open,
            ..
        } = self;

        div()
            .look(Look::new().flex().w_full().flex_col().gap_4())
            .role(Role::Navigation)
            .aria_label("Conversations")
            .children(TOPICS.iter().map(|topic| {
                TopicSection::new(topic)
                    .key(topic.label)
                    .live(live.clone())
                    .selected_id(selected_id)
                    .pressed(pressed)
                    .on_open({
                        let on_open = on_open.clone();
                        move |event| on_open.call(event)
                    })
            }))
    }
}
