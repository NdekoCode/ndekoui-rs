pub mod desk;
pub mod lists;
pub mod live;
pub mod market;
pub mod panel;
pub mod split;
pub mod ticket;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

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
pub fn TradingBlock01() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let desk = RwSignal::new(Desk::new());
    let symbol = RwSignal::new("HLDN");
    let interval = RwSignal::new(Interval::Hour);
    let side_view = RwSignal::new("ticket".to_string());
    let record_view = RwSignal::new("held".to_string());
    let picked_price = RwSignal::new(None::<f64>);
    let left = RwSignal::new(LEFT_ROOM.first);
    let right = RwSignal::new(RIGHT_ROOM.first);
    let bottom = RwSignal::new(BOTTOM_ROOM.first);

    Effect::new(move |_| {
        let live = board.get();
        let has_touched = desk.with_untracked(|desk| desk.has_touched(&live));
        if !has_touched {
            return;
        }
        let mut next = desk.get_untracked();
        let filled = next.settle(&live);
        desk.set(next);
        for order in filled {
            toast::success(placed_words_of(&order, true), ToastOptions::new());
        }
    });

    let quote = Memo::new(move |_| {
        let symbol = symbol.get();
        board.with(|board| board.quote(symbol))
    });
    let last = Signal::derive(move || quote.get().price);
    let change = Signal::derive(move || quote.get().change());
    let book = Memo::new(move |_| {
        let quote = quote.get();
        book_of(quote.price, quote.listing.seed, BOOK_DEPTH)
    });
    let bids = Signal::derive(move || book.get().bids);
    let asks = Signal::derive(move || book.get().asks);
    let cash = Signal::derive(move || desk.with(Desk::available_cash));
    let candles = Memo::new(move |_| live_candles_of(symbol.get(), interval.get(), last.get()));
    let chart_label = Signal::derive(move || chart_label_of(symbol.get(), interval.get()));
    let lines = Signal::derive(move || {
        let symbol = symbol.get();
        desk.with(|desk| chart_lines_of(desk, symbol))
    });
    let own_prices = Signal::derive(move || {
        let symbol = symbol.get();
        desk.with(|desk| own_prices_of(desk, symbol))
    });
    let worth = move || {
        let worth = board.with(|board| desk.with(|desk| worth_of(desk, board)));
        money_of(worth)
    };
    let pick_symbol = Callback::new(move |next: &'static str| {
        picked_price.set(None);
        symbol.set(next);
    });
    let pick_price = Callback::new(move |price: f64| {
        picked_price.set(Some(price));
        side_view.set("ticket".to_string());
    });
    let place = Callback::new(move |order: Order| {
        let last = board.with_untracked(|board| board.price(order.symbol));
        let mut next = desk.get_untracked();
        let is_filled = next.place(order, last);
        desk.set(next);
        let mut next_view = "waiting";
        if is_filled {
            next_view = "held";
        }
        record_view.set(next_view.to_string());
        toast::success(placed_words_of(&order, is_filled), ToastOptions::new());
    });
    let move_line = Callback::new(move |change: LineMove| {
        let Ok(id) = change.id.parse::<u32>() else {
            return;
        };
        desk.update(|desk| desk.reprice(id, cents_of(change.price)));
    });
    let cancel = Callback::new(move |id: u32| desk.update(|desk| desk.cancel(id)));
    let toggle =
        move |_: ev::MouseEvent| is_running.update(|is_running| *is_running = !*is_running);
    let pause_label = move || pause_label_of(is_running.get());
    let is_ticket = Memo::new(move |_| side_view.with(|view| view == "ticket"));
    let is_held = Memo::new(move |_| record_view.with(|view| view == "held"));
    let interval_id = Signal::derive(move || interval.get().id().to_string());
    let name = Signal::derive(move || quote.get().listing.name.to_string());
    let symbol_title = Signal::derive(move || symbol.get().to_string());
    let book_label = Signal::derive(move || format!("{} order book", symbol.get()));
    let records = Signal::derive(move || desk.with(record_segments));
    let sizes = move || sizes_style_of(left.get(), right.get(), bottom.get());
    let ticket = move || {
        let symbol = symbol.get();
        let held = Signal::derive(move || desk.with(|desk| desk.sellable(symbol)));
        view! {
            <OrderTicket
                symbol=symbol
                last=last
                cash=cash
                held=held
                picked_price=picked_price
                verb="Place"
                on_place=place
            />
        }
    };
    let order_book = move || {
        view! {
            <OrderBook
                bids=bids
                asks=asks
                label=book_label
                rows=BOOK_DEPTH
                own_prices=own_prices
                on_pick=pick_price
            />
        }
    };

    view! {
        <div class=DESK style=sizes>
            <header class="flex flex-wrap items-center justify-between gap-3 pb-3">
                <div class="flex flex-wrap items-baseline gap-x-5 gap-y-1 tabular-nums">
                    <h2 class="text-base font-semibold">"Trading desk"</h2>
                    <p class="text-[13px]">
                        <span class="text-muted-foreground">"Account "</span>
                        <span class="font-medium">{worth}</span>
                    </p>
                    <p class="text-[13px]">
                        <span class="text-muted-foreground">"Free cash "</span>
                        <span class="font-medium">{move || money_of(cash.get())}</span>
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    on_click=toggle
                    attr:aria-label=pause_label
                >
                    <Show when=move || is_running.get() fallback=|| view! { <PlayIcon /> }>
                        <PauseIcon />
                    </Show>
                </Button>
            </header>
            <div class=AREAS>
                <div class=LEFT>
                    <Panel title="Watchlist" class="min-h-0 flex-1">
                        <Watchlist board=board symbol=symbol on_pick=pick_symbol />
                    </Panel>
                </div>
                <ResizeHandle
                    label="Resize the watchlist"
                    edge=Edge::Left
                    room=LEFT_ROOM
                    size=left
                />
                <div class=CENTER>
                    <Panel
                        title=name
                        note=SIMULATED
                        class="flex-1"
                        actions=move || {
                            view! {
                                <Segments
                                    value=interval_id
                                    segments=interval_segments()
                                    label="Candle interval"
                                    on_value_change=move |id: String| {
                                        interval.set(Interval::from_id(&id))
                                    }
                                />
                            }
                        }
                    >
                        <div class="flex items-baseline gap-3 px-4 pb-2 tabular-nums">
                            <span class="text-2xl leading-8 font-semibold">
                                {move || figure_of(last.get(), 2)}
                            </span>
                            <TrendText value=change class="text-[13px]" />
                        </div>
                        <div class="min-w-0 px-3 pb-3">
                            <CandleChart
                                candles=candles
                                label=chart_label
                                height=400.0
                                averages=Signal::stored(vec![20])
                                lines=lines
                                on_line_move=move_line
                            />
                        </div>
                    </Panel>
                </div>
                <ResizeHandle
                    label="Resize the order area"
                    edge=Edge::Right
                    room=RIGHT_ROOM
                    size=right
                />
                <div class=RIGHT>
                    <Panel title=symbol_title class="min-h-0 flex-1">
                        <div class="px-4 pb-3">
                            <Segments
                                value=side_view
                                segments=side_segments()
                                label="Order area"
                                class="w-full"
                                on_value_change=move |id: String| side_view.set(id)
                            />
                        </div>
                        <div class="min-h-0 flex-1 overflow-y-auto">
                            <Show when=move || is_ticket.get() fallback=order_book>
                                {ticket}
                            </Show>
                        </div>
                    </Panel>
                </div>
            </div>
            <ResizeHandle
                label="Resize the positions"
                edge=Edge::Bottom
                room=BOTTOM_ROOM
                size=bottom
            />
            <div class=BOTTOM>
                <Panel
                    title="Your trades"
                    class="min-h-0 flex-1"
                    actions=move || {
                        view! {
                            <Segments
                                value=record_view
                                segments=records
                                label="Trades shown"
                                on_value_change=move |id: String| record_view.set(id)
                            />
                        }
                    }
                >
                    <div class="min-h-0 flex-1 overflow-y-auto">
                        <Show
                            when=move || is_held.get()
                            fallback=move || {
                                view! { <OrderList desk=desk on_cancel=cancel /> }
                            }
                        >
                            <HoldingList desk=desk board=board on_pick=pick_symbol />
                        </Show>
                    </div>
                </Panel>
            </div>
        </div>
    }
}
