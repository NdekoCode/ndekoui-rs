use gpui::Role;
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::prelude::*;

use crate::components::ui::sparkline::{compact_of, figure_of};

const DEFAULT_ROWS: usize = 8;

fn book() -> Look {
    Look::new().flex().w_full().flex_col().text_xs().tabular()
}

fn columns() -> Look {
    Look::new().grid().grid_cols(3).gap(px(8.0)).px(px(12.0))
}

fn level() -> Look {
    let theme = theme();
    columns()
        .relative()
        .h(px(24.0))
        .w_full()
        .cursor_pointer()
        .items_center()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme.foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)).ring_inset())
        .disabled(|look| look.cursor_default())
}

/// How much is on offer down to this price: a band that grows from the right.
fn depth(side: BookSide, share: f64) -> Look {
    Look::new()
        .absolute()
        .top(px(1.0))
        .bottom(px(1.0))
        .left_0()
        .right_0()
        .bg(depth_tint_of(side))
        .origin(1.0, 0.5)
        .scale_x(share as f32)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn own_mark() -> Look {
    Look::new()
        .absolute()
        .top(px(9.0))
        .left(px(4.0))
        .size(px(6.0))
        .rounded_full()
        .bg(theme().primary)
}

fn spread_row() -> Look {
    Look::new()
        .my(px(4.0))
        .flex()
        .h(px(32.0))
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .bg(theme().foreground.opacity(0.03))
        .px(px(12.0))
        .text_size(px(13.0))
}

fn empty_book() -> Look {
    Look::new()
        .flex()
        .h(px(96.0))
        .items_center()
        .justify_center()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
}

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

fn price_ink_of(side: BookSide) -> Hsla {
    let theme = theme();
    match side {
        BookSide::Bid => theme.success_foreground,
        BookSide::Ask => theme.destructive_ink,
    }
}

fn depth_tint_of(side: BookSide) -> Hsla {
    let theme = theme();
    match side {
        BookSide::Bid => theme.success.opacity(0.12),
        BookSide::Ask => theme.destructive.opacity(0.1),
    }
}

fn side_name_of(side: BookSide) -> &'static str {
    match side {
        BookSide::Bid => "bid",
        BookSide::Ask => "ask",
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

fn headings() -> impl IntoElement {
    div()
        .look(columns().pb(px(4.0)))
        .text_color(theme().muted_foreground)
        .child(div().child("Price"))
        .child(div().text_right().child("Size"))
        .child(div().text_right().child("Total"))
}

pub struct OrderBook {
    key: Key,
    bids: Vec<BookLevel>,
    asks: Vec<BookLevel>,
    label: SharedString,
    rows: usize,
    decimals: usize,
    own_prices: Vec<f64>,
    on_pick: Option<EventHandler<f64>>,
    look: Look,
}

component!(OrderBook);
ndekoui_gpui::default_new!(OrderBook);

impl OrderBook {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            bids: Vec::new(),
            asks: Vec::new(),
            label: SharedString::default(),
            rows: DEFAULT_ROWS,
            decimals: 2,
            own_prices: Vec::new(),
            on_pick: None,
            look: Look::new(),
        }
    }

    pub fn bids(mut self, bids: Vec<BookLevel>) -> Self {
        self.bids = bids;
        self
    }

    pub fn asks(mut self, asks: Vec<BookLevel>) -> Self {
        self.asks = asks;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn own_prices(mut self, own_prices: Vec<f64>) -> Self {
        self.own_prices = own_prices;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(f64) + 'static) -> Self {
        self.on_pick = Some(EventHandler::new(on_pick));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl OrderBook {
    fn level_view(&self, place: usize, row: &LevelRow, side: BookSide) -> impl IntoElement + use<> {
        let is_disabled = self.on_pick.is_none();
        let price = row.price;
        let on_pick = self.on_pick.clone();
        let mark = row.is_own.then(|| div().look(own_mark()));
        let price_view = div()
            .text_color(price_ink_of(side))
            .child(figure_of(price, self.decimals));
        let total_view = div()
            .text_right()
            .text_color(theme().muted_foreground)
            .child(compact_of(row.total));
        div()
            .id((side_name_of(side), place))
            .role(Role::Button)
            .aria_label(level_label_of(side, row, self.decimals))
            .focusable()
            .tab_index(0)
            .tab_stop(!is_disabled)
            .on_click(move |_, _, _| {
                if let Some(on_pick) = &on_pick {
                    on_pick.call(price);
                }
            })
            .look(level())
            .data("disabled", is_disabled)
            .child(div().look(depth(side, row.share.clamp(0.0, 1.0))))
            .children(mark)
            .child(price_view)
            .child(div().text_right().child(figure_of(row.size, 0)))
            .child(total_view)
    }

    fn levels_view(&self, rows: &[LevelRow], side: BookSide) -> Vec<AnyElement> {
        let mut views = Vec::new();
        for (place, row) in rows.iter().enumerate() {
            let view = self.level_view(place, row, side);
            views.push(view.into_any_element());
        }
        views
    }

    fn spread_view(&self, spread: f64) -> impl IntoElement + use<> {
        let middle = middle_of(&self.bids, &self.asks).unwrap_or(0.0);
        let percent = spread_percent_of(&self.bids, &self.asks);
        let spread = figure_of(spread, self.decimals);
        let middle_view = div()
            .font_weight(FontWeight::MEDIUM)
            .child(figure_of(middle, self.decimals));
        let spread_view = div()
            .text_xs()
            .text_color(theme().muted_foreground)
            .child(format!("Spread {spread} ({percent:.2}%)"));
        div()
            .look(spread_row())
            .child(middle_view)
            .child(spread_view)
    }
}

impl RenderOnce for OrderBook {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let root = div()
            .id("order-book")
            .role(Role::Group)
            .aria_label(self.label.clone())
            .look(cn([book(), self.look.clone()]));
        let Some(spread) = spread_of(&self.bids, &self.asks) else {
            let empty = div().look(empty_book()).child("No orders in the book");
            return root.child(empty);
        };
        let bid_total = total_of(&self.bids, self.rows);
        let ask_total = total_of(&self.asks, self.rows);
        let deepest = bid_total.max(ask_total);
        let bids = level_rows_of(&self.bids, self.rows, deepest, &self.own_prices);
        let asks = level_rows_of(&self.asks, self.rows, deepest, &self.own_prices);
        root.child(headings())
            .children(self.levels_view(&reversed(asks), BookSide::Ask))
            .child(self.spread_view(spread))
            .children(self.levels_view(&bids, BookSide::Bid))
    }
}
