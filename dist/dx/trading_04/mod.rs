use dioxus::prelude::*;
use ndekoui_dioxus::toast::{self, ToastOptions};

use self::parts::market::listing_of;
use self::parts::panel::{FigureRow, Panel, SIMULATED, SymbolCell};
use self::parts::ticket::{Order, OrderKind, OrderTicket, Side};
use crate::components::auth_card::StepSwap;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::sparkline::{TrendText, figure_of, money_of};

const SYMBOL: &str = "KAIO";

const START_CASH: f64 = 4_250.0;

const START_HELD: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Account {
    cash: f64,
    held: u32,
}

const START: Account = Account {
    cash: START_CASH,
    held: START_HELD,
};

fn is_filled_now(order: &Order) -> bool {
    order.kind == OrderKind::Market
}

fn account_after(account: Account, order: &Order) -> Account {
    match order.side {
        Side::Buy => {
            let cash = account.cash - order.total();
            let bought = account.held + order.quantity;
            let mut held = account.held;
            if is_filled_now(order) {
                held = bought;
            }
            Account { cash, held }
        }
        Side::Sell => {
            let mut cash = account.cash;
            if is_filled_now(order) {
                cash += order.total();
            }
            let held = account.held.saturating_sub(order.quantity);
            Account { cash, held }
        }
    }
}

fn result_title_of(order: &Order) -> &'static str {
    if is_filled_now(order) {
        return "Order filled";
    }
    "Order resting in the book"
}

fn step_of(placed: Option<Order>) -> &'static str {
    if placed.is_some() {
        return "placed";
    }
    "ticket"
}

fn total_label_of(side: Side) -> &'static str {
    match side {
        Side::Buy => "Cash set aside",
        Side::Sell => "Proceeds after the fee",
    }
}

#[component]
fn Receipt(order: Order, account: Account, on_again: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-4 px-4 pt-6 pb-4",
            DrawnCheck { tone: DrawnCheckTone::Success, label: "Done" }
            div { class: "flex flex-col gap-1 text-center",
                p { class: "text-sm font-medium", {result_title_of(&order)} }
                p { class: "text-muted-foreground text-[13px] tabular-nums",
                    "{order.words()} at {figure_of(order.price, 2)}"
                }
            }
            dl { class: "w-full",
                FigureRow { label: "Fee", {money_of(order.fee())} }
                FigureRow { label: total_label_of(order.side), {money_of(order.total())} }
                FigureRow { label: "Buying power left", {money_of(account.cash)} }
                FigureRow { label: "Shares free to sell", "{account.held}" }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| on_again.call(()),
                "Write another order"
            }
        }
    }
}

#[component]
pub fn Trading04() -> Element {
    let listing = listing_of(SYMBOL);
    let mut account = use_signal(|| START);
    let mut placed = use_signal(|| None::<Order>);
    let place = move |order: Order| {
        let next = account_after(account(), &order);
        account.set(next);
        placed.set(Some(order));
    };
    let reset = move |_: MouseEvent| {
        account.set(START);
        placed.set(None);
        toast::message("Demo account reset", ToastOptions::new());
    };

    rsx! {
        Panel {
            title: "Order ticket",
            note: SIMULATED,
            class: "max-w-sm",
            actions: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: reset,
                    "Reset"
                }
            },
            div { class: "flex items-center justify-between gap-3 px-4 pb-3",
                SymbolCell { symbol: listing.symbol, name: listing.name }
                span { class: "flex flex-col items-end tabular-nums",
                    span { class: "text-sm font-semibold", {figure_of(listing.price, 2)} }
                    TrendText { value: listing.change(), class: "text-xs" }
                }
            }
            StepSwap { step_key: step_of(placed()),
                if let Some(order) = placed() {
                    Receipt {
                        order,
                        account: account(),
                        on_again: move |_| placed.set(None),
                    }
                } else {
                    OrderTicket {
                        symbol: SYMBOL,
                        last: listing.price,
                        cash: account().cash,
                        held: account().held,
                        verb: "Place",
                        on_place: place,
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
