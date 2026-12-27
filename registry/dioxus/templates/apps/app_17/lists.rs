use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BankIcon, SearchIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{Console, FILTERS, Payment, Payout, Tab};
use super::money::money_of;

const ROW: &str = "focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 gap-y-0.5 rounded-lg px-3 py-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset @2xl/list:grid-cols-[minmax(0,1fr)_8rem_7rem_6rem]";

fn row_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

fn payout_badge_of(has_arrived: bool) -> (&'static str, BadgeVariant) {
    if has_arrived {
        return ("Arrived", BadgeVariant::Success);
    }
    ("On its way", BadgeVariant::Info)
}

fn second_line_of(payment: &Payment, tab: Tab) -> &'static str {
    let dispute = payment.dispute.as_ref();
    match (tab, dispute) {
        (Tab::Disputes, Some(dispute)) => dispute.reason,
        _ => payment.what,
    }
}

fn filter_choices() -> Vec<Choice> {
    let filters = FILTERS.into_iter();
    filters.map(|filter| Choice::new(filter, filter)).collect()
}

#[component]
fn PaymentRow(payment: Payment, desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let id = payment.id;
    let is_selected = desk.read().selected == Some(id);
    let tab = desk.read().tab;
    let (status, variant) = payment.status();
    let second_line = second_line_of(&payment, tab);
    rsx! {
        li {
            button {
                r#type: "button",
                "data-payment": "{id}",
                aria_pressed: "{is_selected}",
                onclick: move |_| desk.write().pick(id),
                class: cn(&[ROW, row_look_of(is_selected)]),
                span { class: "row-span-2 min-w-0 @2xl/list:row-span-1",
                    span { class: "block truncate text-[13px] font-medium", "{payment.who}" }
                    span { class: "text-muted-foreground block truncate text-xs", "{second_line}" }
                }
                span { class: "text-muted-foreground hidden truncate text-xs @2xl/list:block", "{payment.time}" }
                span { class: "order-last col-start-2 justify-self-end @2xl/list:order-none @2xl/list:col-start-auto @2xl/list:justify-self-start",
                    Badge { variant, "{status}" }
                }
                span { class: "text-right text-[13px] font-medium tabular-nums", "{money_of(payment.cents)}" }
            }
        }
    }
}

#[component]
fn PayoutRow(payout: Payout) -> Element {
    let (status, variant) = payout_badge_of(payout.has_arrived);
    rsx! {
        li { class: "flex items-center gap-3 px-3 py-2.5 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            BankIcon { class: "text-muted-foreground size-4 shrink-0" }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] font-medium", "{payout.day}" }
                p { class: "text-muted-foreground text-xs tabular-nums", "Payout {payout.id}, account ending 0618" }
            }
            Badge { variant, "{status}" }
            span { class: "shrink-0 text-right @lg:w-24 text-[13px] font-medium tabular-nums", "{money_of(payout.cents)}" }
        }
    }
}

#[component]
pub fn PayoutList(desk: Signal<Console>) -> Element {
    let payouts = desk.read().payouts.clone();
    rsx! {
        ul { "aria-label": "Payouts", class: "min-h-0 flex-1 overflow-y-auto",
            for payout in payouts {
                PayoutRow { key: "{payout.id}", payout }
            }
        }
    }
}

#[component]
pub fn PaymentList(desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let payments = desk.read().shown();
    let query = desk.read().query.clone();
    let has_filter = desk.read().tab == Tab::Payments;
    let filter = desk.read().filter.clone();
    let title = desk.read().tab.label();
    rsx! {
        div { class: "@container/list flex min-h-0 flex-1 flex-col gap-2",
            div { class: "flex gap-2",
                div { class: "relative min-w-0 flex-1 @2xl/list:max-w-72", onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                    Input {
                        r#type: "search",
                        aria_label: "Search by name, item or number",
                        placeholder: "Name, item or number",
                        value: query,
                        on_value_change: move |text: String| desk.write().query = text,
                        class: "pl-8",
                    }
                }
                if has_filter {
                    ChoiceMenu {
                        label: "Status",
                        value: filter,
                        choices: filter_choices(),
                        on_change: move |filter: String| desk.write().filter = filter,
                        class: "w-28",
                    }
                }
            }
            if payments.is_empty() {
                EmptyState { title: "Nothing matches", description: "Try another name or show every status." }
            }
            ul { "aria-label": title, class: "min-h-0 flex-1 overflow-y-auto",
                for payment in payments {
                    PaymentRow { key: "{payment.id}", payment, desk }
                }
            }
        }
    }
}
