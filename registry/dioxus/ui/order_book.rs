use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::sparkline::{compact_of, figure_of};

const BOOK: &str = "flex w-full flex-col text-xs tabular-nums";

const COLUMNS: &str = "grid grid-cols-3 gap-2 px-3";

const HEADINGS: &str = "text-muted-foreground pb-1 [&>*:not(:first-child)]:text-end";

const LEVEL: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 relative isolate h-6 w-full cursor-pointer items-center text-start outline-none transition-colors duration-150 focus-visible:z-10 focus-visible:ring-[3px] focus-visible:ring-inset disabled:cursor-default";

const DEPTH: &str = "absolute inset-y-px right-0 left-0 -z-10 origin-right transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const SPREAD: &str =
    "bg-foreground/[0.03] my-1 flex h-8 items-center justify-between gap-2 px-3 text-[13px]";

const OWN_MARK: &str = "bg-primary absolute top-1/2 left-1 size-1.5 -translate-y-1/2 rounded-full";

const EMPTY: &str = "text-muted-foreground flex h-24 items-center justify-center text-[13px]";

const DEFAULT_ROWS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BookLevel {
    pub price: f64,
    pub size: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookSide {
    Bid,
    Ask,
}

#[derive(Clone, Debug, PartialEq)]
struct LevelRow {
    price: f64,
    size: f64,
    total: f64,
    share: f64,
    is_own: bool,
}

fn price_ink_of(side: BookSide) -> &'static str {
    match side {
        BookSide::Bid => "text-success-foreground",
        BookSide::Ask => "text-destructive-ink",
    }
}

fn depth_tint_of(side: BookSide) -> &'static str {
    match side {
        BookSide::Bid => "bg-success/12",
        BookSide::Ask => "bg-destructive/10",
    }
}

fn side_word_of(side: BookSide) -> &'static str {
    match side {
        BookSide::Bid => "Bid",
        BookSide::Ask => "Ask",
    }
}

fn is_same_price(left: f64, right: f64) -> bool {
    let distance = left - right;
    distance.abs() < 0.000_1
}

fn total_of(levels: &[BookLevel], rows: usize) -> f64 {
    let mut total = 0.0;
    for level in levels.iter().take(rows) {
        total += level.size;
    }
    total
}

fn level_rows_of(
    levels: &[BookLevel],
    rows: usize,
    deepest: f64,
    own_prices: &[f64],
) -> Vec<LevelRow> {
    let mut total = 0.0;
    let mut shown = Vec::new();
    for level in levels.iter().take(rows) {
        total += level.size;
        let is_own = own_prices
            .iter()
            .any(|price| is_same_price(*price, level.price));
        shown.push(LevelRow {
            price: level.price,
            size: level.size,
            total,
            share: total / deepest.max(1.0),
            is_own,
        });
    }
    shown
}

fn reversed(rows: Vec<LevelRow>) -> Vec<LevelRow> {
    rows.into_iter().rev().collect()
}

pub fn spread_of(bids: &[BookLevel], asks: &[BookLevel]) -> Option<f64> {
    let bid = bids.first()?;
    let ask = asks.first()?;
    Some(ask.price - bid.price)
}

pub fn middle_of(bids: &[BookLevel], asks: &[BookLevel]) -> Option<f64> {
    let bid = bids.first()?;
    let ask = asks.first()?;
    let sum = ask.price + bid.price;
    Some(sum / 2.0)
}

fn spread_percent_of(bids: &[BookLevel], asks: &[BookLevel]) -> f64 {
    let spread = spread_of(bids, asks).unwrap_or(0.0);
    let middle = middle_of(bids, asks).unwrap_or(1.0);
    spread / middle * 100.0
}

fn own_words_of(is_own: bool) -> &'static str {
    if is_own {
        return ", your order is here";
    }
    ""
}

fn level_label_of(side: BookSide, row: &LevelRow, decimals: usize) -> String {
    let word = side_word_of(side);
    let price = figure_of(row.price, decimals);
    let size = figure_of(row.size, 0);
    let total = figure_of(row.total, 0);
    let own = own_words_of(row.is_own);
    format!("{word} {price}, size {size}, total {total}{own}")
}

#[component]
fn LevelButton(
    row: LevelRow,
    side: BookSide,
    decimals: usize,
    on_pick: Option<EventHandler<f64>>,
) -> Element {
    let label = level_label_of(side, &row, decimals);
    let price = row.price;
    let share = row.share.clamp(0.0, 1.0);
    let pick = move |_: MouseEvent| {
        let Some(on_pick) = on_pick else {
            return;
        };
        on_pick.call(price);
    };
    rsx! {
        button {
            r#type: "button",
            "aria-label": "{label}",
            disabled: on_pick.is_none(),
            class: cn(&[COLUMNS, LEVEL]),
            onclick: pick,
            span {
                "aria-hidden": "true",
                class: cn(&[DEPTH, depth_tint_of(side)]),
                style: "transform:scaleX({share:.3})",
            }
            if row.is_own {
                span { "aria-hidden": "true", class: OWN_MARK }
            }
            span { class: price_ink_of(side), {figure_of(row.price, decimals)} }
            span { class: "text-end", {figure_of(row.size, 0)} }
            span { class: "text-muted-foreground text-end", {compact_of(row.total)} }
        }
    }
}

#[component]
pub fn OrderBook(
    bids: Vec<BookLevel>,
    asks: Vec<BookLevel>,
    #[props(into)] label: String,
    #[props(default = DEFAULT_ROWS)] rows: usize,
    #[props(default = 2)] decimals: usize,
    #[props(default)] own_prices: Vec<f64>,
    on_pick: Option<EventHandler<f64>>,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[BOOK, &caller_classes]);
    let bid_total = total_of(&bids, rows);
    let ask_total = total_of(&asks, rows);
    let deepest = bid_total.max(ask_total);
    let bid_rows = level_rows_of(&bids, rows, deepest, &own_prices);
    let ask_rows = reversed(level_rows_of(&asks, rows, deepest, &own_prices));
    let spread = spread_of(&bids, &asks);
    let percent = spread_percent_of(&bids, &asks);
    let Some(spread) = spread else {
        return rsx! {
            div { role: "group", "aria-label": "{label}", class: "{classes}",
                p { class: EMPTY, "No orders in the book" }
            }
        };
    };
    let middle = middle_of(&bids, &asks).unwrap_or(0.0);
    rsx! {
        div {
            "data-slot": "order-book",
            role: "group",
            "aria-label": "{label}",
            class: "{classes}",
            div { "aria-hidden": "true", class: cn(&[COLUMNS, HEADINGS]),
                span { "Price" }
                span { "Size" }
                span { "Total" }
            }
            for (place , row) in ask_rows.into_iter().enumerate() {
                LevelButton {
                    key: "ask-{place}",
                    row,
                    side: BookSide::Ask,
                    decimals,
                    on_pick,
                }
            }
            div { class: SPREAD,
                span { class: "font-medium", {figure_of(middle, decimals)} }
                span { class: "text-muted-foreground text-xs",
                    "Spread {figure_of(spread, decimals)} ({percent:.2}%)"
                }
            }
            for (place , row) in bid_rows.into_iter().enumerate() {
                LevelButton {
                    key: "bid-{place}",
                    row,
                    side: BookSide::Bid,
                    decimals,
                    on_pick,
                }
            }
        }
    }
}
