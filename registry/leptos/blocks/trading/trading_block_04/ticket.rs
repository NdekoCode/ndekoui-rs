#![allow(dead_code, reason = "a screen uses only some of the ticket")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};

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
    #[prop(into)] last: Signal<f64>,
    #[prop(into)] cash: Signal<f64>,
    #[prop(into)] held: Signal<u32>,
    #[prop(into, optional)] picked_price: Signal<Option<f64>>,
    #[prop(into, default = "Review".into())] verb: String,
    #[prop(into)] on_place: Callback<Order>,
) -> impl IntoView {
    let side = RwSignal::new(Side::Buy);
    let kind = RwSignal::new(OrderKind::Limit);
    let quantity_text = RwSignal::new("10".to_string());
    let first_price = last.get_untracked();
    let price_text = RwSignal::new(format!("{first_price:.2}"));
    let was_sent = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(picked) = picked_price.get() else {
            return;
        };
        kind.set(OrderKind::Limit);
        price_text.set(format!("{picked:.2}"));
    });

    let quantity = Memo::new(move |_| quantity_text.with(|text| quantity_from(text)));
    let price = Memo::new(move |_| {
        let kind = kind.get();
        let last = last.get();
        price_text.with(|text| used_price_of(kind, text, last))
    });
    let most = Memo::new(move |_| most_of(side.get(), cash.get(), held.get(), price.get()));
    let order = Memo::new(move |_| Order {
        symbol,
        side: side.get(),
        kind: kind.get(),
        quantity: quantity.get().unwrap_or(0),
        price: price.get(),
    });
    let quantity_problem =
        Memo::new(move |_| quantity_problem_of(quantity.get(), side.get(), most.get()));
    let price_problem = Memo::new(move |_| {
        let typed = price_text.with(|text| price_from(text));
        price_problem_of(typed, kind.get(), side.get(), last.get())
    });
    let shown_quantity_problem = Signal::derive(move || {
        let has_typed = quantity_text.with(|text| !text.is_empty());
        let shows_problem = was_sent.get() || has_typed;
        quantity_problem.get().filter(|_| shows_problem)
    });
    let has_quantity_problem = Signal::derive(move || shown_quantity_problem.get().is_some());
    let has_price_problem = Signal::derive(move || price_problem.get().is_some());
    let has_price = move || kind.get() != OrderKind::Market;
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        was_sent.set(true);
        let has_good_quantity = quantity_problem.get_untracked().is_none();
        let has_good_price = price_problem.get_untracked().is_none();
        let is_ready = has_good_quantity && has_good_price;
        if is_ready {
            on_place.run(order.get_untracked());
        }
    };
    let step = move |step: i64| {
        let next = quantity_text.with_untracked(|text| stepped_quantity_of(text, step));
        quantity_text.set(next);
    };
    let take_one = move |_: ev::MouseEvent| step(-1);
    let add_one = move |_: ev::MouseEvent| step(1);
    let shares = SHARES
        .into_iter()
        .map(move |(label, share)| {
            let is_empty = Signal::derive(move || part_of(most.get(), share) == 0);
            let pick = move |_: ev::MouseEvent| {
                let part = part_of(most.get_untracked(), share);
                quantity_text.set(part.to_string());
            };
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Secondary
                    size=ButtonSize::Sm
                    disabled=is_empty
                    on_click=pick
                >
                    {label}
                </Button>
            }
        })
        .collect_view();
    let side_id = Signal::derive(move || side.get().id().to_string());
    let kind_id = Signal::derive(move || kind.get().id().to_string());
    let price_label = move || {
        let word = kind.get().word();
        format!("{word} price")
    };
    let cost_label = Signal::derive(move || cost_label_of(side.get()).to_string());
    let room_label = Signal::derive(move || room_label_of(side.get()).to_string());
    let submit_label = move || {
        let words = order.with(Order::words);
        format!("{verb} {words}")
    };

    view! {
        <form novalidate=true on:submit=send class="flex flex-col gap-3 px-4 pb-4">
            <Segments
                value=side_id
                segments=side_segments()
                label="Side"
                class="w-full"
                on_value_change=move |id: String| side.set(Side::from_id(&id))
            />
            <div class="flex flex-col gap-1.5">
                <Segments
                    value=kind_id
                    segments=kind_segments()
                    label="Order type"
                    class="w-full"
                    on_value_change=move |id: String| kind.set(OrderKind::from_id(&id))
                />
                <p class="text-muted-foreground text-xs">{move || kind.get().hint()}</p>
            </div>
            <Field invalid=has_quantity_problem class="gap-0">
                <FieldLabel class="mb-1.5">"Shares"</FieldLabel>
                <div class="flex items-center gap-1.5">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        on_click=take_one
                        attr:aria-label="One share less"
                    >
                        <MinusIcon />
                    </Button>
                    <Input
                        attr:inputmode="numeric"
                        attr:autocomplete="off"
                        class="text-center tabular-nums"
                        value=quantity_text
                        on_value_change=move |text: String| quantity_text.set(text)
                    />
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        on_click=add_one
                        attr:aria-label="One share more"
                    >
                        <PlusIcon />
                    </Button>
                </div>
                <ErrorPresence error=shown_quantity_problem />
            </Field>
            <div class="grid grid-cols-3 gap-1.5">{shares}</div>
            <AnimatedSize>
                <Show when=has_price>
                    <Field invalid=has_price_problem class="gap-0 p-0.5">
                        <FieldLabel class="mb-1.5">{price_label}</FieldLabel>
                        <Input
                            attr:inputmode="decimal"
                            attr:autocomplete="off"
                            class="tabular-nums"
                            value=price_text
                            on_value_change=move |text: String| price_text.set(text)
                        />
                        <ErrorPresence error=price_problem />
                    </Field>
                </Show>
            </AnimatedSize>
            <dl class="flex flex-col">
                <FigureRow label="Fee">{move || money_of(order.with(Order::fee))}</FigureRow>
                <FigureRow label=cost_label>
                    {move || money_of(order.with(Order::total))}
                </FigureRow>
                <FigureRow label=room_label>
                    {move || room_text_of(side.get(), cash.get(), held.get())}
                </FigureRow>
            </dl>
            <Button r#type="submit" size=ButtonSize::Lg class="w-full tabular-nums">
                {submit_label}
            </Button>
        </form>
    }
}
