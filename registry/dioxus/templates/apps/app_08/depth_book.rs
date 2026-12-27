use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
fn BookLevel(row: BookRow, is_ask: bool, on_take: EventHandler<(i64, bool)>) -> Element {
    let cents = row.cents;
    let action = action_of(is_ask, &row.price);
    rsx! {
        button {
            r#type: "button",
            "aria-label": "{action}, {row.size} shares",
            onclick: move |_| on_take.call((cents, is_ask)),
            class: "hover:bg-foreground/5 focus-visible:ring-ring/25 relative grid min-h-6 w-full flex-1 cursor-pointer grid-cols-3 items-center gap-2 px-3 text-xs tabular-nums outline-none focus-visible:ring-[3px]",
            span {
                "aria-hidden": "true",
                class: cn(&[DEPTH, depth_look_of(is_ask)]),
                style: row.depth,
            }
            span { class: price_look_of(is_ask), "{row.price}" }
            span { class: "text-end", "{row.size}" }
            span { class: "text-muted-foreground text-end", "{row.total}" }
        }
    }
}

#[component]
pub fn DepthBook(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let asks = desk.read().book(true);
    let bids = desk.read().book(false);
    let spread = desk.read().spread_label();
    let price = desk.read().quote().price;
    let take = move |(cents, is_ask): (i64, bool)| desk.write().take_level(cents, is_ask);
    rsx! {
        h2 { class: PANEL_TITLE, "Order book" }
        div { "aria-hidden": "true", class: "text-muted-foreground grid shrink-0 grid-cols-3 gap-2 px-3 pb-1 text-xs",
            span { "Price" }
            span { class: "text-end", "Shares" }
            span { class: "text-end", "Total" }
        }
        div { class: "flex min-h-0 flex-1 flex-col overflow-y-auto pb-2",
            for (place , row) in asks.into_iter().enumerate() {
                BookLevel { key: "{place}", row, is_ask: true, on_take: take }
            }
            div { class: "flex shrink-0 items-baseline justify-between px-3 py-2",
                span { class: "text-sm font-semibold tabular-nums", "{price}" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{spread}" }
            }
            for (place , row) in bids.into_iter().enumerate() {
                BookLevel { key: "{place}", row, is_ask: false, on_take: take }
            }
        }
    }
}
