use dioxus::prelude::*;

use crate::components::sidebar_14::parts::demo::DemoFrame;
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarHeader, SidebarInset, SidebarProvider,
    SidebarSide, SidebarTrigger, use_sidebar,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Packing,
    Shipped,
    Late,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Packing => "Packing",
            Self::Shipped => "Shipped",
            Self::Late => "Late",
        }
    }

    fn badge(self) -> BadgeVariant {
        match self {
            Self::Packing => BadgeVariant::Info,
            Self::Shipped => BadgeVariant::Success,
            Self::Late => BadgeVariant::Warning,
        }
    }
}

struct Step {
    label: &'static str,
    time: &'static str,
}

struct Order {
    id: &'static str,
    customer: &'static str,
    owner: &'static str,
    total: &'static str,
    address: &'static str,
    status: Status,
    steps: &'static [Step],
}

impl PartialEq for Order {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

static ORDERS: [Order; 5] = [
    Order {
        id: "2207",
        customer: "Harbor Freight Co",
        owner: "Naomi Adler",
        total: "$1,240",
        address: "12 Quay Street, Port Alder",
        status: Status::Packing,
        steps: &[
            Step {
                label: "Payment received",
                time: "9:02",
            },
            Step {
                label: "Sent to the warehouse",
                time: "9:40",
            },
        ],
    },
    Order {
        id: "2206",
        customer: "Pine and Oak",
        owner: "Ilan Brook",
        total: "$380",
        address: "4 Mill Lane, Westbrook",
        status: Status::Shipped,
        steps: &[
            Step {
                label: "Payment received",
                time: "Mon",
            },
            Step {
                label: "Packed by Rosa Lind",
                time: "Mon",
            },
            Step {
                label: "Handed to the carrier",
                time: "Tue",
            },
        ],
    },
    Order {
        id: "2204",
        customer: "Kestrel Studio",
        owner: "Rosa Lind",
        total: "$2,075",
        address: "Unit 8, Foundry Yard",
        status: Status::Late,
        steps: &[
            Step {
                label: "Payment received",
                time: "Fri",
            },
            Step {
                label: "One product out of stock",
                time: "Mon",
            },
        ],
    },
    Order {
        id: "2203",
        customer: "Lumen Books",
        owner: "Ilan Brook",
        total: "$96",
        address: "31 Station Road, Elmhurst",
        status: Status::Shipped,
        steps: &[
            Step {
                label: "Payment received",
                time: "Thu",
            },
            Step {
                label: "Handed to the carrier",
                time: "Fri",
            },
        ],
    },
    Order {
        id: "2201",
        customer: "Northlight Dental",
        owner: "Naomi Adler",
        total: "$512",
        address: "2 Park Row, Port Alder",
        status: Status::Packing,
        steps: &[Step {
            label: "Payment received",
            time: "Thu",
        }],
    },
];

const ORDER_ROW: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.06] flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const FACT: &str = "flex items-start justify-between gap-3 text-[13px]";

const DETAILS: &str = "flex flex-col gap-5 px-3 pb-4 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

const STEP_DOT: &str = "bg-foreground/25 mt-1.5 size-1.5 shrink-0 rounded-full";

#[component]
fn OrderRow(order: &'static Order, chosen: Signal<&'static Order>) -> Element {
    let sidebar = use_sidebar();
    let mut chosen = chosen;
    let is_chosen = chosen() == order;
    let open = move |_: MouseEvent| {
        chosen.set(order);
        if !sidebar.is_shown() {
            sidebar.toggle();
        }
    };
    rsx! {
        li {
            button {
                r#type: "button",
                aria_pressed: is_chosen.to_string(),
                class: ORDER_ROW,
                onclick: open,
                CompanyMark { seed: order.customer, size: CompanyMarkSize::Sm }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{order.customer}" }
                    span { class: "text-muted-foreground truncate text-xs tabular-nums", "Order {order.id}" }
                }
                Badge { variant: order.status.badge(), "{order.status.label()}" }
            }
        }
    }
}

#[component]
fn OrderDetails(order: &'static Order) -> Element {
    rsx! {
        div { class: DETAILS,
            div { class: "flex items-center gap-2.5",
                CompanyMark { seed: order.customer }
                div { class: "min-w-0",
                    p { class: "truncate text-sm font-medium", "{order.customer}" }
                    p { class: "text-muted-foreground text-xs tabular-nums", "Order {order.id}" }
                }
            }
            dl { class: "flex flex-col gap-2.5",
                div { class: FACT,
                    dt { class: "text-muted-foreground", "Total" }
                    dd { class: "tabular-nums", "{order.total}" }
                }
                div { class: FACT,
                    dt { class: "text-muted-foreground", "Owner" }
                    dd { class: "flex min-w-0 items-center gap-1.5",
                        Avatar { seed: order.owner, class: "size-4" }
                        span { class: "truncate", "{order.owner}" }
                    }
                }
                div { class: FACT,
                    dt { class: "text-muted-foreground", "Address" }
                    dd { class: "text-right text-balance", "{order.address}" }
                }
            }
            div { class: "flex flex-col gap-2",
                p { class: "text-muted-foreground text-xs font-medium", "History" }
                ol { class: "flex flex-col gap-2",
                    for step in order.steps.iter() {
                        li { key: "{step.label}", class: "flex gap-2 text-[13px]",
                            span { class: STEP_DOT }
                            span { class: "min-w-0 flex-1", "{step.label}" }
                            span { class: "text-muted-foreground text-xs tabular-nums", "{step.time}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar14() -> Element {
    let chosen = use_signal(|| &ORDERS[0]);
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                SidebarInset {
                    div { class: "flex h-12 shrink-0 items-center gap-2 pr-2.5 pl-5",
                        h2 { class: "min-w-0 flex-1 truncate text-sm font-medium", "Orders" }
                        span { class: "text-muted-foreground text-xs", "Illustrative" }
                        SidebarTrigger { side: SidebarSide::Right, label: "Toggle the order details" }
                    }
                    ul { class: "flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-2 pb-3",
                        for order in ORDERS.iter() {
                            OrderRow { key: "{order.id}", order, chosen }
                        }
                    }
                }
                Sidebar { side: SidebarSide::Right, label: "Order details", close_label: "Close the order details",
                    SidebarHeader { class: "h-12 justify-center px-3",
                        p { class: "text-[13px] font-medium", "Details" }
                    }
                    SidebarContent {
                        for order in std::iter::once(chosen()) {
                            OrderDetails { key: "{order.id}", order }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
