use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{TravelGroup, use_layout_slide, use_position_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{BRAND, Priority, TICKETS, Ticket, TicketStatus};
use super::session::{TicketLive, live_of};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn group_heading_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .items_center()
        .gap_1p5()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

const BAR_HEIGHTS: [fn() -> Look; 3] = [
    || Look::new().h_1(),
    || Look::new().h_2(),
    || Look::new().h_3(),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum GroupId {
    Open,
    Solved,
}

#[derive(PartialEq, Clone)]
struct Group {
    id: GroupId,
    label: &'static str,
    empty_line: &'static str,
}

static GROUPS: [Group; 2] = [
    Group {
        id: GroupId::Open,
        label: "Open",
        empty_line: "Every ticket is solved",
    },
    Group {
        id: GroupId::Solved,
        label: "Solved",
        empty_line: "Solved tickets land here",
    },
];

fn status_word_of(status: TicketStatus) -> &'static str {
    match status {
        TicketStatus::Open => "Open",
        TicketStatus::Pending => "Pending",
        TicketStatus::Solved => "Solved",
    }
}

fn status_variant_of(status: TicketStatus) -> BadgeVariant {
    match status {
        TicketStatus::Open => BadgeVariant::Info,
        TicketStatus::Pending => BadgeVariant::Warning,
        TicketStatus::Solved => BadgeVariant::Success,
    }
}

fn status_key_of(status: TicketStatus) -> &'static str {
    match status {
        TicketStatus::Open => "open",
        TicketStatus::Pending => "pending",
        TicketStatus::Solved => "solved",
    }
}

fn priority_word_of(priority: Priority) -> &'static str {
    match priority {
        Priority::High => "High priority",
        Priority::Normal => "Normal priority",
        Priority::Low => "Low priority",
    }
}

fn priority_bars_of(priority: Priority) -> usize {
    match priority {
        Priority::High => 3,
        Priority::Normal => 2,
        Priority::Low => 1,
    }
}

fn group_of(status: TicketStatus) -> GroupId {
    if status == TicketStatus::Solved {
        return GroupId::Solved;
    }
    GroupId::Open
}

fn bar_tone_of(is_filled: bool) -> Look {
    if is_filled {
        return Look::new().bg(theme().foreground.opacity(0.7));
    }
    Look::new().bg(theme().foreground.opacity(0.15))
}

fn bar_look_of(index: usize, height: Look, filled: usize) -> Look {
    let is_filled = index < filled;
    cn([
        Look::new().w(px(3.0)).rounded_full(),
        height,
        bar_tone_of(is_filled),
    ])
}

fn current_of(is_open: bool) -> Option<&'static str> {
    if is_open {
        return Some("true");
    }
    None
}

fn row_tone_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn name_weight_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new().font_weight(FontWeight::SEMIBOLD);
    }
    Look::new().font_weight(FontWeight::MEDIUM)
}

fn is_row_pressed(pressed: Option<&'static str>, id: &str) -> bool {
    let press_key = format!("ticket-{id}");
    pressed == Some(press_key.as_str())
}

fn tickets_in(live: &[TicketLive], group: GroupId) -> Vec<&'static Ticket> {
    let kept = TICKETS.iter().filter(|ticket| {
        let status = live_of(live, ticket.id).status;
        group_of(status) == group
    });
    kept.collect()
}

pub struct PriorityBars {
    key: Key,
    priority: Priority,
}

component!(PriorityBars);

#[allow(dead_code)]
impl PriorityBars {
    #[track_caller]
    pub fn new(priority: Priority) -> Self {
        Self {
            key: Key::here(),
            priority,
        }
    }
}

impl RenderOnce for PriorityBars {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { priority, .. } = self;

        let filled = priority_bars_of(priority);
        let word = priority_word_of(priority);

        div()
            .look(Look::new().flex().flex_shrink_0().items_end().gap_0p5())
            .children(BAR_HEIGHTS.iter().enumerate().map(|(index, height)| {
                div()
                    .look(bar_look_of(index, height(), filled))
                    .data("aria-hidden", true)
            }))
            .child(div().look(Look::new().sr_only()).child(word))
    }
}

pub struct StatusBadge {
    key: Key,
    status: TicketStatus,
}

component!(StatusBadge);

#[allow(dead_code)]
impl StatusBadge {
    #[track_caller]
    pub fn new(status: TicketStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusBadge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let word = status_word_of(status);

        Swap::new()
            .swap_key(status_key_of(status))
            .content(move || Badge::new().variant(status_variant_of(status)).child(word))
    }
}

struct TicketRow {
    key: Key,
    ticket: &'static Ticket,
    live: TicketLive,
    is_open: bool,
    is_pressed: bool,
    group: TravelGroup,
    on_open: EventHandler<&'static str>,
}

component!(TicketRow);

impl TicketRow {
    #[track_caller]
    pub fn new(ticket: &'static Ticket, live: TicketLive, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            ticket,
            live,
            is_open: false,
            is_pressed: false,
            group,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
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

impl RenderOnce for TicketRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            ticket,
            live,
            is_open,
            is_pressed,
            group,
            on_open,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel = spring_of(should_reduce_motion());
        let row_group = group.part(ticket.id);
        let moved = use_position_travel(window, cx, row_group, travel);
        let tone = row_tone_of(is_open);
        let press = pressed_quiet_of(is_pressed);
        let own_row_look = cn([row_look(), tone, press]);
        let weight = name_weight_of(live.is_unread);
        let name_look = cn([
            Look::new()
                .min_w_0()
                .flex_1()
                .truncate()
                .text_size(px(13.0)),
            weight,
        ]);

        div()
            .child(
                html::button()
                    .look(own_row_look)
                    .when_some(current_of(is_open), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let ticket = ticket;
                        move |_| on_open.call(ticket.id)
                    })
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .when(live.is_unread, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().primary)
                                                .size_1p5()
                                                .flex_shrink_0()
                                                .rounded_full(),
                                        )
                                        .child(div().look(Look::new().sr_only()).child("Unread")),
                                )
                            })
                            .child(div().look(name_look).child(ticket.customer.name))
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
                                    .child(ticket.received_ago),
                            ),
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
                            .child(ticket.subject),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2().pt_0p5())
                            .child(StatusBadge::new(live.status))
                            .child(PriorityBars::new(ticket.priority)),
                    ),
            )
            .carried(moved)
    }
}

struct TicketGroup {
    key: Key,
    group: &'static Group,
    placement: String,
    travel_group: TravelGroup,
    live: Vec<TicketLive>,
    open_id: Option<&'static str>,
    pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
}

component!(TicketGroup);

impl TicketGroup {
    #[track_caller]
    pub fn new(group: &'static Group, travel_group: TravelGroup, live: Vec<TicketLive>) -> Self {
        Self {
            key: Key::here(),
            group,
            placement: String::new(),
            travel_group,
            live,
            open_id: None,
            pressed: None,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn placement(mut self, placement: impl Into<String>) -> Self {
        self.placement = placement.into();
        self
    }

    pub fn open_id(mut self, open_id: Option<&'static str>) -> Self {
        self.open_id = open_id;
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

impl RenderOnce for TicketGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group,
            placement,
            travel_group,
            live,
            open_id,
            pressed,
            on_open,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let travel = spring_of(reduce);
        let slide = use_layout_slide(window, cx);
        slide.follow(&placement, &travel, reduce);
        let tickets = tickets_in(&live, group.id);
        let count = tickets.len() as f64;
        let is_empty = tickets.is_empty();

        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                div()
                    .look(group_heading_look())
                    .child(group.label)
                    .child(MotionNumber::new().value(count)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .children(tickets.into_iter().map(|ticket| {
                        TicketRow::new(ticket, live_of(&live, ticket.id), travel_group)
                            .key(ticket.id)
                            .is_open(open_id == Some(ticket.id))
                            .is_pressed(is_row_pressed(pressed, ticket.id))
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                    })),
            )
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_2p5()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(group.empty_line),
                )
            })
    }
}

pub struct TicketList {
    key: Key,
    live: Vec<TicketLive>,
    open_id: Option<&'static str>,
    placement: String,
    pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
}

component!(TicketList);

#[allow(dead_code)]
impl TicketList {
    #[track_caller]
    pub fn new(live: Vec<TicketLive>) -> Self {
        Self {
            key: Key::here(),
            live,
            open_id: None,
            placement: String::new(),
            pressed: None,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn open_id(mut self, open_id: Option<&'static str>) -> Self {
        self.open_id = open_id;
        self
    }

    pub fn placement(mut self, placement: impl Into<String>) -> Self {
        self.placement = placement.into();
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

impl RenderOnce for TicketList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            live,
            open_id,
            placement,
            pressed,
            on_open,
            ..
        } = self;

        let travel_group = use_travel_group(window, cx);

        div()
            .look(Look::new().flex().min_h_0().w_full().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_1p5(),
                    )
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size_6().rounded(theme().radius_md))
                            .seed(BRAND.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(BRAND.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(BRAND.desk),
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
                    .role(Role::Navigation)
                    .aria_label("Tickets")
                    .children(GROUPS.iter().map(|group| {
                        TicketGroup::new(group, travel_group, live.clone())
                            .key(group.label)
                            .placement(placement.clone())
                            .open_id(open_id)
                            .pressed(pressed)
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                    })),
            )
    }
}
