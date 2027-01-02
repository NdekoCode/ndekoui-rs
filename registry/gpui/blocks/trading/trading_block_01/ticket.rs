#![allow(dead_code, reason = "a screen uses only some of the ticket")]

use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{figure_of, money_of};

use super::panel::FigureRow;

const FEE_RATE: f64 = 0.000_5;

const LOWEST_FEE: f64 = 1.0;

const SHARES: [(&str, f64); 3] = [("25%", 0.25), ("50%", 0.5), ("Max", 1.0)];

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

    pub fn from_id(id: &str) -> Self {
        if id == "sell" {
            return Self::Sell;
        }
        Self::Buy
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Buy => "Buy",
            Self::Sell => "Sell",
        }
    }

    pub fn ink(self) -> Look {
        match self {
            Self::Buy => Look::new().text_color(theme().success_foreground),
            Self::Sell => Look::new().text_color(theme().destructive_ink),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderKind {
    Market,
    Limit,
    Stop,
}

impl OrderKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Market => "market",
            Self::Limit => "limit",
            Self::Stop => "stop",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "limit" => Self::Limit,
            "stop" => Self::Stop,
            _ => Self::Market,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Market => "Market",
            Self::Limit => "Limit",
            Self::Stop => "Stop",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Market => "Fills now at the best price in the book.",
            Self::Limit => "Fills at your price or a better one.",
            Self::Stop => "Becomes a market order once the price is touched.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub symbol: &'static str,
    pub side: Side,
    pub kind: OrderKind,
    pub quantity: u32,
    pub price: f64,
}

impl Order {
    pub fn value(&self) -> f64 {
        f64::from(self.quantity) * self.price
    }

    pub fn fee(&self) -> f64 {
        fee_of(self.value())
    }

    pub fn total(&self) -> f64 {
        match self.side {
            Side::Buy => self.value() + self.fee(),
            Side::Sell => self.value() - self.fee(),
        }
    }

    pub fn words(&self) -> String {
        let side = self.side.word();
        let quantity = figure_of(f64::from(self.quantity), 0);
        let symbol = self.symbol;
        format!("{side} {quantity} {symbol}")
    }
}

pub fn fee_of(value: f64) -> f64 {
    if value <= 0.0 {
        return 0.0;
    }
    (value * FEE_RATE).max(LOWEST_FEE)
}

pub fn quantity_from(text: &str) -> Option<u32> {
    let quantity = text.trim().replace(',', "").parse::<u32>().ok()?;
    if quantity == 0 {
        return None;
    }
    Some(quantity)
}

pub fn price_from(text: &str) -> Option<f64> {
    let price = text.trim().replace(',', "").parse::<f64>().ok()?;
    let is_usable = price.is_finite() && price > 0.0;
    if !is_usable {
        return None;
    }
    Some(price)
}

pub fn affordable_of(cash: f64, price: f64) -> u32 {
    if price <= 0.0 {
        return 0;
    }
    let mut quantity = (cash / price).floor().max(0.0);
    while quantity > 0.0 {
        let value = quantity * price;
        let total = value + fee_of(value);
        if total <= cash {
            break;
        }
        quantity -= 1.0;
    }
    quantity as u32
}

fn quantity_problem_of(quantity: Option<u32>, side: Side, most: u32) -> Option<String> {
    let Some(quantity) = quantity else {
        return Some("Enter a whole number of shares".to_string());
    };
    if quantity <= most {
        return None;
    }
    let most = figure_of(f64::from(most), 0);
    let problem = match side {
        Side::Buy => format!("Your cash covers up to {most} shares"),
        Side::Sell => format!("You hold {most} shares"),
    };
    Some(problem)
}

fn price_problem_of(price: Option<f64>, kind: OrderKind, side: Side, last: f64) -> Option<String> {
    if kind == OrderKind::Market {
        return None;
    }
    let Some(price) = price else {
        return Some("Enter a price above zero".to_string());
    };
    if kind == OrderKind::Limit {
        return None;
    }
    let last_text = figure_of(last, 2);
    let is_buy_stop_low = side == Side::Buy && price <= last;
    if is_buy_stop_low {
        return Some(format!("A buy stop sits above the last price, {last_text}"));
    }
    let is_sell_stop_high = side == Side::Sell && price >= last;
    if is_sell_stop_high {
        return Some(format!(
            "A sell stop sits below the last price, {last_text}"
        ));
    }
    None
}

fn most_of(side: Side, cash: f64, held: u32, price: f64) -> u32 {
    match side {
        Side::Buy => affordable_of(cash, price),
        Side::Sell => held,
    }
}

fn used_price_of(kind: OrderKind, typed: &str, last: f64) -> f64 {
    if kind == OrderKind::Market {
        return last;
    }
    price_from(typed).unwrap_or(last)
}

fn part_of(most: u32, share: f64) -> u32 {
    let part = f64::from(most) * share;
    part.floor() as u32
}

fn stepped_quantity_of(text: &str, step: i64) -> String {
    let current = i64::from(quantity_from(text).unwrap_or(0));
    let next = (current + step).max(1);
    next.to_string()
}

fn cost_label_of(side: Side) -> &'static str {
    match side {
        Side::Buy => "Estimated cost",
        Side::Sell => "Estimated proceeds",
    }
}

fn room_label_of(side: Side) -> &'static str {
    match side {
        Side::Buy => "Buying power",
        Side::Sell => "Shares held",
    }
}

fn room_text_of(side: Side, cash: f64, held: u32) -> String {
    match side {
        Side::Buy => money_of(cash),
        Side::Sell => figure_of(f64::from(held), 0),
    }
}

fn side_segments() -> Vec<Segment> {
    vec![Segment::new("buy", "Buy"), Segment::new("sell", "Sell")]
}

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new("market", "Market"),
        Segment::new("limit", "Limit"),
        Segment::new("stop", "Stop"),
    ]
}

pub struct OrderTicket {
    key: Key,
    symbol: &'static str,
    last: f64,
    cash: f64,
    held: u32,
    picked_price: Option<f64>,
    verb: String,
    on_place: EventHandler<Order>,
}

component!(OrderTicket);
ndekoui_gpui::default_new!(OrderTicket);

#[allow(dead_code)]
impl OrderTicket {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            symbol: "",
            last: 0.0,
            cash: 0.0,
            held: 0,
            picked_price: None,
            verb: "Review".to_string(),
            on_place: Callback::new(|_| {}),
        }
    }

    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = symbol;
        self
    }

    pub fn last(mut self, last: f64) -> Self {
        self.last = last;
        self
    }

    pub fn cash(mut self, cash: f64) -> Self {
        self.cash = cash;
        self
    }

    pub fn held(mut self, held: u32) -> Self {
        self.held = held;
        self
    }

    pub fn picked_price(mut self, picked_price: f64) -> Self {
        self.picked_price = Some(picked_price);
        self
    }

    pub fn verb(mut self, verb: impl Into<String>) -> Self {
        self.verb = verb.into();
        self
    }

    pub fn on_place(mut self, on_place: impl Fn(Order) + 'static) -> Self {
        self.on_place = Callback::new(on_place);
        self
    }
}

impl RenderOnce for OrderTicket {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            symbol,
            last,
            cash,
            held,
            picked_price,
            verb,
            on_place,
            ..
        } = self;

        let side = use_signal(window, cx, || Side::Buy);
        let kind = use_signal(window, cx, || OrderKind::Limit);
        let quantity_text = use_signal(window, cx, || "10".to_string());
        let price_text = use_signal(window, cx, || format!("{last:.2}"));
        let was_sent = use_signal(window, cx, || false);
        use_reactive_effect(window, cx, (picked_price,), {
            let kind = kind.clone();
            let price_text = price_text.clone();
            move |(picked_price,)| {
                let Some(picked) = picked_price else {
                    return;
                };
                kind.set(OrderKind::Limit);
                price_text.set(format!("{picked:.2}"));
            }
        });

        let quantity = quantity_from(&quantity_text.read());
        let typed_price = price_from(&price_text.read());
        let price = used_price_of(kind(), &price_text.read(), last);
        let most = most_of(side(), cash, held, price);
        let order = Order {
            symbol,
            side: side(),
            kind: kind(),
            quantity: quantity.unwrap_or(0),
            price,
        };
        let quantity_problem = quantity_problem_of(quantity, side(), most);
        let price_problem = price_problem_of(typed_price, kind(), side(), last);
        let is_ready = quantity_problem.is_none() && price_problem.is_none();
        let has_typed = !quantity_text.read().is_empty();
        let shows_quantity_problem = was_sent() || has_typed;
        let shown_quantity_problem = quantity_problem.filter(|_| shows_quantity_problem);
        let has_quantity_problem = shown_quantity_problem.is_some();
        let has_price_problem = price_problem.is_some();
        let has_price = kind() != OrderKind::Market;
        let send = {
            let order = order.clone();
            move |_: FormEvent| {
                prevent_default();
                was_sent.set(true);
                if is_ready {
                    on_place.call(order);
                }
            }
        };

        control::form(
            send,
            div()
                .look(Look::new().flex().flex_col().gap_3().px_4().pb_4())
                .child(
                    Segments::new()
                        .look(Look::new().w_full())
                        .value(side().id())
                        .segments(side_segments())
                        .label("Side")
                        .on_value_change({
                            let side = side.clone();
                            move |id: String| side.set(Side::from_id(&id))
                        }),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            Segments::new()
                                .look(Look::new().w_full())
                                .value(kind().id())
                                .segments(kind_segments())
                                .label("Order type")
                                .on_value_change({
                                    let kind = kind.clone();
                                    move |id: String| kind.set(OrderKind::from_id(&id))
                                }),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(kind().hint()),
                        ),
                )
                .child(
                    Field::new()
                        .look(Look::new().gap_0())
                        .invalid(has_quantity_problem)
                        .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Shares"))
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_1p5())
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Icon)
                                        .aria_label("One share less")
                                        .on_click({
                                            let quantity_text = quantity_text.clone();
                                            move |_| {
                                                let next =
                                                    stepped_quantity_of(&quantity_text.peek(), -1);
                                                quantity_text.set(next);
                                            }
                                        })
                                        .child(MinusIcon::new()),
                                )
                                .child(
                                    Input::new()
                                        .look(Look::new().text_center().tabular())
                                        .value(quantity_text())
                                        .on_value_change({
                                            let quantity_text = quantity_text.clone();
                                            move |text: String| quantity_text.set(text)
                                        }),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Icon)
                                        .aria_label("One share more")
                                        .on_click({
                                            let quantity_text = quantity_text.clone();
                                            move |_| {
                                                let next =
                                                    stepped_quantity_of(&quantity_text.peek(), 1);
                                                quantity_text.set(next);
                                            }
                                        })
                                        .child(PlusIcon::new()),
                                ),
                        )
                        .child(ErrorPresence::new().error(shown_quantity_problem)),
                )
                .child(
                    div()
                        .look(Look::new().grid().grid_cols(3).gap_1p5())
                        .children(SHARES.into_iter().map(|(label, share)| {
                            Button::new()
                                .key(label)
                                .r#type("button")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .disabled(part_of(most, share) == 0)
                                .on_click({
                                    let most = most.clone();
                                    let quantity_text = quantity_text.clone();
                                    move |_| quantity_text.set(part_of(most, share).to_string())
                                })
                                .child(label)
                        })),
                )
                .child(AnimatedSize::new().when(has_price, |parent| {
                    parent.child(
                        Field::new()
                            .look(Look::new().gap_0().p_0p5())
                            .invalid(has_price_problem)
                            .child(
                                FieldLabel::new()
                                    .look(Look::new().mb_1p5())
                                    .child(format!("{} price", kind().word())),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().tabular())
                                    .value(price_text())
                                    .on_value_change(move |text: String| price_text.set(text)),
                            )
                            .child(ErrorPresence::new().error(price_problem)),
                    )
                }))
                .child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .child(FigureRow::new().label("Fee").child(money_of(order.fee())))
                        .child(
                            FigureRow::new()
                                .label(cost_label_of(side()))
                                .child(money_of(order.total())),
                        )
                        .child(
                            FigureRow::new()
                                .label(room_label_of(side()))
                                .child(room_text_of(side(), cash, held)),
                        ),
                )
                .child(
                    Button::new()
                        .look(Look::new().w_full().tabular())
                        .r#type("submit")
                        .size(ButtonSize::Lg)
                        .child(format!("{verb} {}", order.words())),
                ),
        )
    }
}
