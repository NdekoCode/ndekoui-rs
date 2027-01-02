pub mod desk;
pub mod lists;
pub mod live;
pub mod market;
pub mod panel;
pub mod split;
pub mod ticket;

use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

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

fn desk_look() -> Look {
    Look::new()
        .container()
        .mx_auto()
        .w_full()
        .max_w(rems(96.0))
        .p_3()
        .sm(|look| look.p_4())
}

fn areas_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_3()
        .at_container(px(896.0), |look| look.flex_row().gap_0())
}

fn left_look() -> Look {
    Look::new()
        .flex()
        .max_h_72()
        .min_w_0()
        .flex_col()
        .at_container(px(896.0), |look| {
            look.h(rems(38.0))
                .max_h_auto()
                .using(|look, vars| look.w(vars.px("left")))
                .flex_shrink_0()
        })
}

fn center_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .at_container(px(896.0), |look| look.h(rems(38.0)))
}

fn right_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_col()
        .at_container(px(896.0), |look| {
            look.h(rems(38.0))
                .using(|look, vars| look.w(vars.px("right")))
                .flex_shrink_0()
        })
}

fn bottom_look() -> Look {
    Look::new()
        .mt_3()
        .flex()
        .min_w_0()
        .flex_col()
        .at_container(px(896.0), |look| {
            look.mt_0().using(|look, vars| look.h(vars.px("bottom")))
        })
}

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

fn sizes_style_of(left: f64, right: f64, bottom: f64) -> Look {
    Look::new()
        .var("left", px(left as f32))
        .var("right", px(right as f32))
        .var("bottom", px(bottom as f32))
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

pub struct TradingBlock01 {
    key: Key,
}

component!(TradingBlock01);
ndekoui_gpui::default_new!(TradingBlock01);

#[allow(dead_code)]
impl TradingBlock01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TradingBlock01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let desk = use_signal(window, cx, Desk::new);
        let symbol = use_signal(window, cx, || "HLDN");
        let interval = use_signal(window, cx, || Interval::Hour);
        let side_view = use_signal(window, cx, || "ticket".to_string());
        let record_view = use_signal(window, cx, || "held".to_string());
        let picked_price = use_signal(window, cx, || None::<f64>);
        let left = use_signal(window, cx, || LEFT_ROOM.first);
        let right = use_signal(window, cx, || RIGHT_ROOM.first);
        let bottom = use_signal(window, cx, || BOTTOM_ROOM.first);

        use_effect(window, cx, {
            let board = board.clone();
            let desk = desk.clone();
            move || {
                let live = board();
                let has_touched = desk.peek().has_touched(&live);
                if !has_touched {
                    return;
                }
                let filled = desk.write().settle(&live);
                for order in filled {
                    toast::success(placed_words_of(&order, true), ToastOptions::new());
                }
            }
        });

        let live = board();
        let current_desk = desk();
        let quote = live.quote(symbol());
        let listing = quote.listing;
        let book = book_of(quote.price, listing.seed, BOOK_DEPTH);
        let is_ticket = side_view.read().as_str() == "ticket";
        let is_held = record_view.read().as_str() == "held";
        let pick_symbol = {
            let picked_price = picked_price.clone();
            let symbol = symbol.clone();
            move |next: &'static str| {
                picked_price.set(None);
                symbol.set(next);
            }
        };
        let pick_price = {
            let picked_price = picked_price.clone();
            let side_view = side_view.clone();
            move |price: f64| {
                picked_price.set(Some(price));
                side_view.set("ticket".to_string());
            }
        };
        let place = {
            let desk = desk.clone();
            let record_view = record_view.clone();
            move |order: Order| {
                let last = board.peek().price(order.symbol);
                let is_filled = desk.write().place(order, last);
                let mut next_view = "waiting";
                if is_filled {
                    next_view = "held";
                }
                record_view.set(next_view.to_string());
                toast::success(placed_words_of(&order, is_filled), ToastOptions::new());
            }
        };
        let move_line = {
            let desk = desk.clone();
            move |change: LineMove| {
                let Ok(id) = change.id.parse::<u32>() else {
                    return;
                };
                desk.write().reprice(id, cents_of(change.price));
            }
        };

        div()
            .look(cn([desk_look(), sizes_style_of(left(), right(), bottom())]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .pb_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_baseline()
                                    .gap_x_5()
                                    .gap_y_1()
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Trading desk"),
                            )
                            .child(
                                html::inline()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Account "),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child(money_of(worth_of(&current_desk, &live))),
                                    ),
                            )
                            .child(
                                html::inline()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Free cash "),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child(money_of(current_desk.available_cash())),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::IconSm)
                            .aria_label(pause_label_of(is_running()))
                            .on_click({
                                let is_running = is_running.clone();
                                move |_| is_running.toggle()
                            })
                            .map(|parent| {
                                if is_running() {
                                    return parent.child(PauseIcon::new());
                                }
                                parent.child(PlayIcon::new())
                            }),
                    ),
            )
            .child(
                div()
                    .look(areas_look())
                    .child(
                        div().look(left_look()).child(
                            Panel::new()
                                .look(Look::new().min_h_0().flex_1())
                                .title("Watchlist")
                                .child(
                                    Watchlist::new(live.clone())
                                        .symbol(symbol())
                                        .on_pick(pick_symbol),
                                ),
                        ),
                    )
                    .child(
                        ResizeHandle::new(Edge::Left, LEFT_ROOM)
                            .label("Resize the watchlist")
                            .size(left())
                            .on_resize(move |size: f64| left.set(size)),
                    )
                    .child(
                        div().look(center_look()).child(
                            Panel::new()
                                .look(Look::new().flex_1())
                                .title(listing.name)
                                .note(SIMULATED)
                                .actions(
                                    Segments::new()
                                        .value(interval().id())
                                        .segments(interval_segments())
                                        .label("Candle interval")
                                        .on_value_change({
                                            let interval = interval.clone();
                                            move |id: String| interval.set(Interval::from_id(&id))
                                        })
                                        .into_any_element(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_baseline()
                                                .gap_3()
                                                .px_4()
                                                .pb_2()
                                                .tabular(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_2xl()
                                                        .line_height(rems(2.0))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(figure_of(quote.price, 2)),
                                        )
                                        .child(
                                            TrendText::new()
                                                .look(Look::new().text_size(px(13.0)))
                                                .value(quote.change()),
                                        ),
                                )
                                .child(
                                    div().look(Look::new().min_w_0().px_3().pb_3()).child(
                                        CandleChart::new()
                                            .key(listing.symbol)
                                            .candles(live_candles_of(
                                                listing.symbol,
                                                interval(),
                                                quote.price,
                                            ))
                                            .label(chart_label_of(listing.symbol, interval()))
                                            .height(400.0)
                                            .averages(vec![20])
                                            .lines(chart_lines_of(&current_desk, listing.symbol))
                                            .on_line_move(move_line),
                                    ),
                                ),
                        ),
                    )
                    .child(
                        ResizeHandle::new(Edge::Right, RIGHT_ROOM)
                            .label("Resize the order area")
                            .size(right())
                            .on_resize(move |size: f64| right.set(size)),
                    )
                    .child(
                        div().look(right_look()).child(
                            Panel::new()
                                .look(Look::new().min_h_0().flex_1())
                                .title(listing.symbol)
                                .child(
                                    div().look(Look::new().px_4().pb_3()).child(
                                        Segments::new()
                                            .look(Look::new().w_full())
                                            .value(side_view())
                                            .segments(side_segments())
                                            .label("Order area")
                                            .on_value_change(move |id: String| side_view.set(id)),
                                    ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                                        .map(|parent| {
                                            if is_ticket {
                                                return parent.child(
                                                    OrderTicket::new()
                                                        .key(listing.symbol)
                                                        .symbol(listing.symbol)
                                                        .last(quote.price)
                                                        .cash(current_desk.available_cash())
                                                        .held(current_desk.sellable(listing.symbol))
                                                        .when_some(
                                                            picked_price(),
                                                            |parent, picked_price| {
                                                                parent.picked_price(picked_price)
                                                            },
                                                        )
                                                        .verb("Place")
                                                        .on_place(place),
                                                );
                                            }
                                            parent.child(
                                                OrderBook::new()
                                                    .bids(book.bids)
                                                    .asks(book.asks)
                                                    .label(format!("{} order book", listing.symbol))
                                                    .rows(BOOK_DEPTH)
                                                    .own_prices(own_prices_of(
                                                        &current_desk,
                                                        listing.symbol,
                                                    ))
                                                    .on_pick(pick_price),
                                            )
                                        }),
                                ),
                        ),
                    ),
            )
            .child(
                ResizeHandle::new(Edge::Bottom, BOTTOM_ROOM)
                    .label("Resize the positions")
                    .size(bottom())
                    .on_resize(move |size: f64| bottom.set(size)),
            )
            .child(
                div().look(bottom_look()).child(
                    Panel::new()
                        .look(Look::new().min_h_0().flex_1())
                        .title("Your trades")
                        .actions(
                            Segments::new()
                                .value(record_view())
                                .segments(record_segments(&current_desk))
                                .label("Trades shown")
                                .on_value_change(move |id: String| record_view.set(id))
                                .into_any_element(),
                        )
                        .child(
                            div()
                                .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                                .map(|parent| {
                                    if is_held {
                                        return parent.child(
                                            HoldingList::new(current_desk.clone(), live)
                                                .on_pick(pick_symbol),
                                        );
                                    }
                                    parent.child(
                                        OrderList::new(current_desk.orders.clone())
                                            .on_cancel(move |id: u32| desk.write().cancel(id)),
                                    )
                                }),
                        ),
                ),
            )
    }
}
