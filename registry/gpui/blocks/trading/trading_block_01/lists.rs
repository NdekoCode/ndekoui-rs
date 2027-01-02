use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::{Trend, TrendText, figure_of, money_of, signed_money_of};

use super::desk::{Desk, Holding, Working};
use super::live::{Board, Quote, flash_look_of};
use super::panel::SymbolCell;

fn watch_row_look() -> Look {
    Look::new()
        .flex()
        .h_12()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-current", |look| {
            look.bg(theme().foreground.opacity(0.06))
        })
}

fn table_row_look() -> Look {
    Look::new()
        .flex()
        .min_h_12()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .tabular()
        .transition(Moves::COLORS | Moves::OPACITY, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .starting(|look| look.opacity(0.0))
}

fn empty_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_24()
        .items_center()
        .justify_center()
        .px_6()
        .text_center()
        .text_size(px(13.0))
}

const NO_HOLDING: &str = "Nothing held yet. A filled buy order appears here.";

const NO_ORDER: &str = "No order is waiting. Limits and stops wait here until they fill.";

fn profit_of(holding: &Holding, price: f64) -> f64 {
    let gap = price - holding.cost;
    f64::from(holding.quantity) * gap
}

fn holding_words_of(holding: &Holding) -> String {
    let quantity = holding.quantity;
    let cost = figure_of(holding.cost, 2);
    format!("{quantity} at {cost}")
}

fn terms_of(working: &Working) -> String {
    let kind = working.order.kind.word();
    let price = figure_of(working.order.price, 2);
    format!("{kind} at {price}")
}

struct WatchRow {
    key: Key,
    quote: Quote,
    fresh: Option<Trend>,
    is_current: bool,
    on_pick: EventHandler<&'static str>,
}

component!(WatchRow);

impl WatchRow {
    #[track_caller]
    pub fn new(quote: Quote) -> Self {
        Self {
            key: Key::here(),
            quote,
            fresh: None,
            is_current: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn fresh(mut self, fresh: Trend) -> Self {
        self.fresh = Some(fresh);
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for WatchRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            quote,
            fresh,
            is_current,
            on_pick,
            ..
        } = self;

        let listing = quote.listing;
        div().child(
            html::button()
                .look(watch_row_look())
                .when(is_current, |parent| parent.aria_current("true"))
                .on_click({
                    let listing = listing.clone();
                    move |_| on_pick.call(listing.symbol)
                })
                .child(SymbolCell::new().symbol(listing.symbol).name(listing.name))
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_shrink_0()
                                .flex_col()
                                .items_end()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .tabular(),
                        )
                        .child(
                            div()
                                .look(cn([Look::new().px_1(), flash_look_of(fresh)]))
                                .child(figure_of(quote.price, 2)),
                        )
                        .child(
                            TrendText::new()
                                .look(Look::new().px_1().text_xs().line_height(rems(1.0)))
                                .value(quote.change()),
                        ),
                ),
        )
    }
}

pub struct Watchlist {
    key: Key,
    board: Board,
    symbol: &'static str,
    on_pick: EventHandler<&'static str>,
}

component!(Watchlist);

#[allow(dead_code)]
impl Watchlist {
    #[track_caller]
    pub fn new(board: Board) -> Self {
        Self {
            key: Key::here(),
            board,
            symbol: "",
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

impl RenderOnce for Watchlist {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            board,
            symbol,
            on_pick,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .px_2()
                    .pb_2(),
            )
            .role(Role::List)
            .children(board.quotes.iter().copied().map(|quote| {
                WatchRow::new(quote)
                    .key(quote.listing.symbol)
                    .when_some(board.fresh_trend(quote.listing.symbol), |parent, fresh| {
                        parent.fresh(fresh)
                    })
                    .is_current(quote.listing.symbol == symbol)
                    .on_pick({
                        let on_pick = on_pick.clone();
                        move |event| on_pick.call(event)
                    })
            }))
    }
}

pub struct HoldingList {
    key: Key,
    desk: Desk,
    board: Board,
    on_pick: EventHandler<&'static str>,
}

component!(HoldingList);

#[allow(dead_code)]
impl HoldingList {
    #[track_caller]
    pub fn new(desk: Desk, board: Board) -> Self {
        Self {
            key: Key::here(),
            desk,
            board,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for HoldingList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            desk,
            board,
            on_pick,
            ..
        } = self;

        if desk.holdings.is_empty() {
            return div()
                .look(empty_look())
                .child(NO_HOLDING)
                .into_any_element();
        }
        div()
            .look(Look::new().px_2().pb_2())
            .role(Role::List)
            .children(desk.holdings.into_iter().map(|holding| {
                div()
                    .id(holding.symbol)
                    .look(table_row_look())
                    .child(
                        div().look(Look::new().min_w_0().flex_1()).child(
                            SymbolCell::new()
                                .symbol(holding.symbol)
                                .name(board.quote(holding.symbol).listing.name),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .flex_1()
                                    .text_right()
                                    .at_container(px(448.0), |look| look.block()),
                            )
                            .child(holding_words_of(&holding)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex_1()
                                    .text_right()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(money_of(
                                f64::from(holding.quantity) * board.price(holding.symbol),
                            )),
                    )
                    .child(
                        div().look(Look::new().flex().w_24().justify_end()).child(
                            TrendText::new()
                                .value(profit_of(&holding, board.price(holding.symbol)))
                                .text(signed_money_of(profit_of(
                                    &holding,
                                    board.price(holding.symbol),
                                ))),
                        ),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(448.0), |look| look.flex()),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_label(format!("Show the {} chart", holding.symbol))
                            .on_click({
                                let on_pick = on_pick.clone();
                                move |_| on_pick.call(holding.symbol)
                            })
                            .child("Chart"),
                    )
            }))
            .into_any_element()
    }
}

pub struct OrderList {
    key: Key,
    orders: Vec<Working>,
    on_cancel: EventHandler<u32>,
}

component!(OrderList);

#[allow(dead_code)]
impl OrderList {
    #[track_caller]
    pub fn new(orders: Vec<Working>) -> Self {
        Self {
            key: Key::here(),
            orders,
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(u32) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for OrderList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            orders, on_cancel, ..
        } = self;

        if orders.is_empty() {
            return div().look(empty_look()).child(NO_ORDER).into_any_element();
        }
        div()
            .look(Look::new().px_2().pb_2())
            .role(Role::List)
            .children(orders.into_iter().map(|working| {
                div()
                    .id(working.id.to_string())
                    .look(table_row_look())
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM),
                                working.order.side.ink(),
                            ]))
                            .child(working.order.words()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_1()
                                    .text_right(),
                            )
                            .child(terms_of(&working)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .w_24()
                                    .text_right()
                                    .font_weight(FontWeight::MEDIUM)
                                    .at_container(px(448.0), |look| look.block()),
                            )
                            .child(money_of(working.order.total())),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(format!("Cancel: {}", working.order.words()))
                            .on_click({
                                let on_cancel = on_cancel.clone();
                                move |_| on_cancel.call(working.id)
                            })
                            .child(XIcon::new().look(Look::new().size_3p5())),
                    )
            }))
            .into_any_element()
    }
}
