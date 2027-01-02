use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CheckIcon, CircleXIcon, ImageIcon, InboxIcon, MenuIcon};
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{ME_NAME, REFUND, Ticket, TicketStatus};
use super::session::{OpenTicket, RefundStatus, TicketLive};
use super::ticket_list::{PriorityBars, StatusBadge};

fn customer_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .rounded(theme().radius_2xl)
        .rounded_bl(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
}

fn reply_bubble_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .max_w(relative(0.85))
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
        .whitespace_normal()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn event_line_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .pb_4()
        .text_center()
        .text_xs()
        .line_height(rems(1.0))
}

#[derive(Clone, Debug, PartialEq)]
enum MessageEntry {
    Refund(RefundStatus),
    Reply(String),
    Solved,
}

fn is_refund_settled(refund: RefundStatus) -> bool {
    let is_issued = refund == RefundStatus::Issued;
    let is_denied = refund == RefundStatus::Denied;
    is_issued || is_denied
}

fn entries_of(live: &TicketLive, refund: RefundStatus) -> Vec<(String, MessageEntry)> {
    let mut entries = Vec::new();
    if is_refund_settled(refund) {
        let entry = MessageEntry::Refund(refund);
        entries.push(("refund".to_string(), entry));
    }
    for (index, reply) in live.sent_replies.iter().enumerate() {
        let entry = MessageEntry::Reply(reply.clone());
        entries.push((format!("reply-{index}"), entry));
    }
    if live.status == TicketStatus::Solved {
        entries.push(("solved".to_string(), MessageEntry::Solved));
    }
    entries
}

fn entry_key_of(entry: &(String, MessageEntry)) -> String {
    entry.0.clone()
}

fn row_look_of(entry: &MessageEntry) -> Look {
    if let MessageEntry::Reply(_) = entry {
        return Look::new().mx_neg_1().overflow_hidden().px_1();
    }
    Look::new().overflow_hidden()
}

struct PersonAvatar {
    key: Key,
    name: &'static str,
}

component!(PersonAvatar);

impl PersonAvatar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, .. } = self;

        Avatar::new()
            .look(Look::new().size_7().flex_shrink_0())
            .seed(name)
    }
}

struct CustomerBubble {
    key: Key,
    ticket: &'static Ticket,
}

component!(CustomerBubble);

impl CustomerBubble {
    #[track_caller]
    pub fn new(ticket: &'static Ticket) -> Self {
        Self {
            key: Key::here(),
            ticket,
        }
    }
}

impl RenderOnce for CustomerBubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ticket, .. } = self;

        div()
            .look(Look::new().flex().items_end().gap_2().pb_4())
            .child(PersonAvatar::new().name(ticket.customer.name))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .max_w(relative(0.85))
                            .flex_col()
                            .gap_1p5(),
                    )
                    .child(div().look(customer_bubble_look()).child(ticket.message))
                    .when_some(ticket.attachment, |parent, name| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.04))
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .h_7()
                                        .w_fit()
                                        .items_center()
                                        .gap_1p5()
                                        .rounded(theme().radius_lg)
                                        .px_2()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(ImageIcon::new().look(Look::new().size_3p5()))
                                .child(name),
                        )
                    }),
            )
    }
}

struct ReplyBubble {
    key: Key,
    text: String,
}

component!(ReplyBubble);

impl ReplyBubble {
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

impl RenderOnce for ReplyBubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(Look::new().flex().items_end().justify_end().gap_2().pb_4())
            .child(div().look(reply_bubble_look()).child(text))
            .child(PersonAvatar::new().name(ME_NAME))
    }
}

fn refund_line(status: RefundStatus) -> AnyElement {
    if status == RefundStatus::Issued {
        let line = format!("Refund of {} issued to {}", REFUND.amount, REFUND.card);
        return div()
            .look(event_line_look())
            .child(
                CheckIcon::new().look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .size_3p5(),
                ),
            )
            .child(line)
            .into_any_element();
    }
    div()
        .look(event_line_look())
        .child(CircleXIcon::new().look(Look::new().size_3p5()))
        .child("No refund was issued")
        .into_any_element()
}

fn entry_view(entry: MessageEntry) -> AnyElement {
    match entry {
        MessageEntry::Refund(status) => refund_line(status),
        MessageEntry::Reply(text) => ReplyBubble::new().text(text).into_any_element(),
        MessageEntry::Solved => div()
            .look(event_line_look())
            .child(
                CheckIcon::new().look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .size_3p5(),
                ),
            )
            .child("Marked as solved")
            .into_any_element(),
    }
}

struct MessageRow {
    key: Key,
    entry: MessageEntry,
    presence: PresenceRow,
}

component!(MessageRow);

impl MessageRow {
    #[track_caller]
    pub fn new(entry: MessageEntry, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
        }
    }
}

impl RenderOnce for MessageRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry, presence, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let row_look = row_look_of(&entry);

        div()
            .look(cn([row_look, presence.look()]))
            .child(entry_view(entry))
            .carried(presence)
    }
}

pub struct ConversationHeader {
    key: Key,
    open: Option<OpenTicket>,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_list: EventHandler<()>,
    on_open_copilot: EventHandler<()>,
}

component!(ConversationHeader);
ndekoui_gpui::default_new!(ConversationHeader);

#[allow(dead_code)]
impl ConversationHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            open: None,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_open_list: Callback::new(|_| {}),
            on_open_copilot: Callback::new(|_| {}),
        }
    }

    pub fn open(mut self, open: Option<OpenTicket>) -> Self {
        self.open = open;
        self
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }

    pub fn on_open_list(mut self, on_open_list: impl Fn(()) + 'static) -> Self {
        self.on_open_list = Callback::new(on_open_list);
        self
    }

    pub fn on_open_copilot(mut self, on_open_copilot: impl Fn(()) + 'static) -> Self {
        self.on_open_copilot = Callback::new(on_open_copilot);
        self
    }
}

impl RenderOnce for ConversationHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            open,
            can_replay,
            on_replay,
            on_open_list,
            on_open_copilot,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(3.5))
                    .flex_shrink_0()
                    .items_center()
                    .gap_2p5()
                    .px_3()
                    .at_container(px(672.0), |look| look.px_4()),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .at_container(px(896.0), |look| look.hidden()),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .data("sheet-open=list", true)
                    .aria_label("Open the ticket list")
                    .aria_haspopup("dialog")
                    .on_click(move |_| on_open_list.call(()))
                    .child(MenuIcon::new()),
            )
            .when(open.is_none(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .min_w_0()
                                .flex_1()
                                .truncate()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child("Inbox"),
                )
            })
            .when_some(open, |parent, open| {
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(open.ticket.subject),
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
                                    .child(open.ticket.customer.name),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(384.0), |look| look.flex()),
                            )
                            .child(PriorityBars::new(open.ticket.priority)),
                    )
                    .child(StatusBadge::new(open.live.status))
            })
            .child(
                ReplayButton::new()
                    .is_shown(can_replay)
                    .on_replay(move |event| on_replay.call(event))
                    .label("Replay"),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(672.0), |look| look.hidden()))
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .data("sheet-open=copilot", true)
                    .aria_haspopup("dialog")
                    .on_click(move |_| on_open_copilot.call(()))
                    .child("Copilot"),
            )
    }
}

struct EmptyConversation {
    key: Key,
}

component!(EmptyConversation);

impl EmptyConversation {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptyConversation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .m_auto()
                    .flex()
                    .max_w_80()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_10()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .data("aria-hidden", true)
                    .child(InboxIcon::new().look(Look::new().size_5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Pick a ticket"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .child(
                        "The copilot reads it, looks up the customer and drafts a reply you can insert, edit or discard.",
                    ),
            )
    }
}

struct Messages {
    key: Key,
    ticket: &'static Ticket,
    live: TicketLive,
    refund: RefundStatus,
}

component!(Messages);

impl Messages {
    #[track_caller]
    pub fn new(ticket: &'static Ticket, live: TicketLive, refund: RefundStatus) -> Self {
        Self {
            key: Key::here(),
            ticket,
            live,
            refund,
        }
    }
}

impl RenderOnce for Messages {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            ticket,
            live,
            refund,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let entries = entries_of(&live, refund);
        let list = use_presence_list(window, cx, &entries, entry_key_of, PresenceMode::Sync);
        let rows = list.rows();

        div()
            .look(Look::new().min_h_24().flex_1().overflow_y_scroll())
            .track_scroll(&follow.handle())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(42.0))
                            .flex_col()
                            .px_4()
                            .pt_4(),
                    )
                    .child(CustomerBubble::new(ticket))
                    .children(
                        rows.into_iter().map(|row| {
                            MessageRow::new(row.item.1, row.presence).key(row.key.clone())
                        }),
                    ),
            )
            .child(follow.probe())
    }
}

pub struct Conversation {
    key: Key,
    open: Option<OpenTicket>,
    refund: RefundStatus,
}

roots!(Conversation);

#[allow(dead_code)]
impl Conversation {
    #[track_caller]
    pub fn new(refund: RefundStatus) -> Self {
        Self {
            key: Key::here(),
            open: None,
            refund,
        }
    }

    pub fn open(mut self, open: Option<OpenTicket>) -> Self {
        self.open = open;
        self
    }
}

impl RenderRoots for Conversation {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { open, refund, .. } = self;

        let Some(open) = open else {
            return Roots::new().child(
                div()
                    .look(Look::new().flex().min_h_0().flex_1())
                    .child(EmptyConversation::new()),
            );
        };

        Roots::new().children(
            [open.id]
                .into_iter()
                .map(|id| Messages::new(open.ticket, open.live.clone(), refund).key(id)),
        )
    }
}
