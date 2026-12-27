pub mod facts;
pub mod live;
pub mod market;
pub mod panel;
pub mod ticket;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::EyeIcon;
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::candle_chart::{Candle, CandleChart, LineTone, PriceLine};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetHeader, SheetSide, SheetTitle, SheetTrigger,
};
use crate::components::ui::sparkline::{
    Sparkline, TrendText, figure_of, money_of, signed_money_of,
};

use self::facts::{About, Facts};
use self::live::{Board, Quote, flash_class_of, use_live_board};
use self::market::{INTERVALS, Interval, candles_of, day_values_of, with_last_price};
use self::panel::{FigureRow, Panel, SIMULATED, SymbolCell};
use self::ticket::{Order, OrderKind, OrderTicket, Side};

const CANDLES: usize = 160;

const PAGE: &str = "@container mx-auto w-full max-w-6xl p-4 sm:p-6";

const GRID: &str = "grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_20rem]";

const RELATED_ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] flex h-12 w-full cursor-pointer items-center gap-3 rounded-md px-2 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const RELATED: [&str; 4] = ["KAIO", "HLDN", "ORTL", "LMRA"];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stake {
    symbol: &'static str,
    quantity: u32,
    cost: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Wallet {
    cash: f64,
    stakes: Vec<Stake>,
}

impl Wallet {
    fn new() -> Self {
        Self {
            cash: 9_240.0,
            stakes: vec![Stake {
                symbol: "KAIO",
                quantity: 45,
                cost: 78.4,
            }],
        }
    }

    fn stake(&self, symbol: &str) -> Option<Stake> {
        let found = self.stakes.iter().find(|stake| stake.symbol == symbol);
        found.copied()
    }

    fn held(&self, symbol: &str) -> u32 {
        self.stake(symbol).map_or(0, |stake| stake.quantity)
    }

    fn take(&mut self, order: Order) {
        let before = self.stake(order.symbol).unwrap_or(Stake {
            symbol: order.symbol,
            quantity: 0,
            cost: 0.0,
        });
        self.stakes.retain(|stake| stake.symbol != order.symbol);
        if order.side == Side::Sell {
            self.cash += order.total();
            let quantity = before.quantity.saturating_sub(order.quantity);
            if quantity > 0 {
                self.stakes.push(Stake { quantity, ..before });
            }
            return;
        }
        self.cash -= order.total();
        let quantity = before.quantity + order.quantity;
        let paid = f64::from(before.quantity) * before.cost + order.value();
        let cost = paid / f64::from(quantity.max(1));
        self.stakes.push(Stake {
            quantity,
            cost,
            ..before
        });
    }
}

fn filled_at(order: Order, board: &Board) -> Order {
    Order {
        price: board.price(order.symbol),
        ..order
    }
}

fn is_touched(order: &Order, last: f64) -> bool {
    match (order.kind, order.side) {
        (OrderKind::Market, _) => true,
        (OrderKind::Limit, Side::Buy) | (OrderKind::Stop, Side::Sell) => last <= order.price,
        (OrderKind::Limit, Side::Sell) | (OrderKind::Stop, Side::Buy) => last >= order.price,
    }
}

fn interval_segments() -> Vec<Segment> {
    INTERVALS
        .iter()
        .map(|interval| Segment::new(interval.id(), interval.id()))
        .collect()
}

fn chart_label_of(symbol: &str, interval: Interval) -> String {
    let words = interval.words();
    format!("{symbol}, {words} candles")
}

fn live_candles_of(quote: Quote, interval: Interval) -> Vec<Candle> {
    let candles = candles_of(quote.listing, interval, CANDLES);
    with_last_price(&candles, quote.price)
}

fn cost_lines_of(stake: Option<Stake>) -> Vec<PriceLine> {
    let Some(stake) = stake else {
        return Vec::new();
    };
    vec![PriceLine::new(
        "cost",
        "Your cost",
        stake.cost,
        LineTone::Brand,
    )]
}

fn stake_profit_of(stake: &Stake, price: f64) -> f64 {
    f64::from(stake.quantity) * (price - stake.cost)
}

fn related_of(symbol: &str) -> Vec<&'static str> {
    RELATED
        .into_iter()
        .filter(|other| *other != symbol)
        .collect()
}

fn watch_words_of(is_watched: bool) -> &'static str {
    if is_watched {
        return "Watching";
    }
    "Watch"
}

const NO_STAKE: &str = "You hold none of these shares yet.";

#[component]
fn StakePanel(stake: Option<Stake>, price: f64) -> Element {
    let Some(stake) = stake else {
        return rsx! {
            Panel { title: "Your position",
                p { class: "text-muted-foreground px-4 pb-4 text-[13px]", {NO_STAKE} }
            }
        };
    };
    let profit = stake_profit_of(&stake, price);
    rsx! {
        Panel { title: "Your position",
            dl { class: "flex flex-col px-4 pb-4",
                FigureRow { label: "Shares", "{stake.quantity}" }
                FigureRow { label: "Average cost", {figure_of(stake.cost, 2)} }
                FigureRow { label: "Value", {money_of(f64::from(stake.quantity) * price)} }
                FigureRow { label: "Profit",
                    TrendText { value: profit, text: signed_money_of(profit) }
                }
            }
        }
    }
}

#[component]
fn RelatedList(symbol: &'static str, board: Board, on_pick: EventHandler<&'static str>) -> Element {
    rsx! {
        Panel { title: "People also look at", note: SIMULATED,
            ul { class: "px-2 pb-2",
                for quote in related_of(symbol).into_iter().map(|other| board.quote(other)) {
                    li { key: "{quote.listing.symbol}",
                        button {
                            r#type: "button",
                            class: RELATED_ROW,
                            onclick: move |_| on_pick.call(quote.listing.symbol),
                            span { class: "min-w-0 flex-1",
                                SymbolCell { symbol: quote.listing.symbol, name: quote.listing.name }
                            }
                            Sparkline {
                                values: day_values_of(quote.listing, 24),
                                label: "{quote.listing.symbol} today",
                                class: "w-14 shrink-0",
                            }
                            TrendText { value: quote.change(), class: "w-16 justify-end text-xs" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TradingBlock03() -> Element {
    let is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let mut symbol = use_signal(|| "KAIO");
    let mut interval = use_signal(|| Interval::Day);
    let mut wallet = use_signal(Wallet::new);
    let mut watched = use_signal(|| vec!["HLDN"]);
    let mut is_trading = use_signal(|| false);
    let live = board();
    let quote = live.quote(symbol());
    let listing = quote.listing;
    let stake = wallet.read().stake(listing.symbol);
    let cash = wallet.read().cash;
    let is_watched = watched.read().contains(&listing.symbol);
    let place = move |order: Order| {
        let filled = filled_at(order, &board.peek());
        is_trading.set(false);
        if !is_touched(&order, filled.price) {
            toast::success(format!("Waiting: {}", order.words()), ToastOptions::new());
            return;
        }
        wallet.write().take(filled);
        toast::success(format!("Filled: {}", filled.words()), ToastOptions::new());
    };
    let toggle_watch = move |_: MouseEvent| {
        let symbol = symbol();
        let mut next = watched.peek().clone();
        if next.contains(&symbol) {
            next.retain(|known| *known != symbol);
        } else {
            next.push(symbol);
        }
        watched.set(next);
    };
    rsx! {
        div { class: PAGE,
            header { class: "flex flex-wrap items-center gap-x-4 gap-y-3 pb-5",
                CompanyMark { seed: listing.name, size: CompanyMarkSize::Lg }
                div { class: "min-w-0 flex-1 basis-56",
                    h2 { class: "truncate text-base font-semibold", "{listing.name}" }
                    p { class: "text-muted-foreground text-[13px]", "{listing.symbol}, {listing.sector}" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_pressed: is_watched,
                    onclick: toggle_watch,
                    EyeIcon { class: "size-3.5" }
                    {watch_words_of(is_watched)}
                }
                Sheet { open: is_trading(), on_open_change: move |is_open: bool| is_trading.set(is_open),
                    SheetTrigger { class: cn(&[&button_variants(ButtonVariant::Default, ButtonSize::Sm), "@4xl:hidden"]),
                        "Trade {listing.symbol}"
                    }
                    SheetContent { side: SheetSide::Bottom,
                        SheetHeader {
                            SheetTitle { "Trade {listing.name}" }
                        }
                        for symbol in [listing.symbol] {
                            OrderTicket {
                                key: "{symbol}",
                                symbol: listing.symbol,
                                last: quote.price,
                                cash,
                                held: wallet.read().held(listing.symbol),
                                verb: "Place",
                                on_place: place,
                            }
                        }
                    }
                }
            }
            div { class: GRID,
                div { class: "flex min-w-0 flex-col gap-4",
                    Panel {
                        title: "Price",
                        note: SIMULATED,
                        actions: rsx! {
                            Segments {
                                value: interval().id(),
                                segments: interval_segments(),
                                label: "Candle interval",
                                on_value_change: move |id: String| interval.set(Interval::from_id(&id)),
                            }
                        },
                        div { class: "flex items-baseline gap-3 px-4 pb-2 tabular-nums",
                            span { class: cn(&["text-3xl leading-9 font-semibold", flash_class_of(live.fresh_trend(listing.symbol))]),
                                {figure_of(quote.price, 2)}
                            }
                            TrendText { value: quote.change(), is_chip: true }
                        }
                        div { class: "min-w-0 px-3 pb-3",
                            CandleChart {
                                key: "{listing.symbol}",
                                candles: live_candles_of(quote, interval()),
                                label: chart_label_of(listing.symbol, interval()),
                                height: 320.0,
                                averages: vec![20],
                                lines: cost_lines_of(stake),
                            }
                        }
                    }
                    Facts { quote }
                    About { listing }
                }
                div { class: "flex min-w-0 flex-col gap-4",
                    Panel { title: "Order", note: SIMULATED, class: "hidden @4xl:flex",
                        OrderTicket {
                            key: "{listing.symbol}",
                            symbol: listing.symbol,
                            last: quote.price,
                            cash,
                            held: wallet.read().held(listing.symbol),
                            verb: "Place",
                            on_place: place,
                        }
                    }
                    StakePanel { stake, price: quote.price }
                    RelatedList {
                        symbol: listing.symbol,
                        board: live.clone(),
                        on_pick: move |next: &'static str| symbol.set(next),
                    }
                }
            }
        }
    }
}
