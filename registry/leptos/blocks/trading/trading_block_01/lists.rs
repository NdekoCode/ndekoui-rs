use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::XIcon;

use super::desk::{Desk, Holding, Working};
use super::live::{Board, Quote, flash_class_of};
use super::panel::SymbolCell;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::{TrendText, figure_of, money_of, signed_money_of};

const WATCH_ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] aria-current:bg-foreground/[0.06] flex h-12 w-full cursor-pointer items-center justify-between gap-2 rounded-md px-2 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const TABLE_ROW: &str = "hover:bg-foreground/[0.03] flex min-h-12 items-center gap-3 rounded-md px-2 text-[13px] tabular-nums transition-[background-color,opacity] duration-150 starting:opacity-0";

const EMPTY: &str = "text-muted-foreground flex h-24 items-center justify-center px-6 text-center text-[13px] text-pretty";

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

#[component]
fn WatchRow(
    quote: Quote,
    board: RwSignal<Board>,
    symbol: RwSignal<&'static str>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let listing = quote.listing;
    let own = listing.symbol;
    let live = Memo::new(move |_| board.with(|board| board.quote(own)));
    let change = Signal::derive(move || live.get().change());
    let price_class = move || {
        let fresh = board.with(|board| board.fresh_trend(own));
        cn(&["px-1", flash_class_of(fresh)])
    };
    let current = move || {
        let is_current = symbol.get() == own;
        is_current.then_some("true")
    };
    view! {
        <li>
            <button
                type="button"
                aria-current=current
                class=WATCH_ROW
                on:click=move |_| on_pick.run(own)
            >
                <SymbolCell symbol=own name=listing.name />
                <span class="flex shrink-0 flex-col items-end text-[13px] font-medium tabular-nums">
                    <span class=price_class>{move || figure_of(live.get().price, 2)}</span>
                    <TrendText value=change class="px-1 text-xs" />
                </span>
            </button>
        </li>
    }
}

#[component]
pub fn Watchlist(
    board: RwSignal<Board>,
    symbol: RwSignal<&'static str>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let quotes = board.with_untracked(|board| board.quotes.clone());
    let rows = quotes
        .into_iter()
        .map(|quote| {
            view! { <WatchRow quote=quote board=board symbol=symbol on_pick=on_pick /> }
        })
        .collect_view();
    view! { <ul class="min-h-0 flex-1 overflow-y-auto px-2 pb-2">{rows}</ul> }
}

fn holding_row(
    holding: Holding,
    board: RwSignal<Board>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let symbol = holding.symbol;
    let name = board.with_untracked(|board| board.quote(symbol).listing.name);
    let price = Memo::new(move |_| board.with(|board| board.price(symbol)));
    let value = move || money_of(f64::from(holding.quantity) * price.get());
    let profit = Signal::derive(move || profit_of(&holding, price.get()));
    let profit_text = Signal::derive(move || signed_money_of(profit.get()));
    let show = move |_: ev::MouseEvent| on_pick.run(symbol);
    view! {
        <li class=TABLE_ROW>
            <span class="min-w-0 flex-1">
                <SymbolCell symbol=symbol name=name />
            </span>
            <span class="text-muted-foreground hidden flex-1 text-end @md:block">
                {holding_words_of(&holding)}
            </span>
            <span class="flex-1 text-end font-medium">{value}</span>
            <span class="flex w-24 justify-end">
                <TrendText value=profit text=profit_text />
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                class="hidden @md:inline-flex"
                on_click=show
                attr:aria-label=format!("Show the {symbol} chart")
            >
                "Chart"
            </Button>
        </li>
    }
}

fn holding_key_of(holding: &Holding) -> (&'static str, u32) {
    (holding.symbol, holding.quantity)
}

#[component]
pub fn HoldingList(
    desk: RwSignal<Desk>,
    board: RwSignal<Board>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let has_holdings = move || desk.with(|desk| !desk.holdings.is_empty());
    view! {
        <Show when=has_holdings fallback=|| view! { <p class=EMPTY>{NO_HOLDING}</p> }>
            <ul class="px-2 pb-2">
                <For each=move || desk.get().holdings key=holding_key_of let:holding>
                    {holding_row(holding, board, on_pick)}
                </For>
            </ul>
        </Show>
    }
}

fn order_row(working: Working, desk: RwSignal<Desk>, on_cancel: Callback<u32>) -> impl IntoView {
    let words = working.order.words();
    let cancel_label = format!("Cancel: {words}");
    let title_class = cn(&[
        "min-w-0 flex-1 truncate font-medium",
        working.order.side.ink(),
    ]);
    let current = Memo::new(move |last: Option<&Working>| {
        let kept = last.copied().unwrap_or(working);
        desk.with(|desk| {
            let found = desk.orders.iter().find(|other| other.id == working.id);
            found.copied().unwrap_or(kept)
        })
    });
    let cancel = move |_: ev::MouseEvent| on_cancel.run(working.id);
    view! {
        <li class=TABLE_ROW>
            <span class=title_class>{words}</span>
            <span class="text-muted-foreground flex-1 text-end">
                {move || terms_of(&current.get())}
            </span>
            <span class="hidden w-24 text-end font-medium @md:block">
                {move || money_of(current.get().order.total())}
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                on_click=cancel
                attr:aria-label=cancel_label
            >
                <XIcon class="size-3.5" />
            </Button>
        </li>
    }
}

#[component]
pub fn OrderList(desk: RwSignal<Desk>, on_cancel: Callback<u32>) -> impl IntoView {
    let has_orders = move || desk.with(|desk| !desk.orders.is_empty());
    view! {
        <Show when=has_orders fallback=|| view! { <p class=EMPTY>{NO_ORDER}</p> }>
            <ul class="px-2 pb-2">
                <For each=move || desk.get().orders key=|working| working.id let:working>
                    {order_row(working, desk, on_cancel)}
                </For>
            </ul>
        </Show>
    }
}
