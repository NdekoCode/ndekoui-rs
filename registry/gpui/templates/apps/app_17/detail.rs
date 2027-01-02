use gpui::Role;
use ndekoui_gpui::icons::{UndoIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

use super::dispute_card::DisputeCard;
use super::dom::focus_later;
use super::model::{Console, Event, Payment, State};
use super::money::money_of;

pub fn close_payment(desk: Signal<Console>) {
    let selected = desk.peek().selected;
    let has_dialog = desk.peek().has_dialog();
    let Some(id) = selected.filter(|_| !has_dialog) else {
        return;
    };
    desk.write().selected = None;
    focus_later(format!("[data-payment=\"{id}\"]"));
}

fn net_of(payment: &Payment) -> String {
    let net = payment.left() - payment.fee;
    money_of(net.max(0))
}

struct Fact {
    key: Key,
    label: &'static str,
    value: String,
}

component!(Fact);

impl Fact {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for Fact {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .justify_between()
                    .gap_4()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(div().look(Look::new().truncate().tabular()).child(value))
    }
}

struct History {
    key: Key,
    events: Vec<Event>,
    awaited: Option<&'static str>,
}

component!(History);

impl History {
    #[track_caller]
    pub fn new(events: Vec<Event>) -> Self {
        Self {
            key: Key::here(),
            events,
            awaited: None,
        }
    }

    pub fn awaited(mut self, awaited: &'static str) -> Self {
        self.awaited = Some(awaited);
        self
    }
}

impl RenderOnce for History {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            events, awaited, ..
        } = self;

        let done = events.len() as u32;
        Timeline::new()
            .value(done)
            .children((1..).zip(events).map(|(step, event)| {
                TimelineItem::new()
                    .key(step as usize)
                    .look(
                        Look::new().group_data("timeline", "orientation=vertical", |look| {
                            look.not_last(|look| look.pb_5())
                        }),
                    )
                    .step(step)
                    .child(
                        TimelineHeader::new()
                            .child(TimelineSeparator::new())
                            .child(TimelineTitle::new().child(event.title.clone()))
                            .child(TimelineIndicator::new()),
                    )
                    .child(TimelineContent::new().child(event.note.clone()))
                    .child(
                        TimelineDate::new()
                            .look(Look::new().mb_0())
                            .child(event.time),
                    )
            }))
            .when_some(awaited, |parent, title| {
                parent.child(
                    TimelineItem::new().step(done + 1).child(
                        TimelineHeader::new()
                            .child(
                                TimelineTitle::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(title),
                            )
                            .child(TimelineIndicator::new()),
                    ),
                )
            })
    }
}

pub struct Detail {
    key: Key,
    payment: Payment,
    desk: Signal<Console>,
}

component!(Detail);

#[allow(dead_code)]
impl Detail {
    #[track_caller]
    pub fn new(payment: Payment, desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            payment,
            desk,
        }
    }
}

impl RenderOnce for Detail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { payment, desk, .. } = self;

        let desk = desk;
        let (status, variant) = payment.status();
        let has_moved_money = payment.state == State::Paid;
        let has_refund = payment.refunded > 0;
        let dispute = payment.dispute.clone();
        let awaited = payment.awaited();
        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .flex_col()
                    .gap_5()
                    .overflow_y_scroll()
                    .p_4(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .tabular(),
                                            )
                                            .child(money_of(payment.cents)),
                                    )
                                    .child(Badge::new().variant(variant).child(status)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_size(px(13.0)),
                                    )
                                    .child(format!("{}, {}", payment.who, payment.what)),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Close the payment")
                            .on_click({
                                let desk = desk.clone();
                                move |_| close_payment(desk)
                            })
                            .child(XIcon::new()),
                    ),
            )
            .when_some(dispute, |parent, dispute| {
                parent.child(DisputeCard::new(dispute, desk))
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(Fact::new().label("Number").value(payment.id.to_string()))
                    .child(Fact::new().label("Paid with").value(payment.method))
                    .when(has_refund, |parent| {
                        parent.child(
                            Fact::new()
                                .label("Refunded")
                                .value(money_of(payment.refunded)),
                        )
                    })
                    .when(has_moved_money, |parent| {
                        parent
                            .child(Fact::new().label("Fee").value(money_of(payment.fee)))
                            .child(Fact::new().label("You keep").value(net_of(&payment)))
                    }),
            )
            .when(payment.can_refund(), |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().text_color(theme().destructive_ink).self_start())
                        .variant(ButtonVariant::Outline)
                        .aria_keyshortcuts("R")
                        .on_click(move |_| desk.write().ask_refund())
                        .child(UndoIcon::new())
                        .child("Refund"),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .role(Role::Region)
                    .aria_label("History")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("History"),
                    )
                    .child(
                        History::new(payment.events.clone())
                            .when_some(awaited, |parent, awaited| parent.awaited(awaited)),
                    ),
            )
    }
}
