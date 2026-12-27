use dioxus::prelude::*;
use ndekoui_dioxus::icons::{UndoIcon, XIcon};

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

pub fn close_payment(mut desk: Signal<Console>) {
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

#[component]
fn Fact(label: &'static str, #[props(into)] value: String) -> Element {
    rsx! {
        div { class: "flex justify-between gap-4 text-[13px]",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "truncate tabular-nums", "{value}" }
        }
    }
}

#[component]
fn History(events: Vec<Event>, awaited: Option<&'static str>) -> Element {
    let done = events.len() as u32;
    rsx! {
        Timeline { value: done,
            for (step , event) in (1..).zip(events) {
                TimelineItem { key: "{step}", step, class: "group-data-[orientation=vertical]/timeline:not-last:pb-5",
                    TimelineHeader {
                        TimelineSeparator {}
                        TimelineTitle { "{event.title}" }
                        TimelineIndicator {}
                    }
                    TimelineContent { "{event.note}" }
                    TimelineDate { class: "mb-0", "{event.time}" }
                }
            }
            if let Some(title) = awaited {
                TimelineItem { step: done + 1,
                    TimelineHeader {
                        TimelineTitle { class: "text-muted-foreground", "{title}" }
                        TimelineIndicator {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn Detail(payment: Payment, desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let (status, variant) = payment.status();
    let has_moved_money = payment.state == State::Paid;
    let has_refund = payment.refunded > 0;
    let dispute = payment.dispute.clone();
    let awaited = payment.awaited();
    rsx! {
        div { class: "flex h-full flex-col gap-5 overflow-y-auto p-4",
            div { class: "flex items-start gap-2",
                div { class: "min-w-0 flex-1",
                    div { class: "flex items-center gap-2",
                        h2 { class: "text-lg font-semibold tabular-nums", "{money_of(payment.cents)}" }
                        Badge { variant, "{status}" }
                    }
                    p { class: "text-muted-foreground truncate text-[13px]", "{payment.who}, {payment.what}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Close the payment",
                    onclick: move |_| close_payment(desk),
                    XIcon {}
                }
            }
            if let Some(dispute) = dispute {
                DisputeCard { dispute, desk }
            }
            dl { class: "flex flex-col gap-2",
                Fact { label: "Number", value: payment.id.to_string() }
                Fact { label: "Paid with", value: payment.method }
                if has_refund {
                    Fact { label: "Refunded", value: money_of(payment.refunded) }
                }
                if has_moved_money {
                    Fact { label: "Fee", value: money_of(payment.fee) }
                    Fact { label: "You keep", value: net_of(&payment) }
                }
            }
            if payment.can_refund() {
                Button {
                    variant: ButtonVariant::Outline,
                    class: "text-destructive-ink self-start",
                    "aria-keyshortcuts": "R",
                    onclick: move |_| desk.write().ask_refund(),
                    UndoIcon {}
                    "Refund"
                }
            }
            section { "aria-label": "History", class: "flex flex-col gap-4",
                h3 { class: "text-sm font-medium", "History" }
                History { events: payment.events.clone(), awaited }
            }
        }
    }
}
