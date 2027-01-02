use ndekoui_gpui::prelude::*;

use super::data::{LISTINGS, Listing, STARTING_CASH, STARTING_LOTS, STARTING_ORDERS};
use super::format::{
    cents_of, clock_of, count_label_of, grouped_of, money_of, percent_of, price_of, signed_money_of,
};
use super::geometry::{Frame, frame_of};
use super::market::{Candle, Market};

const SHOWN_CANDLES: usize = 48;

const MOST_SHARES: u32 = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Markets,
    Chart,
    Book,
    Trade,
    Account,
}

pub const PANES: [Pane; 5] = [
    Pane::Markets,
    Pane::Chart,
    Pane::Book,
    Pane::Trade,
    Pane::Account,
];

impl Pane {
    pub fn label(self) -> &'static str {
        match self {
            Self::Markets => "Markets",
            Self::Chart => "Chart",
            Self::Book => "Book",
            Self::Trade => "Trade",
            Self::Account => "Account",
        }
    }
}

pub static INTERVALS: [(&str, u32); 4] = [("1m", 1), ("3m", 3), ("5m", 5), ("15m", 15)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    pub fn id(self) -> &'static str {
        match self {
            Self::Buy => "buy",
            Self::Sell => "sell",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Buy => "Buy",
            Self::Sell => "Sell",
        }
    }
}

fn side_of(is_buy: bool) -> Side {
    if is_buy {
        return Side::Buy;
    }
    Side::Sell
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderKind {
    Market,
    Limit,
}

impl OrderKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Market => "market",
            Self::Limit => "limit",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lot {
    pub listing: usize,
    pub shares: u32,
    pub average: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestingOrder {
    pub id: u32,
    pub listing: usize,
    pub side: Side,
    pub shares: u32,
    pub limit: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fill {
    pub id: u32,
    pub time: String,
    pub side: Side,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatchRow {
    pub index: usize,
    pub listing: &'static Listing,
    pub price: String,
    pub change: String,
    pub is_up: bool,
    pub is_open: bool,
}

#[derive(Clone)]
pub struct BookRow {
    pub cents: i64,
    pub price: String,
    pub size: String,
    pub total: String,
    pub depth: Look,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LotRow {
    pub index: usize,
    pub symbol: &'static str,
    pub shares: String,
    pub average: String,
    pub value: String,
    pub gain: String,
    pub is_gain: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderRow {
    pub id: u32,
    pub symbol: &'static str,
    pub side: Side,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    pub symbol: &'static str,
    pub name: &'static str,
    pub sector: &'static str,
    pub price: String,
    pub change: String,
    pub is_up: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    pub markets: Vec<Market>,
    pub open: usize,
    pub minutes: u32,
    pub pointed: Option<usize>,
    pub pane: Pane,
    pub is_running: bool,
    pub query: String,
    pub side: Side,
    pub kind: OrderKind,
    pub shares: String,
    pub limit: String,
    pub shares_error: Option<String>,
    pub limit_error: Option<String>,
    pub cash: i64,
    pub realized: i64,
    pub lots: Vec<Lot>,
    pub orders: Vec<RestingOrder>,
    pub fills: Vec<Fill>,
    pub spoken: String,
    next_id: u32,
}

impl Desk {
    pub fn new() -> Self {
        let mut markets = Vec::new();
        for (index, listing) in LISTINGS.iter().enumerate() {
            markets.push(Market::new(index as u32 + 11, listing.close));
        }
        let lots = STARTING_LOTS.iter().map(|lot| Lot {
            listing: lot.0,
            shares: lot.1,
            average: lot.2,
        });
        let orders = STARTING_ORDERS
            .iter()
            .zip(1..)
            .map(|(order, id)| RestingOrder {
                id,
                listing: order.0,
                side: side_of(order.1),
                shares: order.2,
                limit: order.3,
            });
        Self {
            markets,
            open: 0,
            minutes: 5,
            pointed: None,
            pane: Pane::Chart,
            is_running: true,
            query: String::new(),
            side: Side::Buy,
            kind: OrderKind::Market,
            shares: "25".to_string(),
            limit: String::new(),
            shares_error: None,
            limit_error: None,
            cash: STARTING_CASH,
            realized: 0,
            lots: lots.collect(),
            orders: orders.collect(),
            fills: Vec::new(),
            spoken: String::new(),
            next_id: 10,
        }
    }

    pub fn tick(&mut self) {
        for market in &mut self.markets {
            market.step();
        }
        let ready: Vec<RestingOrder> = self
            .orders
            .iter()
            .filter(|order| self.is_reached(order))
            .copied()
            .collect();
        for order in ready {
            self.orders.retain(|resting| resting.id != order.id);
            self.fill(order.listing, order.side, order.shares, order.limit);
        }
    }

    fn is_reached(&self, order: &RestingOrder) -> bool {
        let market = &self.markets[order.listing];
        match order.side {
            Side::Buy => market.ask() <= order.limit,
            Side::Sell => market.bid() >= order.limit,
        }
    }

    pub fn toggle_running(&mut self) {
        self.is_running = !self.is_running;
    }

    pub fn show_pane(&mut self, pane: Pane) {
        self.pane = pane;
    }

    pub fn listing(&self) -> &'static Listing {
        &LISTINGS[self.open]
    }

    fn market(&self) -> &Market {
        &self.markets[self.open]
    }

    pub fn open_listing(&mut self, index: usize) {
        self.open = index;
        self.pointed = None;
        self.limit.clear();
        self.limit_error = None;
        self.shares_error = None;
        self.pane = Pane::Chart;
        self.start_limit();
    }

    fn change_share_of(&self, index: usize) -> f64 {
        let close = LISTINGS[index].close as f64;
        let price = self.markets[index].price as f64;
        price / close - 1.0
    }

    pub fn watch_rows(&self) -> Vec<WatchRow> {
        let wanted = self.query.trim().to_lowercase();
        let mut rows = Vec::new();
        for (index, listing) in LISTINGS.iter().enumerate() {
            let symbol = listing.symbol.to_lowercase();
            let name = listing.name.to_lowercase();
            let is_wanted = symbol.contains(&wanted) || name.contains(&wanted);
            if !is_wanted {
                continue;
            }
            let share = self.change_share_of(index);
            rows.push(WatchRow {
                index,
                listing,
                price: price_of(self.markets[index].price),
                change: percent_of(share),
                is_up: share >= 0.0,
                is_open: index == self.open,
            });
        }
        rows
    }

    pub fn step_listing(&mut self, step: i64) {
        let rows = self.watch_rows();
        let last = rows.len() as i64 - 1;
        if last < 0 {
            return;
        }
        let place = rows.iter().position(|row| row.is_open).unwrap_or(0) as i64;
        let next = (place + step).clamp(0, last);
        let pane = self.pane;
        self.open_listing(rows[next as usize].index);
        self.pane = pane;
    }

    pub fn quote(&self) -> Quote {
        let listing = self.listing();
        let share = self.change_share_of(self.open);
        Quote {
            symbol: listing.symbol,
            name: listing.name,
            sector: listing.sector,
            price: price_of(self.market().price),
            change: percent_of(share),
            is_up: share >= 0.0,
        }
    }

    pub fn interval_label(&self) -> String {
        let found = INTERVALS.iter().find(|interval| interval.1 == self.minutes);
        found.map_or_else(String::new, |interval| interval.0.to_string())
    }

    pub fn change_interval(&mut self, label: &str) {
        let found = INTERVALS.iter().find(|interval| interval.0 == label);
        if let Some(interval) = found {
            self.minutes = interval.1;
            self.pointed = None;
        }
    }

    fn candles(&self) -> Vec<Candle> {
        let mut candles = self.market().grouped(self.minutes);
        let extra = candles.len().saturating_sub(SHOWN_CANDLES);
        candles.drain(..extra);
        candles
    }

    pub fn frame(&self) -> Frame {
        let entry = self.lot_of(self.open).map(|lot| lot.average);
        frame_of(&self.candles(), entry)
    }

    pub fn point_at(&mut self, index: Option<usize>) {
        self.pointed = index;
    }

    pub fn step_pointed(&mut self, step: i64) {
        let last = self.candles().len() as i64 - 1;
        let from = self.pointed.map_or(last + 1, |index| index as i64);
        let next = (from + step).clamp(0, last.max(0));
        self.pointed = Some(next as usize);
    }

    pub fn candle_reading(&self) -> String {
        let candles = self.candles();
        let last = candles.len().saturating_sub(1);
        let index = self.pointed.unwrap_or(last).min(last);
        let Some(candle) = candles.get(index) else {
            return String::new();
        };
        let time = clock_of(candle.minute);
        let open = price_of(candle.open);
        let high = price_of(candle.high);
        let low = price_of(candle.low);
        let close = price_of(candle.close);
        let volume = grouped_of(i64::from(candle.volume));
        format!("{time}  Open {open}  High {high}  Low {low}  Close {close}  Volume {volume}")
    }

    pub fn book(&self, is_ask: bool) -> Vec<BookRow> {
        let levels = self.market().levels(is_ask);
        let most = levels.last().map_or(1, |level| level.total).max(1);
        let mut rows = Vec::new();
        for level in levels {
            let depth = f64::from(level.total) / f64::from(most);
            rows.push(BookRow {
                cents: level.price,
                price: price_of(level.price),
                size: grouped_of(i64::from(level.size)),
                total: grouped_of(i64::from(level.total)),
                depth: Look::new().scale_x(depth as f32),
            });
        }
        if is_ask {
            rows.reverse();
        }
        rows
    }

    pub fn spread_label(&self) -> String {
        let spread = self.market().ask() - self.market().bid();
        format!("Spread {}", price_of(spread))
    }

    pub fn take_level(&mut self, cents: i64, is_ask: bool) {
        self.kind = OrderKind::Limit;
        self.side = side_of(is_ask);
        self.limit = price_of(cents).replace(',', "");
        self.limit_error = None;
        self.pane = Pane::Trade;
    }

    pub fn change_side(&mut self, id: &str) {
        self.side = side_of(id == Side::Buy.id());
        self.shares_error = None;
    }

    pub fn change_kind(&mut self, id: &str) {
        self.kind = kind_of(id);
        self.limit_error = None;
        self.start_limit();
    }

    fn start_limit(&mut self) {
        let needs_limit = self.kind == OrderKind::Limit && self.limit.is_empty();
        if needs_limit {
            self.limit = price_of(self.market().price).replace(',', "");
        }
    }

    pub fn change_shares(&mut self, text: String) {
        self.shares = text;
        self.shares_error = None;
    }

    pub fn change_limit(&mut self, text: String) {
        self.limit = text;
        self.limit_error = None;
    }

    pub fn use_share(&mut self, percent: i64) {
        let most = match self.side {
            Side::Buy => self.buying_power() / self.wanted_price().max(1),
            Side::Sell => i64::from(self.free_shares(self.open)),
        };
        let shares = (most * percent / 100).min(i64::from(MOST_SHARES));
        self.shares = shares.to_string();
        self.shares_error = None;
    }

    fn wanted_price(&self) -> i64 {
        let limit = cents_of(&self.limit);
        match (self.kind, limit) {
            (OrderKind::Limit, Some(limit)) => limit,
            _ => self.market_price(),
        }
    }

    fn market_price(&self) -> i64 {
        match self.side {
            Side::Buy => self.market().ask(),
            Side::Sell => self.market().bid(),
        }
    }

    pub fn buying_power(&self) -> i64 {
        let buys = self.orders.iter().filter(|order| order.side == Side::Buy);
        let held: i64 = buys
            .map(|order| order.limit * i64::from(order.shares))
            .sum();
        self.cash - held
    }

    fn lot_of(&self, listing: usize) -> Option<&Lot> {
        self.lots.iter().find(|lot| lot.listing == listing)
    }

    fn free_shares(&self, listing: usize) -> u32 {
        let owned = self.lot_of(listing).map_or(0, |lot| lot.shares);
        let sells = self.orders.iter().filter(|order| {
            let is_same = order.listing == listing;
            is_same && order.side == Side::Sell
        });
        let promised: u32 = sells.map(|order| order.shares).sum();
        owned.saturating_sub(promised)
    }

    pub fn ticket_hint(&self) -> String {
        match self.side {
            Side::Buy => format!("Buying power {}", money_of(self.buying_power())),
            Side::Sell => {
                let free = self.free_shares(self.open) as usize;
                format!("{} free to sell", count_label_of(free, "share", "shares"))
            }
        }
    }

    pub fn estimate(&self) -> String {
        let shares = shares_of(&self.shares).unwrap_or(0);
        money_of(self.wanted_price() * i64::from(shares))
    }

    pub fn submit_label(&self) -> String {
        format!("{} {}", self.side.label(), self.listing().symbol)
    }

    pub fn submit(&mut self) {
        let shares = shares_of(&self.shares);
        let limit = cents_of(&self.limit).filter(|cents| *cents > 0);
        let needs_limit = self.kind == OrderKind::Limit;
        self.shares_error = self.shares_problem(shares);
        if needs_limit && limit.is_none() {
            self.limit_error = Some("Enter a price such as 84.20".to_string());
            return;
        }
        if self.shares_error.is_some() {
            return;
        }
        let count = shares.unwrap_or(0);
        if needs_limit {
            self.rest(count, limit.unwrap_or(0));
            return;
        }
        self.fill(self.open, self.side, count, self.market_price());
    }

    fn shares_problem(&self, shares: Option<u32>) -> Option<String> {
        let Some(count) = shares else {
            return Some("Enter a whole number of shares".to_string());
        };
        match self.side {
            Side::Buy => {
                let cost = self.wanted_price() * i64::from(count);
                let is_too_much = cost > self.buying_power();
                is_too_much.then(|| "This costs more than your buying power".to_string())
            }
            Side::Sell => {
                let free = self.free_shares(self.open);
                let is_too_many = count > free;
                is_too_many.then(|| format!("You can sell {free} at most"))
            }
        }
    }

    fn rest(&mut self, shares: u32, limit: i64) {
        let id = self.take_id();
        let symbol = self.listing().symbol;
        self.orders.push(RestingOrder {
            id,
            listing: self.open,
            side: self.side,
            shares,
            limit,
        });
        let action = self.side.label();
        self.spoken = format!("{action} {shares} {symbol} waits at {}", price_of(limit));
    }

    fn take_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    fn fill(&mut self, listing: usize, side: Side, shares: u32, price: i64) {
        let amount = price * i64::from(shares);
        match side {
            Side::Buy => {
                self.cash -= amount;
                self.add_shares(listing, shares, price);
            }
            Side::Sell => {
                self.cash += amount;
                self.take_shares(listing, shares, price);
            }
        }
        let symbol = LISTINGS[listing].symbol;
        let action = side.label();
        let text = format!("{shares} {symbol} at {}", price_of(price));
        self.spoken = format!("{action} filled, {text}");
        let id = self.take_id();
        let last_minute = self.markets[listing].candles.last();
        let time = clock_of(last_minute.map_or(0, |candle| candle.minute));
        self.fills.insert(
            0,
            Fill {
                id,
                time,
                side,
                text,
            },
        );
    }

    fn add_shares(&mut self, listing: usize, shares: u32, price: i64) {
        let mut lots = self.lots.iter_mut();
        let Some(lot) = lots.find(|lot| lot.listing == listing) else {
            self.lots.push(Lot {
                listing,
                shares,
                average: price,
            });
            return;
        };
        let before = lot.average * i64::from(lot.shares);
        let added = price * i64::from(shares);
        lot.shares += shares;
        lot.average = (before + added) / i64::from(lot.shares.max(1));
    }

    fn take_shares(&mut self, listing: usize, shares: u32, price: i64) {
        let mut lots = self.lots.iter_mut();
        let Some(lot) = lots.find(|lot| lot.listing == listing) else {
            return;
        };
        let sold = shares.min(lot.shares);
        self.realized += (price - lot.average) * i64::from(sold);
        lot.shares -= sold;
        self.lots.retain(|lot| lot.shares > 0);
    }

    pub fn close_lot(&mut self, listing: usize) {
        self.orders.retain(|order| {
            let is_same = order.listing == listing;
            let is_sell = order.side == Side::Sell;
            !(is_same && is_sell)
        });
        let shares = self.lot_of(listing).map_or(0, |lot| lot.shares);
        if shares == 0 {
            return;
        }
        let price = self.markets[listing].bid();
        self.fill(listing, Side::Sell, shares, price);
    }

    pub fn cancel(&mut self, id: u32) {
        self.orders.retain(|order| order.id != id);
        self.spoken = "Order cancelled".to_string();
    }

    pub fn lot_rows(&self) -> Vec<LotRow> {
        let lots = self.lots.iter();
        let rows = lots.map(|lot| {
            let shares = i64::from(lot.shares);
            let price = self.markets[lot.listing].price;
            let gain = (price - lot.average) * shares;
            LotRow {
                index: lot.listing,
                symbol: LISTINGS[lot.listing].symbol,
                shares: grouped_of(shares),
                average: price_of(lot.average),
                value: money_of(price * shares),
                gain: signed_money_of(gain),
                is_gain: gain >= 0,
            }
        });
        rows.collect()
    }

    pub fn order_rows(&self) -> Vec<OrderRow> {
        let orders = self.orders.iter();
        let rows = orders.map(|order| OrderRow {
            id: order.id,
            symbol: LISTINGS[order.listing].symbol,
            side: order.side,
            text: format!("{} at {}", order.shares, price_of(order.limit)),
        });
        rows.collect()
    }

    fn holdings(&self) -> i64 {
        let lots = self.lots.iter();
        lots.map(|lot| self.markets[lot.listing].price * i64::from(lot.shares))
            .sum()
    }

    pub fn equity(&self) -> i64 {
        self.cash + self.holdings()
    }

    pub fn open_gain(&self) -> i64 {
        let lots = self.lots.iter();
        lots.map(|lot| {
            let step = self.markets[lot.listing].price - lot.average;
            step * i64::from(lot.shares)
        })
        .sum()
    }
}

fn kind_of(id: &str) -> OrderKind {
    if id == OrderKind::Limit.id() {
        return OrderKind::Limit;
    }
    OrderKind::Market
}

fn shares_of(text: &str) -> Option<u32> {
    let shares: u32 = text.trim().parse().ok()?;
    let is_allowed = shares > 0 && shares <= MOST_SHARES;
    is_allowed.then_some(shares)
}
