use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::looks::PANEL_TITLE;
use super::model::{BookRow, Desk};

const DEPTH: &str = "pointer-events-none absolute inset-0 origin-right transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none rtl:origin-left";

fn depth_look_of(is_ask: bool) -> &'static str {
    if is_ask {
        return "bg-destructive/10";
    }
    "bg-success/10"
}

fn price_look_of(is_ask: bool) -> &'static str {
    if is_ask {
        return "text-destructive-ink text-start";
    }
    "text-success-foreground text-start"
}

fn action_of(is_ask: bool, price: &str) -> String {
    if is_ask {
        return format!("Buy at {price}");
    }
    format!("Sell at {price}")
}

#[component]
fn BookLevel(row: BookRow, is_ask: bool, on_take: Callback<(i64, bool)>) -> impl IntoView {
    let cents = row.cents;
    let action = action_of(is_ask, &row.price);
    let label = format!("{action}, {} shares", row.size);
    view! {
        <button
            type="button"
            aria-label=label
            on:click=move |_| on_take.run((cents, is_ask))
            class="hover:bg-foreground/5 focus-visible:ring-ring/25 relative grid min-h-6 w-full flex-1 cursor-pointer grid-cols-3 items-center gap-2 px-3 text-xs tabular-nums outline-none focus-visible:ring-[3px]"
        >
            <span
                aria-hidden="true"
                class=cn(&[DEPTH, depth_look_of(is_ask)])
                style=row.depth
            ></span>
            <span class=price_look_of(is_ask)>{row.price}</span>
            <span class="text-end">{row.size}</span>
            <span class="text-muted-foreground text-end">{row.total}</span>
        </button>
    }
}

#[component]
pub fn DepthBook(desk: RwSignal<Desk>) -> impl IntoView {
    let asks = Memo::new(move |_| desk.with(|desk| desk.book(true)));
    let bids = Memo::new(move |_| desk.with(|desk| desk.book(false)));
    let spread = Memo::new(move |_| desk.with(Desk::spread_label));
    let price = Memo::new(move |_| desk.with(|desk| desk.quote().price));
    let take = Callback::new(move |(cents, is_ask): (i64, bool)| {
        desk.update(|desk| desk.take_level(cents, is_ask));
    });
    let ask_levels = move || {
        let rows = asks.get();
        rows.into_iter()
            .map(|row| view! { <BookLevel row=row is_ask=true on_take=take /> })
            .collect_view()
    };
    let bid_levels = move || {
        let rows = bids.get();
        rows.into_iter()
            .map(|row| view! { <BookLevel row=row is_ask=false on_take=take /> })
            .collect_view()
    };
    view! {
        <h2 class=PANEL_TITLE>"Order book"</h2>
        <div
            aria-hidden="true"
            class="text-muted-foreground grid shrink-0 grid-cols-3 gap-2 px-3 pb-1 text-xs"
        >
            <span>"Price"</span>
            <span class="text-end">"Shares"</span>
            <span class="text-end">"Total"</span>
        </div>
        <div class="flex min-h-0 flex-1 flex-col overflow-y-auto pb-2">
            {ask_levels}
            <div class="flex shrink-0 items-baseline justify-between px-3 py-2">
                <span class="text-sm font-semibold tabular-nums">{move || price.get()}</span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || spread.get()}
                </span>
            </div>
            {bid_levels}
        </div>
    }
}
