#![allow(dead_code, reason = "a screen uses only some of the ticket")]

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};

use super::panel::FigureRow;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{figure_of, money_of};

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

    pub fn ink(self) -> &'static str {
        match self {
            Self::Buy => "text-success-foreground",
            Self::Sell => "text-destructive-ink",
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

#[component]
pub fn OrderTicket(
    symbol: &'static str,
    last: f64,
    cash: f64,
    held: u32,
    picked_price: Option<f64>,
    #[props(into, default = "Review".to_string())] verb: String,
    on_place: EventHandler<Order>,
) -> Element {
    let mut side = use_signal(|| Side::Buy);
    let mut kind = use_signal(|| OrderKind::Limit);
    let mut quantity_text = use_signal(|| "10".to_string());
    let mut price_text = use_signal(|| format!("{last:.2}"));
    let mut was_sent = use_signal(|| false);
    use_effect(use_reactive((&picked_price,), move |(picked_price,)| {
        let Some(picked) = picked_price else {
            return;
        };
        kind.set(OrderKind::Limit);
        price_text.set(format!("{picked:.2}"));
    }));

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
    let send = move |event: FormEvent| {
        event.prevent_default();
        was_sent.set(true);
        if is_ready {
            on_place.call(order);
        }
    };

    rsx! {
        form { novalidate: true, onsubmit: send, class: "flex flex-col gap-3 px-4 pb-4",
            Segments {
                value: side().id(),
                segments: side_segments(),
                label: "Side",
                class: "w-full",
                on_value_change: move |id: String| side.set(Side::from_id(&id)),
            }
            div { class: "flex flex-col gap-1.5",
                Segments {
                    value: kind().id(),
                    segments: kind_segments(),
                    label: "Order type",
                    class: "w-full",
                    on_value_change: move |id: String| kind.set(OrderKind::from_id(&id)),
                }
                p { class: "text-muted-foreground text-xs", {kind().hint()} }
            }
            Field { invalid: has_quantity_problem, class: "gap-0",
                FieldLabel { class: "mb-1.5", "Shares" }
                div { class: "flex items-center gap-1.5",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        aria_label: "One share less",
                        onclick: move |_| {
                            let next = stepped_quantity_of(&quantity_text.peek(), -1);
                            quantity_text.set(next);
                        },
                        MinusIcon {}
                    }
                    Input {
                        inputmode: "numeric",
                        autocomplete: "off",
                        class: "text-center tabular-nums",
                        value: quantity_text(),
                        on_value_change: move |text: String| quantity_text.set(text),
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        aria_label: "One share more",
                        onclick: move |_| {
                            let next = stepped_quantity_of(&quantity_text.peek(), 1);
                            quantity_text.set(next);
                        },
                        PlusIcon {}
                    }
                }
                ErrorPresence { error: shown_quantity_problem }
            }
            div { class: "grid grid-cols-3 gap-1.5",
                for (label , share) in SHARES {
                    Button {
                        key: "{label}",
                        r#type: "button",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        disabled: part_of(most, share) == 0,
                        onclick: move |_| quantity_text.set(part_of(most, share).to_string()),
                        "{label}"
                    }
                }
            }
            AnimatedSize {
                if has_price {
                    Field { invalid: has_price_problem, class: "gap-0 p-0.5",
                        FieldLabel { class: "mb-1.5", "{kind().word()} price" }
                        Input {
                            inputmode: "decimal",
                            autocomplete: "off",
                            class: "tabular-nums",
                            value: price_text(),
                            on_value_change: move |text: String| price_text.set(text),
                        }
                        ErrorPresence { error: price_problem }
                    }
                }
            }
            dl { class: "flex flex-col",
                FigureRow { label: "Fee", {money_of(order.fee())} }
                FigureRow { label: cost_label_of(side()), {money_of(order.total())} }
                FigureRow { label: room_label_of(side()), {room_text_of(side(), cash, held)} }
            }
            Button {
                r#type: "submit",
                size: ButtonSize::Lg,
                class: "w-full tabular-nums",
                "{verb} {order.words()}"
            }
        }
    }
}
