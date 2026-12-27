use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::XIcon;

use super::desk::{Desk, Holding, Working};
use super::live::{Board, Quote, flash_class_of};
use super::panel::SymbolCell;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::Trend;
use crate::components::ui::sparkline::{TrendText, figure_of, money_of, signed_money_of};

const WATCH_ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] aria-current:bg-foreground/[0.06] flex h-12 w-full cursor-pointer items-center justify-between gap-2 rounded-md px-2 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const TABLE_ROW: &str = "hover:bg-foreground/[0.03] flex min-h-12 items-center gap-3 rounded-md px-2 text-[13px] tabular-nums transition-[background-color,opacity] duration-150 starting:opacity-0";

const EMPTY: &str = "text-muted-foreground flex h-24 items-center justify-center px-6 text-center text-[13px] text-pretty";

const NO_HOLDING: &str = "Nothing held yet. A filled buy order appears here.";

const NO_ORDER: &str = "No order is waiting. Limits and stops wait here until they fill.";

fn profit_of(holding: &Holding, price: f64) -> f64 {
    let gap = price - holding.cost;
    f64::from(holding.quantity) * gap
}

fn holding_words_of(holding: &Holding) -> String {
    let quantity = holding.quantity;
    let cost = figure_of(holding.cost, 2);
    format!("{quantity} at {cost}")
}

fn terms_of(working: &Working) -> String {
    let kind = working.order.kind.word();
    let price = figure_of(working.order.price, 2);
    format!("{kind} at {price}")
}

#[component]
fn WatchRow(
    quote: Quote,
    fresh: Option<Trend>,
    is_current: bool,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let listing = quote.listing;
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-current": is_current.then_some("true"),
                class: WATCH_ROW,
                onclick: move |_| on_pick.call(listing.symbol),
                SymbolCell { symbol: listing.symbol, name: listing.name }
                span { class: "flex shrink-0 flex-col items-end text-[13px] font-medium tabular-nums",
                    span { class: cn(&["px-1", flash_class_of(fresh)]), {figure_of(quote.price, 2)} }
                    TrendText { value: quote.change(), class: "px-1 text-xs" }
                }
            }
        }
    }
}

#[component]
pub fn Watchlist(
    board: Board,
    symbol: &'static str,
    on_pick: EventHandler<&'static str>,
) -> Element {
    rsx! {
        ul { class: "min-h-0 flex-1 overflow-y-auto px-2 pb-2",
            for quote in board.quotes.iter().copied() {
                WatchRow {
                    key: "{quote.listing.symbol}",
                    quote,
                    fresh: board.fresh_trend(quote.listing.symbol),
                    is_current: quote.listing.symbol == symbol,
                    on_pick,
                }
            }
        }
    }
}

#[component]
pub fn HoldingList(desk: Desk, board: Board, on_pick: EventHandler<&'static str>) -> Element {
    if desk.holdings.is_empty() {
        return rsx! {
            p { class: EMPTY, {NO_HOLDING} }
        };
    }
    rsx! {
        ul { class: "px-2 pb-2",
            for holding in desk.holdings {
                li { key: "{holding.symbol}", class: TABLE_ROW,
                    span { class: "min-w-0 flex-1",
                        SymbolCell {
                            symbol: holding.symbol,
                            name: board.quote(holding.symbol).listing.name,
                        }
                    }
                    span { class: "text-muted-foreground hidden flex-1 text-end @md:block", {holding_words_of(&holding)} }
                    span { class: "flex-1 text-end font-medium",
                        {money_of(f64::from(holding.quantity) * board.price(holding.symbol))}
                    }
                    span { class: "flex w-24 justify-end",
                        TrendText {
                            value: profit_of(&holding, board.price(holding.symbol)),
                            text: signed_money_of(profit_of(&holding, board.price(holding.symbol))),
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "hidden @md:inline-flex",
                        aria_label: "Show the {holding.symbol} chart",
                        onclick: move |_| on_pick.call(holding.symbol),
                        "Chart"
                    }
                }
            }
        }
    }
}

#[component]
pub fn OrderList(orders: Vec<Working>, on_cancel: EventHandler<u32>) -> Element {
    if orders.is_empty() {
        return rsx! {
            p { class: EMPTY, {NO_ORDER} }
        };
    }
    rsx! {
        ul { class: "px-2 pb-2",
            for working in orders {
                li { key: "{working.id}", class: TABLE_ROW,
                    span { class: cn(&["min-w-0 flex-1 truncate font-medium", working.order.side.ink()]), {working.order.words()} }
                    span { class: "text-muted-foreground flex-1 text-end", {terms_of(&working)} }
                    span { class: "hidden w-24 text-end font-medium @md:block", {money_of(working.order.total())} }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Cancel: {working.order.words()}",
                        onclick: move |_| on_cancel.call(working.id),
                        XIcon { class: "size-3.5" }
                    }
                }
            }
        }
    }
}
