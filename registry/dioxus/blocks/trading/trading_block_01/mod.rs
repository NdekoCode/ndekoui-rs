pub mod desk;
pub mod lists;
pub mod live;
pub mod market;
pub mod panel;
pub mod split;
pub mod ticket;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::candle_chart::{Candle, CandleChart, LineMove, LineTone, PriceLine};
use crate::components::ui::order_book::OrderBook;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{TrendText, figure_of, money_of};

use self::desk::Desk;
use self::lists::{HoldingList, OrderList, Watchlist};
use self::live::{Board, use_live_board};
use self::market::{
    INTERVALS, Interval, book_of, candles_of, cents_of, listing_of, with_last_price,
};
use self::panel::{Panel, SIMULATED};
use self::split::{Edge, ResizeHandle, Room};
use self::ticket::{Order, OrderTicket};

const CANDLES: usize = 160;

const BOOK_DEPTH: usize = 9;

const LEFT_ROOM: Room = Room {
    first: 248.0,
    least: 200.0,
    most: 340.0,
};

const RIGHT_ROOM: Room = Room {
    first: 312.0,
    least: 280.0,
    most: 400.0,
};

const BOTTOM_ROOM: Room = Room {
    first: 208.0,
    least: 140.0,
    most: 380.0,
};

const DESK: &str = "@container mx-auto w-full max-w-[96rem] p-3 sm:p-4";

const AREAS: &str = "flex flex-col gap-3 @4xl:flex-row @4xl:gap-0";

const LEFT: &str =
    "flex max-h-72 min-w-0 flex-col @4xl:h-[38rem] @4xl:max-h-none @4xl:w-(--left) @4xl:shrink-0";

const CENTER: &str = "flex min-w-0 flex-1 flex-col @4xl:h-[38rem]";

const RIGHT: &str = "flex min-w-0 flex-col @4xl:h-[38rem] @4xl:w-(--right) @4xl:shrink-0";

const BOTTOM: &str = "mt-3 flex min-w-0 flex-col @4xl:mt-0 @4xl:h-(--bottom)";

fn interval_segments() -> Vec<Segment> {
    INTERVALS
        .iter()
        .map(|interval| Segment::new(interval.id(), interval.id()))
        .collect()
}

fn side_segments() -> Vec<Segment> {
    vec![
        Segment::new("ticket", "Order"),
        Segment::new("book", "Order book"),
    ]
}

fn record_segments(desk: &Desk) -> Vec<Segment> {
    let held = desk.holdings.len();
    let waiting = desk.orders.len();
    vec![
        Segment::new("held", format!("Positions {held}")),
        Segment::new("waiting", format!("Orders {waiting}")),
    ]
}

fn sizes_style_of(left: f64, right: f64, bottom: f64) -> String {
    format!("--left:{left}px;--right:{right}px;--bottom:{bottom}px")
}

fn chart_label_of(symbol: &str, interval: Interval) -> String {
    let words = interval.words();
    format!("{symbol}, {words} candles")
}

fn live_candles_of(symbol: &str, interval: Interval, last: f64) -> Vec<Candle> {
    let candles = candles_of(listing_of(symbol), interval, CANDLES);
    with_last_price(&candles, last)
}

fn chart_lines_of(desk: &Desk, symbol: &str) -> Vec<PriceLine> {
    let mut lines = Vec::new();
    if let Some(holding) = desk.holding(symbol) {
        lines.push(PriceLine::new(
            "cost",
            "Your cost",
            holding.cost,
            LineTone::Neutral,
        ));
    }
    for working in &desk.orders {
        if working.order.symbol == symbol {
            let id = working.id.to_string();
            let words = working.order.words();
            let line = PriceLine::new(id, words, working.order.price, LineTone::Brand);
            lines.push(line.draggable());
        }
    }
    lines
}

fn own_prices_of(desk: &Desk, symbol: &str) -> Vec<f64> {
    desk.orders
        .iter()
        .filter(|working| working.order.symbol == symbol)
        .map(|working| working.order.price)
        .collect()
}

fn worth_of(desk: &Desk, board: &Board) -> f64 {
    let mut worth = desk.cash;
    for holding in &desk.holdings {
        worth += f64::from(holding.quantity) * board.price(holding.symbol);
    }
    worth
}

fn placed_words_of(order: &Order, is_filled: bool) -> String {
    let words = order.words();
    if is_filled {
        return format!("Filled: {words}");
    }
    format!("Waiting: {words}")
}

fn pause_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause the prices";
    }
    "Resume the prices"
}

#[component]
pub fn TradingBlock01() -> Element {
    let mut is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let mut desk = use_signal(Desk::new);
    let mut symbol = use_signal(|| "HLDN");
    let mut interval = use_signal(|| Interval::Hour);
    let mut side_view = use_signal(|| "ticket".to_string());
    let mut record_view = use_signal(|| "held".to_string());
    let mut picked_price = use_signal(|| None::<f64>);
    let mut left = use_signal(|| LEFT_ROOM.first);
    let mut right = use_signal(|| RIGHT_ROOM.first);
    let mut bottom = use_signal(|| BOTTOM_ROOM.first);

    use_effect(move || {
        let live = board();
        let has_touched = desk.peek().has_touched(&live);
        if !has_touched {
            return;
        }
        let filled = desk.write().settle(&live);
        for order in filled {
            toast::success(placed_words_of(&order, true), ToastOptions::new());
        }
    });

    let live = board();
    let current_desk = desk();
    let quote = live.quote(symbol());
    let listing = quote.listing;
    let book = book_of(quote.price, listing.seed, BOOK_DEPTH);
    let is_ticket = side_view.read().as_str() == "ticket";
    let is_held = record_view.read().as_str() == "held";
    let pick_symbol = move |next: &'static str| {
        picked_price.set(None);
        symbol.set(next);
    };
    let pick_price = move |price: f64| {
        picked_price.set(Some(price));
        side_view.set("ticket".to_string());
    };
    let place = move |order: Order| {
        let last = board.peek().price(order.symbol);
        let is_filled = desk.write().place(order, last);
        let mut next_view = "waiting";
        if is_filled {
            next_view = "held";
        }
        record_view.set(next_view.to_string());
        toast::success(placed_words_of(&order, is_filled), ToastOptions::new());
    };
    let move_line = move |change: LineMove| {
        let Ok(id) = change.id.parse::<u32>() else {
            return;
        };
        desk.write().reprice(id, cents_of(change.price));
    };

    rsx! {
        div { class: DESK, style: sizes_style_of(left(), right(), bottom()),
            header { class: "flex flex-wrap items-center justify-between gap-3 pb-3",
                div { class: "flex flex-wrap items-baseline gap-x-5 gap-y-1 tabular-nums",
                    h2 { class: "text-base font-semibold", "Trading desk" }
                    p { class: "text-[13px]",
                        span { class: "text-muted-foreground", "Account " }
                        span { class: "font-medium", {money_of(worth_of(&current_desk, &live))} }
                    }
                    p { class: "text-[13px]",
                        span { class: "text-muted-foreground", "Free cash " }
                        span { class: "font-medium", {money_of(current_desk.available_cash())} }
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    aria_label: pause_label_of(is_running()),
                    onclick: move |_| is_running.toggle(),
                    if is_running() {
                        PauseIcon {}
                    } else {
                        PlayIcon {}
                    }
                }
            }
            div { class: AREAS,
                div { class: LEFT,
                    Panel { title: "Watchlist", class: "min-h-0 flex-1",
                        Watchlist { board: live.clone(), symbol: symbol(), on_pick: pick_symbol }
                    }
                }
                ResizeHandle {
                    label: "Resize the watchlist",
                    edge: Edge::Left,
                    room: LEFT_ROOM,
                    size: left(),
                    on_resize: move |size: f64| left.set(size),
                }
                div { class: CENTER,
                    Panel {
                        title: listing.name,
                        note: SIMULATED,
                        class: "flex-1",
                        actions: rsx! {
                            Segments {
                                value: interval().id(),
                                segments: interval_segments(),
                                label: "Candle interval",
                                on_value_change: move |id: String| interval.set(Interval::from_id(&id)),
                            }
                        },
                        div { class: "flex items-baseline gap-3 px-4 pb-2 tabular-nums",
                            span { class: "text-2xl leading-8 font-semibold", {figure_of(quote.price, 2)} }
                            TrendText { value: quote.change(), class: "text-[13px]" }
                        }
                        div { class: "min-w-0 px-3 pb-3",
                            CandleChart {
                                key: "{listing.symbol}",
                                candles: live_candles_of(listing.symbol, interval(), quote.price),
                                label: chart_label_of(listing.symbol, interval()),
                                height: 400.0,
                                averages: vec![20],
                                lines: chart_lines_of(&current_desk, listing.symbol),
                                on_line_move: move_line,
                            }
                        }
                    }
                }
                ResizeHandle {
                    label: "Resize the order area",
                    edge: Edge::Right,
                    room: RIGHT_ROOM,
                    size: right(),
                    on_resize: move |size: f64| right.set(size),
                }
                div { class: RIGHT,
                    Panel { title: listing.symbol, class: "min-h-0 flex-1",
                        div { class: "px-4 pb-3",
                            Segments {
                                value: side_view(),
                                segments: side_segments(),
                                label: "Order area",
                                class: "w-full",
                                on_value_change: move |id: String| side_view.set(id),
                            }
                        }
                        div { class: "min-h-0 flex-1 overflow-y-auto",
                            if is_ticket {
                                OrderTicket {
                                    key: "{listing.symbol}",
                                    symbol: listing.symbol,
                                    last: quote.price,
                                    cash: current_desk.available_cash(),
                                    held: current_desk.sellable(listing.symbol),
                                    picked_price: picked_price(),
                                    verb: "Place",
                                    on_place: place,
                                }
                            } else {
                                OrderBook {
                                    bids: book.bids,
                                    asks: book.asks,
                                    label: "{listing.symbol} order book",
                                    rows: BOOK_DEPTH,
                                    own_prices: own_prices_of(&current_desk, listing.symbol),
                                    on_pick: pick_price,
                                }
                            }
                        }
                    }
                }
            }
            ResizeHandle {
                label: "Resize the positions",
                edge: Edge::Bottom,
                room: BOTTOM_ROOM,
                size: bottom(),
                on_resize: move |size: f64| bottom.set(size),
            }
            div { class: BOTTOM,
                Panel {
                    title: "Your trades",
                    class: "min-h-0 flex-1",
                    actions: rsx! {
                        Segments {
                            value: record_view(),
                            segments: record_segments(&current_desk),
                            label: "Trades shown",
                            on_value_change: move |id: String| record_view.set(id),
                        }
                    },
                    div { class: "min-h-0 flex-1 overflow-y-auto",
                        if is_held {
                            HoldingList { desk: current_desk.clone(), board: live, on_pick: pick_symbol }
                        } else {
                            OrderList {
                                orders: current_desk.orders.clone(),
                                on_cancel: move |id: u32| desk.write().cancel(id),
                            }
                        }
                    }
                }
            }
        }
    }
}
