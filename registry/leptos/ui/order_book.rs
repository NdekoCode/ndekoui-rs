use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::sparkline::{compact_of, figure_of};

const BOOK: &str = "flex w-full flex-col text-xs tabular-nums";

const COLUMNS: &str = "grid grid-cols-3 gap-2 px-3";

const HEADINGS: &str = "text-muted-foreground pb-1 [&>*:not(:first-child)]:text-end";

const LEVEL: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 relative isolate h-6 w-full cursor-pointer items-center text-start outline-none transition-colors duration-150 focus-visible:z-10 focus-visible:ring-[3px] focus-visible:ring-inset disabled:cursor-default";

const DEPTH: &str = "absolute inset-y-px right-0 left-0 -z-10 origin-right transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const SPREAD: &str =
    "bg-foreground/[0.03] my-1 flex h-8 items-center justify-between gap-2 px-3 text-[13px]";

const OWN_MARK: &str = "bg-primary absolute top-1/2 left-1 size-1.5 -translate-y-1/2 rounded-full";

const EMPTY: &str = "text-muted-foreground flex h-24 items-center justify-center text-[13px]";

const DEFAULT_ROWS: usize = 8;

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

fn price_ink_of(side: BookSide) -> &'static str {
    match side {
        BookSide::Bid => "text-success-foreground",
        BookSide::Ask => "text-destructive-ink",
    }
}

fn depth_tint_of(side: BookSide) -> &'static str {
    match side {
        BookSide::Bid => "bg-success/12",
        BookSide::Ask => "bg-destructive/10",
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

#[component]
fn LevelButton(
    rows: Memo<Vec<LevelRow>>,
    place: usize,
    side: BookSide,
    decimals: usize,
    on_pick: Option<Callback<f64>>,
) -> impl IntoView {
    let row = Memo::new(move |last: Option<&LevelRow>| {
        let found = rows.with(|rows| rows.get(place).cloned());
        let kept = last.cloned();
        found.or(kept).unwrap_or(LevelRow {
            price: 0.0,
            size: 0.0,
            total: 0.0,
            share: 0.0,
            is_own: false,
        })
    });
    let label = move || row.with(|row| level_label_of(side, row, decimals));
    let depth_style = move || {
        let share = row.with(|row| row.share.clamp(0.0, 1.0));
        format!("transform:scaleX({share:.3})")
    };
    let pick = move |_: MouseEvent| {
        let Some(on_pick) = on_pick else {
            return;
        };
        let price = row.with_untracked(|row| row.price);
        on_pick.run(price);
    };
    view! {
        <button
            type="button"
            aria-label=label
            disabled=on_pick.is_none()
            class=cn(&[COLUMNS, LEVEL])
            on:click=pick
        >
            <span
                aria-hidden="true"
                class=cn(&[DEPTH, depth_tint_of(side)])
                style=depth_style
            ></span>
            <Show when=move || row.with(|row| row.is_own)>
                <span aria-hidden="true" class=OWN_MARK></span>
            </Show>
            <span class=price_ink_of(side)>
                {move || row.with(|row| figure_of(row.price, decimals))}
            </span>
            <span class="text-end">{move || row.with(|row| figure_of(row.size, 0))}</span>
            <span class="text-muted-foreground text-end">
                {move || row.with(|row| compact_of(row.total))}
            </span>
        </button>
    }
}

#[component]
pub fn OrderBook(
    #[prop(into)] bids: Signal<Vec<BookLevel>>,
    #[prop(into)] asks: Signal<Vec<BookLevel>>,
    #[prop(into)] label: Signal<String>,
    #[prop(default = DEFAULT_ROWS)] rows: usize,
    #[prop(default = 2)] decimals: usize,
    #[prop(into, optional)] own_prices: Signal<Vec<f64>>,
    #[prop(into, optional)] on_pick: Option<Callback<f64>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[BOOK, &caller_classes])
    };
    let deepest = Memo::new(move |_| {
        let bid_total = bids.with(|bids| total_of(bids, rows));
        let ask_total = asks.with(|asks| total_of(asks, rows));
        bid_total.max(ask_total)
    });
    let bid_rows = Memo::new(move |_| {
        let own_prices = own_prices.get();
        let deepest = deepest.get();
        bids.with(|bids| level_rows_of(bids, rows, deepest, &own_prices))
    });
    let ask_rows = Memo::new(move |_| {
        let own_prices = own_prices.get();
        let deepest = deepest.get();
        let shown = asks.with(|asks| level_rows_of(asks, rows, deepest, &own_prices));
        reversed(shown)
    });
    let has_book = Memo::new(move |_| {
        let has_bids = bids.with(|bids| !bids.is_empty());
        let has_asks = asks.with(|asks| !asks.is_empty());
        has_bids && has_asks
    });
    let middle = move || {
        let middle = bids.with(|bids| asks.with(|asks| middle_of(bids, asks)));
        figure_of(middle.unwrap_or(0.0), decimals)
    };
    let spread = move || {
        let spread = bids.with(|bids| asks.with(|asks| spread_of(bids, asks)));
        let percent = bids.with(|bids| asks.with(|asks| spread_percent_of(bids, asks)));
        let text = figure_of(spread.unwrap_or(0.0), decimals);
        format!("Spread {text} ({percent:.2}%)")
    };
    let ask_places = move || 0..ask_rows.with(Vec::len);
    let bid_places = move || 0..bid_rows.with(Vec::len);
    view! {
        <div data-slot="order-book" role="group" aria-label=label class=classes>
            <Show
                when=move || has_book.get()
                fallback=|| view! { <p class=EMPTY>"No orders in the book"</p> }
            >
                <div aria-hidden="true" class=cn(&[COLUMNS, HEADINGS])>
                    <span>"Price"</span>
                    <span>"Size"</span>
                    <span>"Total"</span>
                </div>
                <For each=ask_places key=|place| *place let:place>
                    <LevelButton
                        rows=ask_rows
                        place=place
                        side=BookSide::Ask
                        decimals=decimals
                        on_pick=on_pick
                    />
                </For>
                <div class=SPREAD>
                    <span class="font-medium">{middle}</span>
                    <span class="text-muted-foreground text-xs">{spread}</span>
                </div>
                <For each=bid_places key=|place| *place let:place>
                    <LevelButton
                        rows=bid_rows
                        place=place
                        side=BookSide::Bid
                        decimals=decimals
                        on_pick=on_pick
                    />
                </For>
            </Show>
        </div>
    }
}
