pub mod hold_button;
pub mod keypad;
pub mod live;
pub mod market;
pub mod panel;
pub mod ticket;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronLeftIcon;

use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{Sparkline, TrendText, figure_of, money_of};

use self::hold_button::HoldButton;
use self::keypad::Keypad;
use self::live::{Board, Quote, use_live_board};
use self::market::{day_values_of, listing_of};
use self::panel::{FigureRow, SIMULATED, SymbolCell};
use self::ticket::{Order, OrderKind, Side, affordable_of, quantity_from};

const STAGE: &str = "mx-auto flex w-full max-w-md justify-center p-3 sm:p-6";

const SCREEN: &str = "bg-card hairline-ring ring-border flex min-h-[41rem] w-full flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const QUOTE_ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] flex h-14 w-full cursor-pointer items-center gap-3 rounded-lg px-2 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const PART: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.06] bg-foreground/[0.03] h-8 flex-1 cursor-pointer rounded-md text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const PARTS: [(&str, f64); 3] = [("A quarter", 0.25), ("Half", 0.5), ("All", 1.0)];

const SHOWN: [&str; 7] = ["KAIO", "HLDN", "LMRA", "NVRA", "SLTA", "FRNW", "TDWL"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Pick,
    Amount,
    Review,
    Done,
}

impl Step {
    fn key(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Amount => "amount",
            Self::Review => "review",
            Self::Done => "done",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Pick => "Choose a company",
            Self::Amount => "How many shares",
            Self::Review => "Check the order",
            Self::Done => "Order filled",
        }
    }

    fn before(self) -> Option<Self> {
        match self {
            Self::Amount => Some(Self::Pick),
            Self::Review => Some(Self::Amount),
            Self::Pick | Self::Done => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stake {
    symbol: &'static str,
    quantity: u32,
}

#[derive(Clone, Debug, PartialEq)]
struct Wallet {
    cash: f64,
    stakes: Vec<Stake>,
}

impl Wallet {
    fn new() -> Self {
        Self {
            cash: 3_150.0,
            stakes: vec![Stake {
                symbol: "HLDN",
                quantity: 12,
            }],
        }
    }

    fn held(&self, symbol: &str) -> u32 {
        let found = self.stakes.iter().find(|stake| stake.symbol == symbol);
        found.map_or(0, |stake| stake.quantity)
    }

    fn most(&self, side: Side, symbol: &str, price: f64) -> u32 {
        match side {
            Side::Buy => affordable_of(self.cash, price),
            Side::Sell => self.held(symbol),
        }
    }

    fn take(&mut self, order: Order) {
        let before = self.held(order.symbol);
        let after = match order.side {
            Side::Buy => {
                self.cash -= order.total();
                before + order.quantity
            }
            Side::Sell => {
                self.cash += order.total();
                before.saturating_sub(order.quantity)
            }
        };
        self.stakes.retain(|stake| stake.symbol != order.symbol);
        if after > 0 {
            self.stakes.push(Stake {
                symbol: order.symbol,
                quantity: after,
            });
        }
    }
}

fn side_segments() -> Vec<Segment> {
    vec![Segment::new("buy", "Buy"), Segment::new("sell", "Sell")]
}

fn quotes_of(board: &Board) -> Vec<Quote> {
    SHOWN
        .into_iter()
        .map(|symbol| board.quote(symbol))
        .collect()
}

fn order_of(symbol: &'static str, side: Side, text: &str, price: f64) -> Order {
    Order {
        symbol,
        side,
        kind: OrderKind::Market,
        quantity: quantity_from(text).unwrap_or(0),
        price,
    }
}

fn share_word_of(quantity: u32) -> &'static str {
    if quantity == 1 {
        return "share";
    }
    "shares"
}

fn room_words_of(side: Side, most: u32) -> String {
    let word = share_word_of(most);
    match side {
        Side::Buy => format!("Your cash covers {most} {word}"),
        Side::Sell => format!("You hold {most} {word}"),
    }
}

fn is_too_many(order: &Order, most: u32) -> bool {
    order.quantity > most
}

fn room_class_of(is_too_many: bool) -> &'static str {
    if is_too_many {
        return "text-destructive-ink text-[13px] font-medium tabular-nums";
    }
    "text-muted-foreground text-[13px] tabular-nums"
}

fn part_text_of(most: u32, share: f64) -> String {
    let part = f64::from(most) * share;
    let part = part.floor().max(1.0);
    format!("{part:.0}")
}

fn held_words_of(held: u32) -> String {
    let word = share_word_of(held);
    format!("You hold {held} {word}")
}

fn total_label_of(side: Side) -> &'static str {
    match side {
        Side::Buy => "You pay about",
        Side::Sell => "You receive about",
    }
}

fn step_dot_of(place: usize, step: Step) -> String {
    let reached = match step {
        Step::Pick => 0,
        Step::Amount => 1,
        Step::Review => 2,
        Step::Done => 3,
    };
    let base = "h-1 flex-1 rounded-full transition-colors duration-200";
    if place <= reached {
        return cn(&[base, "bg-primary"]);
    }
    cn(&[base, "bg-foreground/10"])
}

fn spoken_of(step: Step, order: &Order) -> String {
    if step == Step::Done {
        let words = order.words();
        return format!("Filled: {words}");
    }
    step.title().to_string()
}

#[component]
fn PickStep(board: Board, wallet: Wallet, on_pick: EventHandler<&'static str>) -> Element {
    rsx! {
        ul { class: "flex flex-col px-2",
            for quote in quotes_of(&board) {
                li { key: "{quote.listing.symbol}",
                    button {
                        r#type: "button",
                        class: QUOTE_ROW,
                        onclick: move |_| on_pick.call(quote.listing.symbol),
                        span { class: "min-w-0 flex-1",
                            SymbolCell { symbol: quote.listing.symbol, name: quote.listing.name }
                        }
                        if wallet.held(quote.listing.symbol) > 0 {
                            Badge { variant: BadgeVariant::Outline, "{wallet.held(quote.listing.symbol)} held" }
                        }
                        Sparkline {
                            values: day_values_of(quote.listing, 24),
                            label: "{quote.listing.symbol} today",
                            class: "w-14 shrink-0",
                        }
                        span { class: "flex w-16 shrink-0 flex-col items-end text-[13px] font-medium tabular-nums",
                            {figure_of(quote.price, 2)}
                            TrendText { value: quote.change(), class: "text-xs" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn OrderFacts(order: Order) -> Element {
    rsx! {
        dl { class: "flex flex-col",
            FigureRow { label: "Shares", "{order.quantity}" }
            FigureRow { label: "Price now", {figure_of(order.price, 2)} }
            FigureRow { label: "Fee", {money_of(order.fee())} }
            FigureRow { label: total_label_of(order.side), class: "text-sm font-semibold", {money_of(order.total())} }
        }
    }
}

#[component]
pub fn TradingBlock04() -> Element {
    let mut step = use_signal(|| Step::Pick);
    let mut symbol = use_signal(|| "KAIO");
    let mut side = use_signal(|| Side::Buy);
    let mut text = use_signal(|| "0".to_string());
    let mut wallet = use_signal(Wallet::new);
    let mut filled = use_signal(|| None::<Order>);
    let is_running = use_signal(|| true);
    let board = use_live_board(is_running);
    let live = board();
    let shown_step = step();
    let quote = live.quote(symbol());
    let listing = listing_of(symbol());
    let order = order_of(symbol(), side(), &text.read(), quote.price);
    let most = wallet.read().most(side(), symbol(), quote.price);
    let has_too_many = is_too_many(&order, most);
    let is_ready = order.quantity > 0 && !has_too_many;
    let done_order = filled().unwrap_or(order);
    let held = wallet.read().held(symbol());
    let confirm = move |_: ()| {
        wallet.write().take(order);
        filled.set(Some(order));
        step.set(Step::Done);
    };
    let content = match shown_step {
        Step::Pick => rsx! {
            PickStep {
                board: live.clone(),
                wallet: wallet(),
                on_pick: move |next: &'static str| {
                    symbol.set(next);
                    side.set(Side::Buy);
                    text.set("0".to_string());
                    step.set(Step::Amount);
                },
            }
        },
        Step::Amount => rsx! {
            div { class: "flex flex-1 flex-col gap-4 px-4 pb-4",
                div { class: "flex items-center justify-between gap-3",
                    SymbolCell { symbol: listing.symbol, name: listing.name }
                    span { class: "text-[13px] font-medium tabular-nums", {figure_of(quote.price, 2)} }
                }
                Segments {
                    value: side().id(),
                    segments: side_segments(),
                    label: "Side",
                    class: "w-full",
                    on_value_change: move |id: String| side.set(Side::from_id(&id)),
                }
                div { class: "flex flex-1 flex-col items-center justify-center gap-1 py-2 text-center",
                    p { class: "text-5xl leading-14 font-semibold tabular-nums", "aria-live": "polite", "{text}" }
                    p { class: "text-muted-foreground text-[13px] tabular-nums", {money_of(order.value())} }
                    p { class: room_class_of(has_too_many), {room_words_of(side(), most)} }
                }
                div { class: "flex gap-1.5",
                    for (label , share) in PARTS {
                        button {
                            key: "{label}",
                            r#type: "button",
                            disabled: most == 0,
                            class: PART,
                            onclick: move |_| text.set(part_text_of(most, share)),
                            "{label}"
                        }
                    }
                }
                Keypad { value: text(), on_change: move |next: String| text.set(next) }
                Button {
                    size: ButtonSize::Lg,
                    class: "w-full",
                    disabled: !is_ready,
                    onclick: move |_| step.set(Step::Review),
                    "Check the order"
                }
            }
        },
        Step::Review => rsx! {
            div { class: "flex flex-1 flex-col gap-4 px-4 pb-4",
                div { class: "flex flex-1 flex-col justify-center gap-5",
                    p { class: "text-center text-2xl font-semibold text-balance tabular-nums", {order.words()} }
                    div { class: "bg-foreground/[0.03] rounded-lg px-4 py-3",
                        OrderFacts { order }
                    }
                    p { class: "text-muted-foreground text-center text-xs text-pretty",
                        "The price keeps moving until you confirm."
                    }
                }
                HoldButton {
                    label: "Hold to {side().id()}",
                    disabled: !is_ready,
                    on_complete: confirm,
                }
            }
        },
        Step::Done => rsx! {
            div { class: "flex flex-1 flex-col gap-4 px-4 pb-4",
                div { class: "flex flex-1 flex-col items-center justify-center gap-3 text-center",
                    DrawnCheck { tone: DrawnCheckTone::Success, label: "Done" }
                    p { class: "text-lg font-semibold tabular-nums", {done_order.words()} }
                    p { class: "text-muted-foreground text-[13px] tabular-nums",
                        "Filled at {figure_of(done_order.price, 2)}. {held_words_of(held)}."
                    }
                }
                Button {
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| step.set(Step::Pick),
                    "Back to the list"
                }
            }
        },
    };
    rsx! {
        div { class: STAGE,
            section { "aria-label": "Place an order", class: SCREEN,
                header { class: "flex flex-col gap-3 px-4 pt-4 pb-3",
                    div { "aria-hidden": "true", class: "flex gap-1",
                        for place in 0..4_usize {
                            span { key: "{place}", class: step_dot_of(place, shown_step) }
                        }
                    }
                    div { class: "flex min-h-8 items-center gap-2",
                        if let Some(before) = shown_step.before() {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                class: "-ms-2",
                                aria_label: "Go back",
                                onclick: move |_| step.set(before),
                                ChevronLeftIcon {}
                            }
                        }
                        h2 { class: "min-w-0 flex-1 truncate text-base font-semibold", {shown_step.title()} }
                        span { class: "text-[13px] font-medium tabular-nums",
                            span { class: "sr-only", "Cash " }
                            {money_of(wallet.read().cash)}
                        }
                    }
                    Badge { variant: BadgeVariant::Secondary, class: "self-start", {SIMULATED} }
                }
                StepSwap { step_key: shown_step.key(),
                    div { class: "flex min-h-[33rem] flex-col", {content} }
                }
                LiveRegion { message: spoken_of(shown_step, &done_order) }
            }
        }
    }
}
