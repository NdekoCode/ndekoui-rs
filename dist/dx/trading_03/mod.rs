use dioxus::prelude::*;

use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, XIcon};

use self::parts::live::use_live_board;
use self::parts::market::{Book, book_of, cents_of};
use self::parts::panel::{Panel, SIMULATED};
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::order_book::{BookLevel, OrderBook};
use crate::components::segments::{Segment, Segments};
use crate::components::sparkline::figure_of;

const SYMBOL: &str = "HLDN";

const DEPTH: usize = 40;

const ROWS: usize = 8;

const PRESSURE_FILL: &str = "bg-success absolute inset-0 origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn group_segments() -> Vec<Segment> {
    vec![
        Segment::new("0.02", "0.02"),
        Segment::new("0.10", "0.10"),
        Segment::new("0.25", "0.25"),
    ]
}

fn bucket_of(price: f64, group: f64, is_bid: bool) -> f64 {
    let place = price / group;
    let mut whole = (place - 0.000_1).ceil();
    if is_bid {
        whole = (place + 0.000_1).floor();
    }
    cents_of(whole * group)
}

fn grouped_levels_of(levels: &[BookLevel], group: f64, is_bid: bool) -> Vec<BookLevel> {
    let mut grouped: Vec<BookLevel> = Vec::new();
    for level in levels {
        let price = bucket_of(level.price, group, is_bid);
        let last = grouped.last_mut().filter(|last| last.price == price);
        if let Some(last) = last {
            last.size += level.size;
            continue;
        }
        grouped.push(BookLevel {
            price,
            size: level.size,
        });
    }
    grouped
}

fn grouped_book_of(price: f64, beat: u32, group: f64) -> Book {
    let book = book_of(price, beat / 2 + 9, DEPTH);
    Book {
        bids: grouped_levels_of(&book.bids, group, true),
        asks: grouped_levels_of(&book.asks, group, false),
    }
}

fn size_of(levels: &[BookLevel]) -> f64 {
    let mut size = 0.0;
    for level in levels.iter().take(ROWS) {
        size += level.size;
    }
    size
}

fn bid_share_of(book: &Book) -> f64 {
    let bids = size_of(&book.bids);
    let asks = size_of(&book.asks);
    let both = bids + asks;
    if both == 0.0 {
        return 0.5;
    }
    bids / both
}

fn group_from(id: &str) -> f64 {
    id.parse::<f64>().unwrap_or(0.02)
}

fn pause_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Hold the book still";
    }
    "Follow the book again"
}

#[component]
pub fn Trading03() -> Element {
    let mut is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let mut group_id = use_signal(|| "0.02".to_string());
    let mut own_prices = use_signal(Vec::<f64>::new);
    let live = board();
    let group = group_from(&group_id.read());
    let book = grouped_book_of(live.price(SYMBOL), live.beat, group);
    let share = bid_share_of(&book);
    let bid_percent = figure_of(share * 100.0, 0);
    let ask_percent = figure_of(100.0 - (share * 100.0).round(), 0);
    let toggle_price = move |price: f64| {
        let mut prices = own_prices.write();
        let place = prices.iter().position(|kept| *kept == price);
        match place {
            Some(place) => {
                prices.remove(place);
            }
            None => prices.push(price),
        }
    };

    rsx! {
        Panel {
            title: "{SYMBOL} order book",
            note: SIMULATED,
            class: "max-w-sm",
            actions: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: pause_label_of(is_running()),
                    onclick: move |_| is_running.toggle(),
                    if is_running() {
                        PauseIcon {}
                    } else {
                        PlayIcon {}
                    }
                }
            },
            div { class: "flex items-center justify-between gap-3 px-4 pb-3",
                span { class: "text-muted-foreground text-xs", "Group prices by" }
                Segments {
                    value: group_id(),
                    segments: group_segments(),
                    label: "Group prices by",
                    on_value_change: move |id: String| group_id.set(id),
                }
            }
            OrderBook {
                bids: book.bids,
                asks: book.asks,
                rows: ROWS,
                own_prices: own_prices(),
                label: "Order book of {SYMBOL}",
                on_pick: toggle_price,
                class: "px-1",
            }
            div { class: "flex flex-col gap-1.5 px-4 pt-3 pb-3 text-xs tabular-nums",
                div { class: "flex justify-between",
                    span { class: "text-success-foreground", "{bid_percent}% bids" }
                    span { class: "text-destructive-ink", "{ask_percent}% asks" }
                }
                span {
                    "aria-hidden": "true",
                    class: "bg-destructive relative h-1 w-full overflow-hidden rounded-full",
                    span { class: PRESSURE_FILL, style: "transform:scaleX({share:.3})" }
                }
            }
            AnimatedSize {
                if own_prices.read().is_empty() {
                    p { class: "text-muted-foreground px-4 pb-4 text-xs",
                        "Press a price to mark a resting order there."
                    }
                } else {
                    div { class: "flex flex-wrap items-center gap-1.5 px-4 pb-4",
                        for price in own_prices() {
                            Button {
                                key: "{price}",
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                class: "tabular-nums",
                                aria_label: "Remove the mark at {figure_of(price, 2)}",
                                onclick: move |_| own_prices.write().retain(|kept| *kept != price),
                                {figure_of(price, 2)}
                                XIcon { class: "size-3" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
