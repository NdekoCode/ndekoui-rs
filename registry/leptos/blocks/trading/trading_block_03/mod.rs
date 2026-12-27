pub mod facts;
pub mod live;
pub mod market;
pub mod panel;
pub mod ticket;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::EyeIcon;
use ndekoui_leptos::toast::{self, ToastOptions};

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
use self::market::{INTERVALS, Interval, candles_of, day_values_of, listing_of, with_last_price};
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

fn stake_facts(stake: Memo<Option<Stake>>, price: Signal<f64>) -> impl IntoView {
    let quantity = move || stake.get().map_or(0, |stake| stake.quantity);
    let cost = move || stake.get().map_or(0.0, |stake| stake.cost);
    let value = move || money_of(f64::from(quantity()) * price.get());
    let profit = Signal::derive(move || {
        let stake = stake.get();
        stake.map_or(0.0, |stake| stake_profit_of(&stake, price.get()))
    });
    let profit_text = Signal::derive(move || signed_money_of(profit.get()));
    view! {
        <dl class="flex flex-col px-4 pb-4">
            <FigureRow label="Shares">{quantity}</FigureRow>
            <FigureRow label="Average cost">{move || figure_of(cost(), 2)}</FigureRow>
            <FigureRow label="Value">{value}</FigureRow>
            <FigureRow label="Profit">
                <TrendText value=profit text=profit_text />
            </FigureRow>
        </dl>
    }
}

#[component]
fn StakePanel(stake: Memo<Option<Stake>>, price: Signal<f64>) -> impl IntoView {
    view! {
        <Panel title="Your position">
            <Show
                when=move || stake.get().is_some()
                fallback=|| {
                    view! {
                        <p class="text-muted-foreground px-4 pb-4 text-[13px]">{NO_STAKE}</p>
                    }
                }
            >
                {stake_facts(stake, price)}
            </Show>
        </Panel>
    }
}

#[component]
fn RelatedList(
    symbol: RwSignal<&'static str>,
    board: RwSignal<Board>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let row = move |other: &'static str| {
        let listing = listing_of(other);
        let change = Signal::derive(move || board.with(|board| board.quote(other).change()));
        view! {
            <li>
                <button type="button" class=RELATED_ROW on:click=move |_| on_pick.run(other)>
                    <span class="min-w-0 flex-1">
                        <SymbolCell symbol=other name=listing.name />
                    </span>
                    <Sparkline
                        values=Signal::stored(day_values_of(listing, 24))
                        label=format!("{other} today")
                        class="w-14 shrink-0"
                    />
                    <TrendText value=change class="w-16 justify-end text-xs" />
                </button>
            </li>
        }
    };
    view! {
        <Panel title="People also look at" note=SIMULATED>
            <ul class="px-2 pb-2">
                <For each=move || related_of(symbol.get()) key=|other| *other children=row />
            </ul>
        </Panel>
    }
}

#[component]
pub fn TradingBlock03() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let symbol = RwSignal::new("KAIO");
    let interval = RwSignal::new(Interval::Day);
    let wallet = RwSignal::new(Wallet::new());
    let watched = RwSignal::new(vec!["HLDN"]);
    let is_trading = RwSignal::new(false);
    let quote = Memo::new(move |_| {
        let symbol = symbol.get();
        board.with(|board| board.quote(symbol))
    });
    let listing = Signal::derive(move || listing_of(symbol.get()));
    let price = Signal::derive(move || quote.get().price);
    let change = Signal::derive(move || quote.get().change());
    let cash = Signal::derive(move || wallet.with(|wallet| wallet.cash));
    let stake = Memo::new(move |_| {
        let symbol = symbol.get();
        wallet.with(|wallet| wallet.stake(symbol))
    });
    let is_watched = Memo::new(move |_| {
        let symbol = symbol.get();
        watched.with(|watched| watched.contains(&symbol))
    });
    let place = Callback::new(move |order: Order| {
        let filled = board.with_untracked(|board| filled_at(order, board));
        is_trading.set(false);
        if !is_touched(&order, filled.price) {
            toast::success(format!("Waiting: {}", order.words()), ToastOptions::new());
            return;
        }
        wallet.update(|wallet| wallet.take(filled));
        toast::success(format!("Filled: {}", filled.words()), ToastOptions::new());
    });
    let toggle_watch = move |_: ev::MouseEvent| {
        let symbol = symbol.get_untracked();
        watched.update(|watched| {
            if watched.contains(&symbol) {
                watched.retain(|known| *known != symbol);
            } else {
                watched.push(symbol);
            }
        });
    };
    let pick = Callback::new(move |next: &'static str| symbol.set(next));
    let ticket = move || {
        let symbol = symbol.get();
        let held = Signal::derive(move || wallet.with(|wallet| wallet.held(symbol)));
        view! {
            <OrderTicket
                symbol=symbol
                last=price
                cash=cash
                held=held
                verb="Place"
                on_place=place
            />
        }
    };
    let name = move || listing.get().name;
    let seed = Signal::derive(move || listing.get().name.to_string());
    let place_words = move || {
        let listing = listing.get();
        format!("{}, {}", listing.symbol, listing.sector)
    };
    let interval_id = Signal::derive(move || interval.get().id().to_string());
    let candles = Memo::new(move |_| live_candles_of(quote.get(), interval.get()));
    let chart_label = Signal::derive(move || chart_label_of(symbol.get(), interval.get()));
    let lines = Signal::derive(move || cost_lines_of(stake.get()));
    let price_class = move || {
        let fresh = board.with(|board| board.fresh_trend(symbol.get()));
        cn(&["text-3xl leading-9 font-semibold", flash_class_of(fresh)])
    };
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Default, ButtonSize::Sm),
        "@4xl:hidden",
    ]);
    view! {
        <div class=PAGE>
            <header class="flex flex-wrap items-center gap-x-4 gap-y-3 pb-5">
                <CompanyMark seed=seed size=CompanyMarkSize::Lg />
                <div class="min-w-0 flex-1 basis-56">
                    <h2 class="truncate text-base font-semibold">{name}</h2>
                    <p class="text-muted-foreground text-[13px]">{place_words}</p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=toggle_watch
                    attr:aria-pressed=move || is_watched.get().to_string()
                >
                    <EyeIcon class="size-3.5" />
                    {move || watch_words_of(is_watched.get())}
                </Button>
                <Sheet
                    open=is_trading
                    on_open_change=move |is_open: bool| is_trading.set(is_open)
                >
                    <SheetTrigger class=trigger_class>
                        "Trade " {move || symbol.get()}
                    </SheetTrigger>
                    <SheetContent side=SheetSide::Bottom>
                        <SheetHeader>
                            <SheetTitle>"Trade " {name}</SheetTitle>
                        </SheetHeader>
                        {ticket}
                    </SheetContent>
                </Sheet>
            </header>
            <div class=GRID>
                <div class="flex min-w-0 flex-col gap-4">
                    <Panel
                        title="Price"
                        note=SIMULATED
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
                            <span class=price_class>{move || figure_of(price.get(), 2)}</span>
                            <TrendText value=change is_chip=true />
                        </div>
                        <div class="min-w-0 px-3 pb-3">
                            <CandleChart
                                candles=candles
                                label=chart_label
                                height=320.0
                                averages=Signal::stored(vec![20])
                                lines=lines
                            />
                        </div>
                    </Panel>
                    <Facts quote=quote />
                    <About listing=listing />
                </div>
                <div class="flex min-w-0 flex-col gap-4">
                    <Panel title="Order" note=SIMULATED class="hidden @4xl:flex">
                        {ticket}
                    </Panel>
                    <StakePanel stake=stake price=price />
                    <RelatedList symbol=symbol board=board on_pick=pick />
                </div>
            </div>
        </div>
    }
}
