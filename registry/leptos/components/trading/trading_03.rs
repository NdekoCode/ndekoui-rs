use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::icons::{PauseIcon, PlayIcon, XIcon};

use super::parts::live::use_live_board;
use super::parts::market::{Book, book_of, cents_of};
use super::parts::panel::{Panel, SIMULATED};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::order_book::{BookLevel, OrderBook};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::figure_of;

const SYMBOL: &str = "HLDN";

const DEPTH: usize = 40;

const ROWS: usize = 8;

const PRESSURE_FILL: &str = "bg-success absolute inset-0 origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn group_segments() -> Vec<Segment> {
    vec![
        Segment::new("0.02", "0.02"),
        Segment::new("0.10", "0.10"),
        Segment::new("0.25", "0.25"),
    ]
}

fn bucket_of(price: f64, group: f64, is_bid: bool) -> f64 {
    let place = price / group;
    let mut whole = (place - 0.000_1).ceil();
    if is_bid {
        whole = (place + 0.000_1).floor();
    }
    cents_of(whole * group)
}

fn grouped_levels_of(levels: &[BookLevel], group: f64, is_bid: bool) -> Vec<BookLevel> {
    let mut grouped: Vec<BookLevel> = Vec::new();
    for level in levels {
        let price = bucket_of(level.price, group, is_bid);
        let last = grouped.last_mut().filter(|last| last.price == price);
        if let Some(last) = last {
            last.size += level.size;
            continue;
        }
        grouped.push(BookLevel {
            price,
            size: level.size,
        });
    }
    grouped
}

fn grouped_book_of(price: f64, beat: u32, group: f64) -> Book {
    let book = book_of(price, beat / 2 + 9, DEPTH);
    Book {
        bids: grouped_levels_of(&book.bids, group, true),
        asks: grouped_levels_of(&book.asks, group, false),
    }
}

fn size_of(levels: &[BookLevel]) -> f64 {
    let mut size = 0.0;
    for level in levels.iter().take(ROWS) {
        size += level.size;
    }
    size
}

fn bid_share_of(book: &Book) -> f64 {
    let bids = size_of(&book.bids);
    let asks = size_of(&book.asks);
    let both = bids + asks;
    if both == 0.0 {
        return 0.5;
    }
    bids / both
}

fn group_from(id: &str) -> f64 {
    id.parse::<f64>().unwrap_or(0.02)
}

fn pause_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Hold the book still";
    }
    "Follow the book again"
}

fn price_mark(price: f64, own_prices: RwSignal<Vec<f64>>) -> impl IntoView {
    let text = figure_of(price, 2);
    let label = format!("Remove the mark at {text}");
    let remove = move |_: ev::MouseEvent| {
        own_prices.update(|prices| prices.retain(|kept| *kept != price));
    };
    view! {
        <Button
            variant=ButtonVariant::Secondary
            size=ButtonSize::Sm
            class="tabular-nums"
            on_click=remove
            attr:aria-label=label
        >
            {text}
            <XIcon class="size-3" />
        </Button>
    }
}

#[component]
pub fn Trading03() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let group_id = RwSignal::new("0.02".to_string());
    let own_prices = RwSignal::new(Vec::<f64>::new());
    let book = Memo::new(move |_| {
        let group = group_id.with(|id| group_from(id));
        board.with(|live| grouped_book_of(live.price(SYMBOL), live.beat, group))
    });
    let bids = Signal::derive(move || book.with(|book| book.bids.clone()));
    let asks = Signal::derive(move || book.with(|book| book.asks.clone()));
    let share = Memo::new(move |_| book.with(bid_share_of));
    let bid_percent = move || figure_of(share.get() * 100.0, 0);
    let ask_percent = move || figure_of(100.0 - (share.get() * 100.0).round(), 0);
    let toggle_price = move |price: f64| {
        own_prices.update(|prices| {
            let place = prices.iter().position(|kept| *kept == price);
            match place {
                Some(place) => {
                    prices.remove(place);
                }
                None => prices.push(price),
            }
        });
    };
    let toggle =
        move |_: ev::MouseEvent| is_running.update(|is_running| *is_running = !*is_running);
    let pause_label = move || pause_label_of(is_running.get());
    let has_marks = move || own_prices.with(|prices| !prices.is_empty());
    let marks = move || {
        own_prices
            .get()
            .into_iter()
            .map(|price| price_mark(price, own_prices))
            .collect_view()
    };
    let hint = || {
        view! {
            <p class="text-muted-foreground px-4 pb-4 text-xs">
                "Press a price to mark a resting order there."
            </p>
        }
    };

    view! {
        <Panel
            title=format!("{SYMBOL} order book")
            note=SIMULATED
            class="max-w-sm"
            actions=move || {
                view! {
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        on_click=toggle
                        attr:aria-label=pause_label
                    >
                        <Show when=move || is_running.get() fallback=|| view! { <PlayIcon /> }>
                            <PauseIcon />
                        </Show>
                    </Button>
                }
            }
        >
            <div class="flex items-center justify-between gap-3 px-4 pb-3">
                <span class="text-muted-foreground text-xs">"Group prices by"</span>
                <Segments
                    value=group_id
                    segments=group_segments()
                    label="Group prices by"
                    on_value_change=move |id: String| group_id.set(id)
                />
            </div>
            <OrderBook
                bids=bids
                asks=asks
                rows=ROWS
                own_prices=own_prices
                label=format!("Order book of {SYMBOL}")
                on_pick=toggle_price
                class="px-1"
            />
            <div class="flex flex-col gap-1.5 px-4 pt-3 pb-3 text-xs tabular-nums">
                <div class="flex justify-between">
                    <span class="text-success-foreground">{bid_percent} "% bids"</span>
                    <span class="text-destructive-ink">{ask_percent} "% asks"</span>
                </div>
                <span
                    aria-hidden="true"
                    class="bg-destructive relative h-1 w-full overflow-hidden rounded-full"
                >
                    <span
                        class=PRESSURE_FILL
                        style=move || format!("transform:scaleX({:.3})", share.get())
                    ></span>
                </span>
            </div>
            <AnimatedSize>
                <Show when=has_marks fallback=hint>
                    <div class="flex flex-wrap items-center gap-1.5 px-4 pb-4">{marks}</div>
                </Show>
            </AnimatedSize>
        </Panel>
    }
}
