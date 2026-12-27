use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronRightIcon;

use crate::components::ui::avatar::Avatar;

use super::model::{CustomerRow, Shop};
use super::parts::{EmptyList, SearchField};

const ROW: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[auto_minmax(0,1fr)_auto_auto] items-center gap-3 rounded-lg px-3 py-2.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] @3xl:grid-cols-[auto_minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_5rem_6rem_auto]";

#[component]
fn CustomerButton(row: CustomerRow, on_open: EventHandler<&'static str>) -> Element {
    let customer = row.customer;
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| on_open.call(customer.name),
            class: ROW,
            Avatar { seed: customer.name, class: "size-8" }
            span { class: "flex min-w-0 flex-col",
                span { class: "truncate font-medium", "{customer.name}" }
                span { class: "text-muted-foreground truncate text-xs", "{customer.email}" }
            }
            span { class: "text-muted-foreground hidden truncate @3xl:block", "{customer.town}" }
            span { class: "text-muted-foreground hidden truncate tabular-nums @3xl:block", "{row.last}" }
            span { class: "text-muted-foreground hidden tabular-nums @3xl:block", "{row.orders}" }
            span { class: "text-end font-medium tabular-nums", "{row.spent}" }
            ChevronRightIcon { class: "text-muted-foreground size-4" }
        }
    }
}

#[component]
pub fn CustomersPage(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let rows = shop.read().customer_rows();
    let is_empty = rows.is_empty();
    let query = shop.read().customer_query.clone();
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4 @2xl:p-5",
            div { class: "flex flex-col gap-2 @2xl:flex-row @2xl:items-center @2xl:justify-between",
                SearchField {
                    label: "Search name or town",
                    value: query,
                    on_change: move |text: String| shop.write().customer_query = text,
                }
                p { class: "text-muted-foreground text-xs", "Pick a customer to see their orders" }
            }
            div { class: "bg-card hairline-ring ring-border rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                if is_empty {
                    EmptyList {
                        title: "Nobody by that name",
                        line: "Check the spelling, or search for a town.",
                        action: "Show all customers",
                        on_action: move |()| shop.write().customer_query.clear(),
                    }
                } else {
                    div { class: "flex flex-col gap-px",
                        for row in rows {
                            CustomerButton {
                                key: "{row.customer.id}",
                                row,
                                on_open: move |name: &'static str| shop.write().show_orders_of(name),
                            }
                        }
                    }
                }
            }
        }
    }
}
