use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::toast::{self, ToastOptions};

use super::parts::market::listing_of;
use super::parts::panel::{FigureRow, Panel, SIMULATED, SymbolCell};
use super::parts::ticket::{Order, OrderKind, OrderTicket, Side};
use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::sparkline::{TrendText, figure_of, money_of};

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
fn Receipt(order: Order, account: Account, on_again: Callback<()>) -> impl IntoView {
    let words = order.words();
    let price = figure_of(order.price, 2);
    let again = move |_: ev::MouseEvent| on_again.run(());
    view! {
        <div class="flex flex-col items-center gap-4 px-4 pt-6 pb-4">
            <DrawnCheck tone=DrawnCheckTone::Success label="Done" />
            <div class="flex flex-col gap-1 text-center">
                <p class="text-sm font-medium">{result_title_of(&order)}</p>
                <p class="text-muted-foreground text-[13px] tabular-nums">
                    {format!("{words} at {price}")}
                </p>
            </div>
            <dl class="w-full">
                <FigureRow label="Fee">{money_of(order.fee())}</FigureRow>
                <FigureRow label=total_label_of(order.side)>{money_of(order.total())}</FigureRow>
                <FigureRow label="Buying power left">{money_of(account.cash)}</FigureRow>
                <FigureRow label="Shares free to sell">{account.held}</FigureRow>
            </dl>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=again
            >
                "Write another order"
            </Button>
        </div>
    }
}

#[component]
pub fn Trading04() -> impl IntoView {
    let listing = listing_of(SYMBOL);
    let account = RwSignal::new(START);
    let placed = RwSignal::new(None::<Order>);
    let place = Callback::new(move |order: Order| {
        let next = account_after(account.get_untracked(), &order);
        account.set(next);
        placed.set(Some(order));
    });
    let write_again = Callback::new(move |()| placed.set(None));
    let reset = move |_: ev::MouseEvent| {
        account.set(START);
        placed.set(None);
        toast::message("Demo account reset", ToastOptions::new());
    };
    let step = Signal::derive(move || step_of(placed.get()));
    let cash = Signal::derive(move || account.get().cash);
    let held = Signal::derive(move || account.get().held);
    let content = move || {
        let shown = placed.get_untracked();
        if let Some(order) = shown {
            let account = account.get_untracked();
            return view! { <Receipt order=order account=account on_again=write_again /> }
                .into_any();
        }
        view! {
            <OrderTicket
                symbol=SYMBOL
                last=listing.price
                cash=cash
                held=held
                verb="Place"
                on_place=place
            />
        }
        .into_any()
    };

    view! {
        <Panel
            title="Order ticket"
            note=SIMULATED
            class="max-w-sm"
            actions=move || {
                view! {
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=reset>
                        "Reset"
                    </Button>
                }
            }
        >
            <div class="flex items-center justify-between gap-3 px-4 pb-3">
                <SymbolCell symbol=listing.symbol name=listing.name />
                <span class="flex flex-col items-end tabular-nums">
                    <span class="text-sm font-semibold">{figure_of(listing.price, 2)}</span>
                    <TrendText value=listing.change() class="text-xs" />
                </span>
            </div>
            <StepSwap step_key=step>{content()}</StepSwap>
        </Panel>
    }
}
