use leptos::prelude::*;
use ndekoui_leptos::icons::{UndoIcon, XIcon};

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

pub fn close_payment(desk: RwSignal<Console>) {
    let selected = desk.with_untracked(|desk| desk.selected);
    let has_dialog = desk.with_untracked(Console::has_dialog);
    let Some(id) = selected.filter(|_| !has_dialog) else {
        return;
    };
    desk.update(|desk| desk.selected = None);
    focus_later(format!("[data-payment=\"{id}\"]"));
}

fn net_of(payment: &Payment) -> String {
    let net = payment.left() - payment.fee;
    money_of(net.max(0))
}

#[component]
fn Fact(label: &'static str, #[prop(into)] value: String) -> impl IntoView {
    view! {
        <div class="flex justify-between gap-4 text-[13px]">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="truncate tabular-nums">{value}</dd>
        </div>
    }
}

#[component]
fn History(events: Vec<Event>, awaited: Option<&'static str>) -> impl IntoView {
    let done = events.len() as u32;
    let steps = move || {
        (1..)
            .zip(events)
            .map(|(step, event)| {
                view! {
                    <TimelineItem
                        step=step
                        class="group-data-[orientation=vertical]/timeline:not-last:pb-5"
                    >
                        <TimelineHeader>
                            <TimelineSeparator />
                            <TimelineTitle>{event.title}</TimelineTitle>
                            <TimelineIndicator />
                        </TimelineHeader>
                        <TimelineContent>{event.note}</TimelineContent>
                        <TimelineDate class="mb-0">{event.time}</TimelineDate>
                    </TimelineItem>
                }
            })
            .collect::<Vec<_>>()
    };
    let next_step = done + 1;
    let next = move || {
        awaited.map(|title| {
            view! {
                <TimelineItem step=next_step>
                    <TimelineHeader>
                        <TimelineTitle class="text-muted-foreground">{title}</TimelineTitle>
                        <TimelineIndicator />
                    </TimelineHeader>
                </TimelineItem>
            }
        })
    };
    view! {
        <Timeline value=done>
            {steps()}
            {next()}
        </Timeline>
    }
}

#[component]
pub fn Detail(payment: Payment, desk: RwSignal<Console>) -> impl IntoView {
    let (status, variant) = payment.status();
    let has_moved_money = payment.state == State::Paid;
    let has_refund = payment.refunded > 0;
    let awaited = payment.awaited();
    let dispute = payment.dispute.clone();
    let dispute = dispute.map(|dispute| view! { <DisputeCard dispute=dispute desk=desk /> });
    let refunded = has_refund.then(|| {
        view! { <Fact label="Refunded" value=money_of(payment.refunded) /> }
    });
    let kept = has_moved_money.then(|| {
        view! {
            <Fact label="Fee" value=money_of(payment.fee) />
            <Fact label="You keep" value=net_of(&payment) />
        }
    });
    let refund = payment.can_refund().then(|| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                class="text-destructive-ink self-start"
                attr:aria-keyshortcuts="R"
                on_click=move |_| desk.update(Console::ask_refund)
            >
                <UndoIcon />
                "Refund"
            </Button>
        }
    });
    view! {
        <div class="flex h-full flex-col gap-5 overflow-y-auto p-4">
            <div class="flex items-start gap-2">
                <div class="min-w-0 flex-1">
                    <div class="flex items-center gap-2">
                        <h2 class="text-lg font-semibold tabular-nums">
                            {money_of(payment.cents)}
                        </h2>
                        <Badge variant=variant>{status}</Badge>
                    </div>
                    <p class="text-muted-foreground truncate text-[13px]">
                        {payment.who} ", " {payment.what}
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Close the payment"
                    on_click=move |_| close_payment(desk)
                >
                    <XIcon />
                </Button>
            </div>
            {dispute}
            <dl class="flex flex-col gap-2">
                <Fact label="Number" value=payment.id.to_string() />
                <Fact label="Paid with" value=payment.method />
                {refunded}
                {kept}
            </dl>
            {refund}
            <section aria-label="History" class="flex flex-col gap-4">
                <h3 class="text-sm font-medium">"History"</h3>
                <History events=payment.events.clone() awaited=awaited />
            </section>
        </div>
    }
}
