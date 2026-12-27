use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, MapPinIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::customer_of;
use super::format::money_of;
use super::fulfilment::{FulfilmentCard, StepTrack};
use super::model::{LineRow, Shop, Stage};
use super::parts::{ProductTile, StageBadge};

#[component]
fn LineItem(row: LineRow, can_pick: bool, on_toggle: EventHandler<usize>) -> Element {
    let index = row.index;
    let label = format!("Picked {}", row.product.name);
    rsx! {
        li { class: "flex items-center gap-3 py-2",
            if can_pick {
                Checkbox {
                    checked: row.is_picked,
                    on_checked_change: move |_: bool| on_toggle.call(index),
                    aria_label: label,
                }
            }
            ProductTile { kind: row.product.kind }
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{row.product.name}" }
                if let Some(shortage) = row.shortage {
                    span { class: "text-destructive-ink text-xs", "{shortage}" }
                } else {
                    span { class: "text-muted-foreground text-xs tabular-nums",
                        "{row.product.sku}, {row.quantity} ordered"
                    }
                }
            }
            span { class: "text-[13px] tabular-nums", "{row.total}" }
        }
    }
}

#[component]
fn AmountRow(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex justify-between gap-3",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "tabular-nums", "{value}" }
        }
    }
}

#[component]
pub fn OrderDetail(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let current = shop.read().current().cloned();
    let Some(order) = current else {
        return rsx! {
            div { class: "text-muted-foreground flex flex-1 items-center justify-center p-8 text-center text-[13px]",
                "Pick an order to see what it needs"
            }
        };
    };
    let customer = customer_of(order.customer);
    let rows = shop.read().line_rows();
    let can_pick = order.stage == Stage::New;
    let subtotal = money_of(order.subtotal());
    let shipping = money_of(order.shipping);
    let total = money_of(order.total());
    rsx! {
        header { class: "flex shrink-0 items-center gap-2 px-4 py-3",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Back to the orders",
                onclick: move |_| shop.write().close_detail(),
                class: "@5xl:hidden",
                ArrowLeftIcon {}
            }
            div { class: "flex min-w-0 flex-1 flex-col",
                h2 { class: "text-sm font-medium tabular-nums", "Order #{order.number}" }
                p { class: "text-muted-foreground text-xs tabular-nums", "Placed {order.placed}" }
            }
            StageBadge { stage: order.stage }
        }
        div { class: "flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-4 pb-5",
            StepTrack { stage: order.stage }
            FulfilmentCard { key: "{order.number}", shop }
            section { "aria-label": "Items",
                h3 { class: "text-[13px] font-medium", "Items" }
                ul { class: "flex flex-col",
                    for row in rows {
                        LineItem {
                            key: "{row.index}",
                            row,
                            can_pick,
                            on_toggle: move |index: usize| shop.write().toggle_picked(index),
                        }
                    }
                }
                dl { class: "bg-foreground/[0.03] mt-2 flex flex-col gap-1.5 rounded-lg px-3 py-2.5 text-[13px]",
                    AmountRow { label: "Items", value: subtotal }
                    AmountRow { label: "Shipping", value: shipping }
                    div { class: "flex justify-between gap-3 font-medium",
                        dt { "Total" }
                        dd { class: "tabular-nums", "{total}" }
                    }
                }
            }
            section { "aria-label": "Customer", class: "flex flex-col gap-3",
                h3 { class: "text-[13px] font-medium", "Customer" }
                div { class: "flex items-center gap-2.5",
                    Avatar { seed: customer.name, class: "size-8" }
                    div { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-[13px] font-medium", "{customer.name}" }
                        span { class: "text-muted-foreground truncate text-xs", "{customer.email}" }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| shop.write().show_orders_of(customer.name),
                        "All orders"
                    }
                }
                p { class: "text-muted-foreground flex items-start gap-2 text-[13px]",
                    MapPinIcon { class: "mt-0.5 size-4 shrink-0" }
                    "{customer.address}, {customer.town}"
                }
            }
        }
    }
}
