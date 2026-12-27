pub mod hold_button;
pub mod keypad;
pub mod live;
pub mod market;
pub mod panel;
pub mod ticket;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronLeftIcon;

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

fn pick_row(
    quote: Quote,
    board: RwSignal<Board>,
    wallet: RwSignal<Wallet>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let listing = quote.listing;
    let symbol = listing.symbol;
    let live = Memo::new(move |_| board.with(|board| board.quote(symbol)));
    let change = Signal::derive(move || live.get().change());
    let held = move || wallet.with(|wallet| wallet.held(symbol));
    let held_text = move || format!("{} held", held());
    view! {
        <li>
            <button type="button" class=QUOTE_ROW on:click=move |_| on_pick.run(symbol)>
                <span class="min-w-0 flex-1">
                    <SymbolCell symbol=symbol name=listing.name />
                </span>
                <Show when=move || { held() > 0 }>
                    <Badge variant=BadgeVariant::Outline>{held_text}</Badge>
                </Show>
                <Sparkline
                    values=Signal::stored(day_values_of(listing, 24))
                    label=format!("{symbol} today")
                    class="w-14 shrink-0"
                />
                <span class="flex w-16 shrink-0 flex-col items-end text-[13px] font-medium tabular-nums">
                    {move || figure_of(live.get().price, 2)}
                    <TrendText value=change class="text-xs" />
                </span>
            </button>
        </li>
    }
}

#[component]
fn PickStep(
    board: RwSignal<Board>,
    wallet: RwSignal<Wallet>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let rows = board
        .with_untracked(quotes_of)
        .into_iter()
        .map(|quote| pick_row(quote, board, wallet, on_pick))
        .collect_view();
    view! { <ul class="flex flex-col px-2">{rows}</ul> }
}

#[component]
fn OrderFacts(#[prop(into)] order: Signal<Order>) -> impl IntoView {
    let total_label = Signal::derive(move || total_label_of(order.get().side).to_string());
    view! {
        <dl class="flex flex-col">
            <FigureRow label="Shares">{move || order.get().quantity}</FigureRow>
            <FigureRow label="Price now">{move || figure_of(order.get().price, 2)}</FigureRow>
            <FigureRow label="Fee">{move || money_of(order.get().fee())}</FigureRow>
            <FigureRow label=total_label class="text-sm font-semibold">
                {move || money_of(order.get().total())}
            </FigureRow>
        </dl>
    }
}

#[component]
pub fn TradingBlock04() -> impl IntoView {
    let step = RwSignal::new(Step::Pick);
    let symbol = RwSignal::new("KAIO");
    let side = RwSignal::new(Side::Buy);
    let text = RwSignal::new("0".to_string());
    let wallet = RwSignal::new(Wallet::new());
    let filled = RwSignal::new(None::<Order>);
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let price = Memo::new(move |_| {
        let symbol = symbol.get();
        board.with(|board| board.price(symbol))
    });
    let order = Memo::new(move |_| {
        let price = price.get();
        text.with(|text| order_of(symbol.get(), side.get(), text, price))
    });
    let most = Memo::new(move |_| {
        let price = price.get();
        wallet.with(|wallet| wallet.most(side.get(), symbol.get(), price))
    });
    let has_too_many = Memo::new(move |_| is_too_many(&order.get(), most.get()));
    let is_blocked = Signal::derive(move || {
        let is_empty = order.get().quantity == 0;
        is_empty || has_too_many.get()
    });
    let done_order = move || filled.get().unwrap_or(order.get());
    let held = move || wallet.with(|wallet| wallet.held(symbol.get()));
    let pick = Callback::new(move |next: &'static str| {
        symbol.set(next);
        side.set(Side::Buy);
        text.set("0".to_string());
        step.set(Step::Amount);
    });
    let confirm = Callback::new(move |(): ()| {
        let order = order.get_untracked();
        wallet.update(|wallet| wallet.take(order));
        filled.set(Some(order));
        step.set(Step::Done);
    });
    let review = move |_: ev::MouseEvent| step.set(Step::Review);
    let restart = move |_: ev::MouseEvent| step.set(Step::Pick);
    let go_back = move |_: ev::MouseEvent| {
        if let Some(before) = step.get_untracked().before() {
            step.set(before);
        }
    };
    let side_id = Signal::derive(move || side.get().id().to_string());
    let has_no_room = move || most.get() == 0;
    let part_button = move |(label, share): (&'static str, f64)| {
        let choose = move |_: ev::MouseEvent| text.set(part_text_of(most.get_untracked(), share));
        view! {
            <button type="button" disabled=has_no_room class=PART on:click=choose>
                {label}
            </button>
        }
    };
    let filled_words = move || {
        let price = figure_of(done_order().price, 2);
        let held = held_words_of(held());
        format!("Filled at {price}. {held}.")
    };
    let hold_label = Signal::derive(move || format!("Hold to {}", side.get().id()));
    let content = move || match step.get_untracked() {
        Step::Pick => view! { <PickStep board=board wallet=wallet on_pick=pick /> }.into_any(),
        Step::Amount => {
            let listing = listing_of(symbol.get_untracked());
            view! {
                <div class="flex flex-1 flex-col gap-4 px-4 pb-4">
                    <div class="flex items-center justify-between gap-3">
                        <SymbolCell symbol=listing.symbol name=listing.name />
                        <span class="text-[13px] font-medium tabular-nums">
                            {move || figure_of(price.get(), 2)}
                        </span>
                    </div>
                    <Segments
                        value=side_id
                        segments=side_segments()
                        label="Side"
                        class="w-full"
                        on_value_change=move |id: String| side.set(Side::from_id(&id))
                    />
                    <div class="flex flex-1 flex-col items-center justify-center gap-1 py-2 text-center">
                        <p class="text-5xl leading-14 font-semibold tabular-nums" aria-live="polite">
                            {move || text.get()}
                        </p>
                        <p class="text-muted-foreground text-[13px] tabular-nums">
                            {move || money_of(order.get().value())}
                        </p>
                        <p class=move || room_class_of(has_too_many.get())>
                            {move || room_words_of(side.get(), most.get())}
                        </p>
                    </div>
                    <div class="flex gap-1.5">
                        {PARTS.into_iter().map(part_button).collect_view()}
                    </div>
                    <Keypad value=text />
                    <Button
                        size=ButtonSize::Lg
                        class="w-full"
                        disabled=is_blocked
                        on_click=review
                    >
                        "Check the order"
                    </Button>
                </div>
            }
            .into_any()
        }
        Step::Review => view! {
            <div class="flex flex-1 flex-col gap-4 px-4 pb-4">
                <div class="flex flex-1 flex-col justify-center gap-5">
                    <p class="text-center text-2xl font-semibold text-balance tabular-nums">
                        {move || order.get().words()}
                    </p>
                    <div class="bg-foreground/[0.03] rounded-lg px-4 py-3">
                        <OrderFacts order=order />
                    </div>
                    <p class="text-muted-foreground text-center text-xs text-pretty">
                        "The price keeps moving until you confirm."
                    </p>
                </div>
                <HoldButton label=hold_label disabled=is_blocked on_complete=confirm />
            </div>
        }
        .into_any(),
        Step::Done => view! {
            <div class="flex flex-1 flex-col gap-4 px-4 pb-4">
                <div class="flex flex-1 flex-col items-center justify-center gap-3 text-center">
                    <DrawnCheck tone=DrawnCheckTone::Success label="Done" />
                    <p class="text-lg font-semibold tabular-nums">
                        {move || done_order().words()}
                    </p>
                    <p class="text-muted-foreground text-[13px] tabular-nums">{filled_words}</p>
                </div>
                <Button size=ButtonSize::Lg class="w-full" on_click=restart>
                    "Back to the list"
                </Button>
            </div>
        }
        .into_any(),
    };
    let step_key = Signal::derive(move || step.get().key());
    let spoken = Memo::new(move |_| spoken_of(step.get(), &done_order()));
    let dots = (0..4_usize)
        .map(|place| view! { <span class=move || step_dot_of(place, step.get())></span> })
        .collect_view();
    let has_step_before = move || step.get().before().is_some();
    view! {
        <div class=STAGE>
            <section aria-label="Place an order" class=SCREEN>
                <header class="flex flex-col gap-3 px-4 pt-4 pb-3">
                    <div aria-hidden="true" class="flex gap-1">
                        {dots}
                    </div>
                    <div class="flex min-h-8 items-center gap-2">
                        <Show when=has_step_before>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                class="-ms-2"
                                on_click=go_back
                                attr:aria-label="Go back"
                            >
                                <ChevronLeftIcon />
                            </Button>
                        </Show>
                        <h2 class="min-w-0 flex-1 truncate text-base font-semibold">
                            {move || step.get().title()}
                        </h2>
                        <span class="text-[13px] font-medium tabular-nums">
                            <span class="sr-only">"Cash "</span>
                            {move || money_of(wallet.with(|wallet| wallet.cash))}
                        </span>
                    </div>
                    <Badge variant=BadgeVariant::Secondary class="self-start">
                        {SIMULATED}
                    </Badge>
                </header>
                <StepSwap step_key=step_key>
                    <div class="flex min-h-[33rem] flex-col">{content()}</div>
                </StepSwap>
                <LiveRegion message=spoken />
            </section>
        </div>
    }
}
