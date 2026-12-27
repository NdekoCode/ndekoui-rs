use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::XIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::looks::{PANEL_TITLE, move_look_of, side_look_of};
use super::model::{Desk, LotRow};

const CELL: &str = "py-1.5 text-end tabular-nums";

const EMPTY: &str = "text-muted-foreground px-3 pb-4 text-xs";

#[component]
fn LotLine(row: LotRow, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let index = row.index;
    rsx! {
        tr { class: "hairline-t border-border",
            td { class: "py-1.5 ps-3",
                button {
                    r#type: "button",
                    onclick: move |_| desk.write().open_listing(index),
                    class: "focus-visible:ring-ring/25 cursor-pointer rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                    "{row.symbol}"
                }
            }
            td { class: CELL, "{row.shares}" }
            td { class: cn(&[CELL, "hidden @lg:table-cell"]), "{row.average}" }
            td { class: cn(&[CELL, "hidden @lg:table-cell"]), "{row.value}" }
            td { class: cn(&[CELL, move_look_of(row.is_gain)]), "{row.gain}" }
            td { class: "py-1 ps-3 pe-2 text-end",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_label: "Sell all {row.symbol}",
                    onclick: move |_| desk.write().close_lot(index),
                    "Close"
                }
            }
        }
    }
}

#[component]
pub fn Positions(desk: Signal<Desk>) -> Element {
    let rows = desk.read().lot_rows();
    let is_empty = rows.is_empty();
    rsx! {
        h2 { class: PANEL_TITLE, "Positions" }
        if is_empty {
            p { class: EMPTY, "Nothing held. A filled buy order shows up here." }
        } else {
            div { class: "overflow-x-auto",
                table { class: "w-full text-[13px]",
                    thead { class: "text-muted-foreground text-xs",
                        tr {
                            th { scope: "col", class: "ps-3 pb-1.5 text-start font-normal", "Symbol" }
                            th { scope: "col", class: "pb-1.5 text-end font-normal", "Shares" }
                            th { scope: "col", class: "hidden pb-1.5 text-end font-normal @lg:table-cell", "Average" }
                            th { scope: "col", class: "hidden pb-1.5 text-end font-normal @lg:table-cell", "Value" }
                            th { scope: "col", class: "pb-1.5 text-end font-normal", "Gain" }
                            th { scope: "col", class: "pe-3",
                                span { class: "sr-only", "Action" }
                            }
                        }
                    }
                    tbody {
                        for row in rows {
                            LotLine { key: "{row.index}", row, desk }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Orders(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let orders = desk.read().order_rows();
    let fills = desk.read().fills.clone();
    let has_no_order = orders.is_empty();
    let has_no_fill = fills.is_empty();
    rsx! {
        h2 { class: PANEL_TITLE, "Waiting orders" }
        if has_no_order {
            p { class: EMPTY, "No limit order is waiting." }
        }
        ul { class: "flex flex-col gap-px px-3 text-[13px]",
            for order in orders {
                li { key: "{order.id}", class: "flex min-h-8 items-center gap-2",
                    span { class: side_look_of(order.side), "{order.side.label()}" }
                    span { class: "min-w-0 flex-1 truncate tabular-nums", "{order.symbol}, {order.text}" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Cancel the {order.symbol} order",
                        onclick: move |_| desk.write().cancel(order.id),
                        XIcon {}
                    }
                }
            }
        }
        h2 { class: PANEL_TITLE, "Filled this session" }
        if has_no_fill {
            p { class: EMPTY, "Your fills are listed here, newest first." }
        }
        ul { class: "flex flex-col gap-px px-3 pb-3 text-[13px]",
            for fill in fills {
                li { key: "{fill.id}", class: "flex min-h-7 items-center gap-2",
                    span { class: side_look_of(fill.side), "{fill.side.label()}" }
                    span { class: "min-w-0 flex-1 truncate tabular-nums", "{fill.text}" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{fill.time}" }
                }
            }
        }
    }
}
