use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::{FIELDS, FieldId, LINE_ITEMS, field_of};

const BOX: &str = "hairline-ring focus-visible:ring-ring -mx-1 cursor-pointer rounded-sm px-1 text-start font-medium transition-[background-color,box-shadow] duration-200 outline-none focus-visible:ring-2";

/// What every value on the page shares: the pointed field, how many fields
/// were read so far (their boxes are marked on the page), and the
/// pointer's moves.
#[derive(Clone, Copy, PartialEq)]
pub struct PointHandlers {
    pub active_id: Option<FieldId>,
    pub shown: usize,
    pub on_point: EventHandler<Option<FieldId>>,
    pub on_pick: EventHandler<FieldId>,
}

fn box_tone_of(is_active: bool, is_read: bool) -> &'static str {
    if is_active {
        return "bg-primary/15 ring-primary/60";
    }
    if is_read {
        return "bg-primary/[0.06] ring-primary/25";
    }
    "ring-transparent"
}

fn is_read_of(id: FieldId, shown: usize) -> bool {
    let mut read = FIELDS.iter().take(shown);
    read.any(|field| field.id == id)
}

/// A value on the page. It lights with its row in the list, whichever of
/// the two is pointed at.
#[component]
fn ValueBox(
    id: FieldId,
    handlers: PointHandlers,
    #[props(default)] class: &'static str,
) -> Element {
    let field = field_of(id);
    let is_active = handlers.active_id == Some(id);
    let is_read = is_read_of(id, handlers.shown);
    let tone = box_tone_of(is_active, is_read);
    let classes = cn(&[BOX, tone, class]);
    let on_point = handlers.on_point;
    let on_pick = handlers.on_pick;

    rsx! {
        button {
            r#type: "button",
            "data-box": id.key(),
            "aria-label": "{field.label}: {field.printed}",
            onmouseenter: move |_| on_point.call(Some(id)),
            onmouseleave: move |_| on_point.call(None),
            onfocus: move |_| on_point.call(Some(id)),
            onblur: move |_| on_point.call(None),
            onclick: move |_| on_pick.call(id),
            class: classes,
            {field.printed}
        }
    }
}

/// The small label under a value on the scanned page.
#[component]
fn Caption(text: &'static str) -> Element {
    rsx! {
        span { class: "text-muted-foreground", {text} }
    }
}

/// The order's first page: its number and date, the parties and the lines.
#[component]
fn FirstPage(handlers: PointHandlers) -> Element {
    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: "flex items-start justify-between gap-3",
                div { class: "flex flex-col",
                    span { class: "text-base font-semibold", "Purchase order" }
                    Caption { text: "Tallis Studio" }
                }
                div { class: "flex flex-col items-end",
                    Caption { text: "Number" }
                    ValueBox { id: FieldId::PoNumber, handlers }
                }
            }
            div { class: "flex flex-col",
                Caption { text: "Order date" }
                span {
                    ValueBox { id: FieldId::OrderDate, handlers }
                }
            }
            div { class: "grid grid-cols-2 gap-4",
                div { class: "flex flex-col",
                    Caption { text: "Supplier" }
                    span {
                        ValueBox { id: FieldId::Supplier, handlers }
                    }
                    span { "22 Dock Road, Rotterdam" }
                }
                div { class: "flex flex-col",
                    Caption { text: "Bill to" }
                    span {
                        ValueBox { id: FieldId::BillTo, handlers }
                    }
                    span { "Lisbon" }
                }
            }
            div { class: "flex flex-col",
                Caption { text: "Ship to" }
                span { "Warehouse 3, same address" }
            }
        }
    }
}

/// The order's second page: the total, the payment terms and the delivery date.
#[component]
fn SecondPage(handlers: PointHandlers) -> Element {
    rsx! {
        div { class: "flex flex-col gap-5",
            table { class: "w-full text-start",
                thead {
                    tr { class: "text-muted-foreground",
                        th { class: "pb-1 text-start font-normal", "Item" }
                        th { class: "w-10 pb-1 text-end font-normal", "Qty" }
                        th { class: "w-20 pb-1 text-end font-normal", "Amount" }
                    }
                }
                tbody {
                    for item in LINE_ITEMS.iter() {
                        tr {
                            key: "{item.name}",
                            class: "hairline-t border-border",
                            td { class: "py-1.5 pe-2", {item.name} }
                            td { class: "py-1.5 text-end tabular-nums", "{item.quantity}" }
                            td { class: "py-1.5 text-end tabular-nums", {item.amount} }
                        }
                    }
                }
            }
            div { class: "flex items-center justify-end gap-3",
                Caption { text: "Total" }
                ValueBox { id: FieldId::Currency, handlers }
                ValueBox {
                    id: FieldId::Total,
                    handlers,
                    class: "text-sm tabular-nums",
                }
            }
            div { class: "grid grid-cols-2 gap-4",
                div { class: "relative flex flex-col",
                    Caption { text: "Payment terms" }
                    span {
                        ValueBox { id: FieldId::PaymentTerms, handlers }
                    }
                    span {
                        "aria-label": "Handwritten note: Net 45",
                        class: "text-info-foreground absolute start-14 top-7 -rotate-6 font-medium",
                        "Net 45?"
                    }
                }
                div { class: "relative flex flex-col",
                    Caption { text: "Delivery date" }
                    span {
                        ValueBox { id: FieldId::DeliveryDate, handlers }
                    }
                    span {
                        "aria-label": "Stamp: Received",
                        class: "text-destructive-ink/70 border-destructive-ink/50 absolute start-12 top-3 rotate-[-8deg] rounded-sm border px-1.5 py-0.5 font-semibold",
                        "Received"
                    }
                }
            }
        }
    }
}

/// The page of the purchase order the viewer shows.
#[component]
pub fn DocumentPage(page: u8, handlers: PointHandlers) -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] min-h-[19rem] rounded-lg p-5 text-xs leading-relaxed shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            if page == 1 {
                FirstPage { handlers }
            }
            if page == 2 {
                SecondPage { handlers }
            }
        }
    }
}
