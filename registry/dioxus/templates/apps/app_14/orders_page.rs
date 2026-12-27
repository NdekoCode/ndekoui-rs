use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::dom::focus_later;
use super::model::{OrderRow, Shop};
use super::order_detail::OrderDetail;
use super::parts::{EmptyList, SearchField, StageBadge};

pub const OPEN_ROW: &str =
    "[aria-label='Order list, arrow keys move between orders'] [aria-pressed='true']";

const LIST_SIDE: &str = "min-h-0 min-w-0 flex-1 flex-col gap-4 overflow-y-auto p-4 @2xl:p-5";

const DETAIL_SIDE: &str = "bg-background min-h-0 min-w-0 flex-1 flex-col @5xl:w-[25rem] @5xl:flex-none @5xl:border-l @5xl:border-border";

const ROW: &str = "grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-0.5 rounded-lg px-3 py-2.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 @2xl:grid-cols-[4rem_minmax(0,1fr)_5rem_6rem_6rem]";

fn list_side_of(is_detail_shown: bool) -> &'static str {
    if is_detail_shown {
        return "hidden @5xl:flex";
    }
    "flex"
}

fn detail_side_of(is_detail_shown: bool) -> &'static str {
    if is_detail_shown {
        return "flex";
    }
    "hidden @5xl:flex"
}

fn row_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-primary/[0.08]";
    }
    "hover:bg-foreground/[0.03]"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

#[component]
fn Figures(shop: Signal<Shop>) -> Element {
    let figures = shop.read().figures();
    rsx! {
        dl { class: "bg-card hairline-ring ring-border grid grid-cols-2 gap-x-4 gap-y-4 rounded-xl px-4 py-3.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:grid-cols-4",
            for figure in figures {
                div { key: "{figure.label}", class: "flex min-w-0 flex-col gap-0.5",
                    dt { class: "text-muted-foreground text-xs", "{figure.label}" }
                    dd { class: "text-lg font-semibold tabular-nums", "{figure.value}" }
                    dd { class: "text-muted-foreground truncate text-xs tabular-nums", "{figure.hint}" }
                }
            }
        }
    }
}

#[component]
fn OrderButton(row: OrderRow, on_open: EventHandler<u32>) -> Element {
    let number = row.number;
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{row.is_open}",
            onclick: move |_| on_open.call(number),
            class: cn(&[ROW, row_look_of(row.is_open)]),
            span { class: "text-muted-foreground order-3 text-xs tabular-nums @2xl:order-none @2xl:text-[13px]",
                "#{row.number}"
            }
            span { class: "order-1 flex min-w-0 flex-col @2xl:order-none",
                span { class: "truncate font-medium", "{row.customer}" }
                span { class: "text-muted-foreground hidden truncate text-xs tabular-nums @2xl:block",
                    "{row.placed}"
                }
            }
            span { class: "text-muted-foreground hidden text-xs @2xl:block", "{row.items}" }
            span { class: "order-4 justify-self-end @2xl:order-none @2xl:justify-self-start",
                StageBadge { stage: row.stage }
            }
            span { class: "order-2 text-end font-medium tabular-nums @2xl:order-none", "{row.total}" }
        }
    }
}

#[component]
pub fn OrdersPage(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let is_detail_shown = shop.read().is_detail_shown;
    let rows = shop.read().order_rows();
    let is_empty = rows.is_empty();
    let counts = shop.read().stage_counts();
    let segments: Vec<Segment> = counts
        .into_iter()
        .map(|count| Segment::new(count.id, count.label))
        .collect();
    let filter_id = shop.read().stage_filter_id();
    let query = shop.read().order_query.clone();
    let shown_total = shop.read().shown_total();
    let walk = move |event: KeyboardEvent| {
        let step = step_of(&event.key().to_string());
        if step == 0 {
            return;
        }
        event.prevent_default();
        shop.write().step_open(step);
        focus_later(OPEN_ROW);
    };
    rsx! {
        div { class: "flex min-h-0 flex-1",
            section {
                "aria-label": "Orders",
                class: cn(&[LIST_SIDE, list_side_of(is_detail_shown)]),
                Figures { shop }
                div { class: "flex flex-col gap-3 @2xl:flex-row @2xl:items-center @2xl:justify-between",
                    div { class: "-mx-1 overflow-x-auto px-1 py-0.5",
                        Segments {
                            label: "Stage",
                            value: filter_id,
                            segments,
                            on_value_change: move |id: String| shop.write().filter_stage(&id),
                            class: "w-max",
                        }
                    }
                    SearchField {
                        label: "Search name or number",
                        value: query,
                        on_change: move |text: String| shop.write().order_query = text,
                    }
                }
                div { class: "bg-card hairline-ring ring-border rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    if is_empty {
                        EmptyList {
                            title: "No order matches",
                            line: "Try another name, or look at every stage again.",
                            action: "Show all orders",
                            on_action: move |()| shop.write().clear_order_filters(),
                        }
                    } else {
                        div {
                            role: "group",
                            "aria-label": "Order list, arrow keys move between orders",
                            onkeydown: walk,
                            class: "flex flex-col gap-px",
                            for row in rows {
                                OrderButton {
                                    key: "{row.number}",
                                    row,
                                    on_open: move |number: u32| shop.write().open(number),
                                }
                            }
                        }
                        p { class: "text-muted-foreground flex justify-between px-3 py-2 text-xs",
                            "Total shown, without cancelled orders"
                            span { class: "text-foreground font-medium tabular-nums", "{shown_total}" }
                        }
                    }
                }
            }
            section {
                "aria-label": "Order detail",
                class: cn(&[DETAIL_SIDE, detail_side_of(is_detail_shown)]),
                OrderDetail { shop }
            }
        }
    }
}
