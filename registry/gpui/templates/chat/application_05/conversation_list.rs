use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FeatherIcon, MessageCircleIcon, PlusIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, TravelGroup, use_presence_list, use_row_presence,
    use_travel_group,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::account_menu::AccountMenu;
use super::data::{Conversation, PRODUCT_NAME, Person};
use super::presence::reveal_variants_of;
use super::sidebar_parts::{ActiveRowIndicator, aria_current_of, nav_row_look};

struct QuillstoneMark {
    key: Key,
}

component!(QuillstoneMark);

impl QuillstoneMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for QuillstoneMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .gem_plate(theme().primary)
                    .flex()
                    .size_6()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_md)
                    .svg_look(|look| look.size_3p5()),
            )
            .data("aria-hidden", true)
            .child(FeatherIcon::new())
    }
}

struct ConversationRow {
    key: Key,
    conversation: Conversation,
    presence: PresenceRow,
    motion: PresenceMotion,
    active_id: String,
    indicator: TravelGroup,
    on_select: EventHandler<String>,
}

component!(ConversationRow);

impl ConversationRow {
    #[track_caller]
    pub fn new(
        conversation: Conversation,
        presence: PresenceRow,
        motion: PresenceMotion,
        indicator: TravelGroup,
    ) -> Self {
        Self {
            key: Key::here(),
            conversation,
            presence,
            motion,
            active_id: String::new(),
            indicator,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: impl Into<String>) -> Self {
        self.active_id = active_id.into();
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(String) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for ConversationRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            conversation,
            presence,
            motion,
            active_id,
            indicator,
            on_select,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_active = conversation.id == active_id;
        let selected_id = conversation.id.clone();
        div()
            .look(presence.look())
            .child(
                html::button()
                    .look(nav_row_look())
                    .when_some(aria_current_of(is_active), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click(move |_| on_select.call(selected_id.clone()))
                    .when(is_active, |parent| {
                        parent.child(ActiveRowIndicator::new(indicator))
                    })
                    .child(MessageCircleIcon::new())
                    .child(
                        div()
                            .look(Look::new().relative().min_w_0().flex_1().truncate())
                            .child(conversation.title.clone()),
                    ),
            )
            .carried(presence)
    }
}

pub struct ConversationSidebar {
    key: Key,
    conversations: Vec<Conversation>,
    active_id: String,
    person: &'static Person,
    on_select: EventHandler<String>,
    on_new_chat: EventHandler<()>,
}

component!(ConversationSidebar);

#[allow(dead_code)]
impl ConversationSidebar {
    #[track_caller]
    pub fn new(conversations: Vec<Conversation>, person: &'static Person) -> Self {
        Self {
            key: Key::here(),
            conversations,
            active_id: String::new(),
            person,
            on_select: Callback::new(|_| {}),
            on_new_chat: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: impl Into<String>) -> Self {
        self.active_id = active_id.into();
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(String) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_new_chat(mut self, on_new_chat: impl Fn(()) + 'static) -> Self {
        self.on_new_chat = Callback::new(on_new_chat);
        self
    }
}

impl RenderOnce for ConversationSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            conversations,
            active_id,
            person,
            on_select,
            on_new_chat,
            ..
        } = self;

        let indicator = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = reveal_variants_of(should_reduce_motion());
        let list = use_presence_list(
            window,
            cx,
            &conversations,
            |conversation: &Conversation| conversation.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(Look::new().flex().h_full().min_h_0().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().h_9().items_center().gap_2().px_1p5())
                            .child(QuillstoneMark::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(PRODUCT_NAME),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full().justify_start())
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_new_chat.call(()))
                            .child(PlusIcon::new())
                            .child("New chat"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_2()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_0p5()
                            .overflow_y_scroll()
                            .px_2(),
                    )
                    .role(Role::Navigation)
                    .aria_label("Conversations")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .h_6()
                                    .items_center()
                                    .px_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Recent"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(rows.into_iter().map(|row| {
                                ConversationRow::new(row.item, row.presence, motion, indicator)
                                    .key(row.key.clone())
                                    .active_id(active_id.clone())
                                    .on_select({
                                        let on_select = on_select.clone();
                                        move |event| on_select.call(event)
                                    })
                            })),
                    ),
            )
            .child(AccountMenu::new(person))
    }
}
