pub mod facts;
pub mod live;
pub mod market;
pub mod panel;
pub mod ticket;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::EyeIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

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
use self::live::{Board, Quote, flash_look_of, use_live_board};
use self::market::{INTERVALS, Interval, candles_of, day_values_of, with_last_price};
use self::panel::{FigureRow, Panel, SIMULATED, SymbolCell};
use self::ticket::{Order, OrderKind, OrderTicket, Side};

const CANDLES: usize = 160;

fn page_look() -> Look {
    Look::new()
        .container()
        .mx_auto()
        .w_full()
        .max_w(rems(72.0))
        .p_4()
        .sm(|look| look.p_6())
}

fn grid_look() -> Look {
    Look::new().grid().gap_4().at_container(px(896.0), |look| {
        look.grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
    })
}

fn related_row_look() -> Look {
    Look::new()
        .flex()
        .h_12()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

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

struct StakePanel {
    key: Key,
    stake: Option<Stake>,
    price: f64,
}

component!(StakePanel);

impl StakePanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            stake: None,
            price: 0.0,
        }
    }

    pub fn stake(mut self, stake: Stake) -> Self {
        self.stake = Some(stake);
        self
    }

    pub fn price(mut self, price: f64) -> Self {
        self.price = price;
        self
    }
}

impl RenderOnce for StakePanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { stake, price, .. } = self;

        let Some(stake) = stake else {
            return Panel::new()
                .title("Your position")
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_4()
                                .pb_4()
                                .text_size(px(13.0)),
                        )
                        .child(NO_STAKE),
                )
                .into_any_element();
        };
        let profit = stake_profit_of(&stake, price);
        Panel::new()
            .title("Your position")
            .child(
                div()
                    .look(Look::new().flex().flex_col().px_4().pb_4())
                    .child(
                        FigureRow::new()
                            .label("Shares")
                            .child(stake.quantity.to_string()),
                    )
                    .child(
                        FigureRow::new()
                            .label("Average cost")
                            .child(figure_of(stake.cost, 2)),
                    )
                    .child(
                        FigureRow::new()
                            .label("Value")
                            .child(money_of(f64::from(stake.quantity) * price)),
                    )
                    .child(
                        FigureRow::new()
                            .label("Profit")
                            .child(TrendText::new().value(profit).text(signed_money_of(profit))),
                    ),
            )
            .into_any_element()
    }
}

struct RelatedList {
    key: Key,
    symbol: &'static str,
    board: Board,
    on_pick: EventHandler<&'static str>,
}

component!(RelatedList);

impl RelatedList {
    #[track_caller]
    pub fn new(board: Board) -> Self {
        Self {
            key: Key::here(),
            symbol: "",
            board,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = symbol;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for RelatedList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            symbol,
            board,
            on_pick,
            ..
        } = self;

        Panel::new()
            .title("People also look at")
            .note(SIMULATED)
            .child(
                div()
                    .look(Look::new().px_2().pb_2())
                    .role(Role::List)
                    .children(
                        related_of(symbol)
                            .into_iter()
                            .map(|other| board.quote(other))
                            .map(|quote| {
                                div().id(quote.listing.symbol).child(
                                    html::button()
                                        .look(related_row_look())
                                        .on_click({
                                            let on_pick = on_pick.clone();
                                            let quote = quote.clone();
                                            move |_| on_pick.call(quote.listing.symbol)
                                        })
                                        .child(
                                            div().look(Look::new().min_w_0().flex_1()).child(
                                                SymbolCell::new()
                                                    .symbol(quote.listing.symbol)
                                                    .name(quote.listing.name),
                                            ),
                                        )
                                        .child(
                                            Sparkline::new()
                                                .look(Look::new().w(rems(3.5)).flex_shrink_0())
                                                .values(day_values_of(quote.listing, 24))
                                                .label(format!("{} today", quote.listing.symbol)),
                                        )
                                        .child(
                                            TrendText::new()
                                                .look(
                                                    Look::new()
                                                        .w_16()
                                                        .justify_end()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .value(quote.change()),
                                        ),
                                )
                            }),
                    ),
            )
    }
}

pub struct TradingBlock03 {
    key: Key,
}

component!(TradingBlock03);
ndekoui_gpui::default_new!(TradingBlock03);

#[allow(dead_code)]
impl TradingBlock03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TradingBlock03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let symbol = use_signal(window, cx, || "KAIO");
        let interval = use_signal(window, cx, || Interval::Day);
        let wallet = use_signal(window, cx, Wallet::new);
        let watched = use_signal(window, cx, || vec!["HLDN"]);
        let is_trading = use_signal(window, cx, || false);
        let live = board();
        let quote = live.quote(symbol());
        let listing = quote.listing;
        let stake = wallet.read().stake(listing.symbol);
        let cash = wallet.read().cash;
        let is_watched = watched.read().contains(&listing.symbol);
        let place = {
            let is_trading = is_trading.clone();
            let wallet = wallet.clone();
            move |order: Order| {
                let filled = filled_at(order, &board.peek());
                is_trading.set(false);
                if !is_touched(&order, filled.price) {
                    toast::success(format!("Waiting: {}", order.words()), ToastOptions::new());
                    return;
                }
                wallet.write().take(filled);
                toast::success(format!("Filled: {}", filled.words()), ToastOptions::new());
            }
        };
        let toggle_watch = {
            let symbol = symbol.clone();
            move |_: ClickEvent| {
                let symbol = symbol();
                let mut next = watched.peek().clone();
                if next.contains(&symbol) {
                    next.retain(|known| *known != symbol);
                } else {
                    next.push(symbol);
                }
                watched.set(next);
            }
        };
        div()
            .look(page_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_3()
                            .pb_5(),
                    )
                    .child(
                        CompanyMark::new()
                            .seed(listing.name)
                            .size(CompanyMarkSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().flex_basis(rems(14.0)))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(listing.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(format!("{}, {}", listing.symbol, listing.sector)),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .aria_pressed(is_watched)
                            .on_click(toggle_watch)
                            .child(EyeIcon::new().look(Look::new().size_3p5()))
                            .child(watch_words_of(is_watched)),
                    )
                    .child(
                        Sheet::new()
                            .open(is_trading())
                            .on_open_change(move |is_open: bool| is_trading.set(is_open))
                            .child(
                                SheetTrigger::new()
                                    .look(cn([
                                        button_variants(ButtonVariant::Default, ButtonSize::Sm),
                                        Look::new().at_container(px(896.0), |look| look.hidden()),
                                    ]))
                                    .child(format!("Trade {}", listing.symbol)),
                            )
                            .child(
                                SheetContent::new()
                                    .side(SheetSide::Bottom)
                                    .child(SheetHeader::new().child(
                                        SheetTitle::new().child(format!("Trade {}", listing.name)),
                                    ))
                                    .children([listing.symbol].into_iter().map(|symbol| {
                                        OrderTicket::new()
                                            .key(symbol)
                                            .symbol(listing.symbol)
                                            .last(quote.price)
                                            .cash(cash)
                                            .held(wallet.read().held(listing.symbol))
                                            .verb("Place")
                                            .on_place(place)
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .look(grid_look())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_4())
                            .child(
                                Panel::new()
                                    .title("Price")
                                    .note(SIMULATED)
                                    .actions(
                                        Segments::new()
                                            .value(interval().id())
                                            .segments(interval_segments())
                                            .label("Candle interval")
                                            .on_value_change({
                                                let interval = interval.clone();
                                                move |id: String| {
                                                    interval.set(Interval::from_id(&id))
                                                }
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
                                                    .look(cn([
                                                        Look::new()
                                                            .text_3xl()
                                                            .line_height(rems(2.25))
                                                            .font_weight(FontWeight::SEMIBOLD),
                                                        flash_look_of(
                                                            live.fresh_trend(listing.symbol),
                                                        ),
                                                    ]))
                                                    .child(figure_of(quote.price, 2)),
                                            )
                                            .child(
                                                TrendText::new()
                                                    .value(quote.change())
                                                    .is_chip(true),
                                            ),
                                    )
                                    .child(
                                        div().look(Look::new().min_w_0().px_3().pb_3()).child(
                                            CandleChart::new()
                                                .key(listing.symbol)
                                                .candles(live_candles_of(quote, interval()))
                                                .label(chart_label_of(listing.symbol, interval()))
                                                .height(320.0)
                                                .averages(vec![20])
                                                .lines(cost_lines_of(stake)),
                                        ),
                                    ),
                            )
                            .child(Facts::new(quote))
                            .child(About::new(listing)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_4())
                            .child(
                                Panel::new()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .at_container(px(896.0), |look| look.flex()),
                                    )
                                    .title("Order")
                                    .note(SIMULATED)
                                    .child(
                                        OrderTicket::new()
                                            .key(listing.symbol)
                                            .symbol(listing.symbol)
                                            .last(quote.price)
                                            .cash(cash)
                                            .held(wallet.read().held(listing.symbol))
                                            .verb("Place")
                                            .on_place(place),
                                    ),
                            )
                            .child(
                                StakePanel::new()
                                    .when_some(stake, |parent, stake| parent.stake(stake))
                                    .price(quote.price),
                            )
                            .child(
                                RelatedList::new(live.clone())
                                    .symbol(listing.symbol)
                                    .on_pick(move |next: &'static str| symbol.set(next)),
                            ),
                    ),
            )
    }
}
