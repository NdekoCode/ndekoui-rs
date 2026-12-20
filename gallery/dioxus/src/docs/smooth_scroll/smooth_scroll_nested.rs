//! The nested areas of ndekoui's Smooth Scroll page, as
//! `app/docs/smooth-scroll/smooth-scroll-nested.tsx` draws them: a list and
//! a box that keep their own wheel inside a smoothed one.

use dioxus::prelude::*;

use crate::components::core::smooth_scroll::SmoothScroll;

struct Order {
    id: &'static str,
    trader: &'static str,
    total: &'static str,
}

const ORDERS: [Order; 10] = [
    Order {
        id: "#2048",
        trader: "Bakery on the corner",
        total: "€42.00",
    },
    Order {
        id: "#2047",
        trader: "Fernhill farm shop",
        total: "€18.50",
    },
    Order {
        id: "#2046",
        trader: "Second-hand books",
        total: "€9.00",
    },
    Order {
        id: "#2045",
        trader: "Cheese and olives",
        total: "€27.80",
    },
    Order {
        id: "#2044",
        trader: "Flower stall",
        total: "€15.00",
    },
    Order {
        id: "#2043",
        trader: "Coffee cart",
        total: "€6.40",
    },
    Order {
        id: "#2042",
        trader: "Ceramics by Ana",
        total: "€64.00",
    },
    Order {
        id: "#2041",
        trader: "Honey from the hills",
        total: "€11.20",
    },
    Order {
        id: "#2040",
        trader: "Bike repairs",
        total: "€25.00",
    },
    Order {
        id: "#2039",
        trader: "Fish market",
        total: "€33.60",
    },
];

const NOTES: [&str; 3] = [
    "The list of orders below scrolls on its own, with the native feel of the system. The page around it is smoothed.",
    "When the list reaches its end, the wheel moves on to the page, as it would without smoothing.",
    "Anything marked with data-smooth-scroll-ignore keeps the native wheel too, which suits maps and canvases that zoom with it.",
];

fn order_row(order: Order) -> Element {
    rsx! {
        li {
            key: "{order.id}",
            class: "flex items-center justify-between gap-3 rounded-md px-3 py-2 text-[13px]",
            span {
                class: "text-muted-foreground tabular-nums",
                {order.id}
            }
            span {
                class: "text-foreground flex-1 truncate",
                {order.trader}
            }
            span {
                class: "text-foreground tabular-nums",
                {order.total}
            }
        }
    }
}

#[component]
pub fn SmoothScrollNested() -> Element {
    let notes = NOTES.into_iter().map(|note| {
        rsx! {
            p {
                key: "{note}",
                class: "text-muted-foreground text-sm",
                {note}
            }
        }
    });

    rsx! {
        SmoothScroll {
            class: "h-[420px] w-full px-6 py-10",
            div {
                class: "mx-auto flex max-w-md flex-col gap-4",
                h3 {
                    class: "text-foreground text-xl font-semibold text-balance",
                    "Saturday orders"
                }
                {notes}
                ul {
                    "aria-label": "Orders",
                    class: "bg-foreground/[0.04] h-48 overflow-y-auto rounded-xl px-1 py-1",
                    {ORDERS.into_iter().map(order_row)}
                }
                div {
                    "data-smooth-scroll-ignore": "true",
                    class: "bg-foreground/[0.025] text-muted-foreground grid h-32 place-items-center rounded-xl text-xs",
                    "The wheel here stays native"
                }
                p {
                    class: "text-muted-foreground text-sm",
                    "The rest of the page goes on below, smoothed again."
                }
                div {
                    class: "h-48",
                }
            }
        }
    }
}
