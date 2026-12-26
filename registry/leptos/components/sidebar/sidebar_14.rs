use leptos::ev;
use leptos::prelude::*;

use crate::components::sidebar::parts::demo::DemoFrame;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::sidebar::{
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
fn OrderRow(order: &'static Order, chosen: RwSignal<&'static Order>) -> impl IntoView {
    let sidebar = use_sidebar();
    let is_chosen = move || (chosen.get() == order).to_string();
    let open = move |_: ev::MouseEvent| {
        chosen.set(order);
        let is_shown = untrack(move || sidebar.is_shown());
        if !is_shown {
            sidebar.toggle();
        }
    };
    view! {
        <li>
            <button type="button" aria-pressed=is_chosen class=ORDER_ROW on:click=open>
                <CompanyMark seed=order.customer size=CompanyMarkSize::Sm />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{order.customer}</span>
                    <span class="text-muted-foreground truncate text-xs tabular-nums">
                        "Order " {order.id}
                    </span>
                </span>
                <Badge variant=order.status.badge()>{order.status.label()}</Badge>
            </button>
        </li>
    }
}

#[component]
fn OrderDetails(order: &'static Order) -> impl IntoView {
    let steps = order.steps.iter().map(|step| {
        view! {
            <li class="flex gap-2 text-[13px]">
                <span class=STEP_DOT></span>
                <span class="min-w-0 flex-1">{step.label}</span>
                <span class="text-muted-foreground text-xs tabular-nums">{step.time}</span>
            </li>
        }
    });
    view! {
        <div class=DETAILS>
            <div class="flex items-center gap-2.5">
                <CompanyMark seed=order.customer />
                <div class="min-w-0">
                    <p class="truncate text-sm font-medium">{order.customer}</p>
                    <p class="text-muted-foreground text-xs tabular-nums">"Order " {order.id}</p>
                </div>
            </div>
            <dl class="flex flex-col gap-2.5">
                <div class=FACT>
                    <dt class="text-muted-foreground">"Total"</dt>
                    <dd class="tabular-nums">{order.total}</dd>
                </div>
                <div class=FACT>
                    <dt class="text-muted-foreground">"Owner"</dt>
                    <dd class="flex min-w-0 items-center gap-1.5">
                        <Avatar seed=order.owner class="size-4" />
                        <span class="truncate">{order.owner}</span>
                    </dd>
                </div>
                <div class=FACT>
                    <dt class="text-muted-foreground">"Address"</dt>
                    <dd class="text-right text-balance">{order.address}</dd>
                </div>
            </dl>
            <div class="flex flex-col gap-2">
                <p class="text-muted-foreground text-xs font-medium">"History"</p>
                <ol class="flex flex-col gap-2">{steps.collect_view()}</ol>
            </div>
        </div>
    }
}

#[component]
pub fn Sidebar14() -> impl IntoView {
    let chosen = RwSignal::new(&ORDERS[0]);
    let rows = ORDERS
        .iter()
        .map(move |order| view! { <OrderRow order=order chosen=chosen /> });
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <SidebarInset>
                    <div class="flex h-12 shrink-0 items-center gap-2 pr-2.5 pl-5">
                        <h2 class="min-w-0 flex-1 truncate text-sm font-medium">"Orders"</h2>
                        <span class="text-muted-foreground text-xs">"Illustrative"</span>
                        <SidebarTrigger side=SidebarSide::Right label="Toggle the order details" />
                    </div>
                    <ul class="flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-2 pb-3">
                        {rows.collect_view()}
                    </ul>
                </SidebarInset>
                <Sidebar
                    side=SidebarSide::Right
                    label="Order details"
                    close_label="Close the order details"
                >
                    <SidebarHeader class="h-12 justify-center px-3">
                        <p class="text-[13px] font-medium">"Details"</p>
                    </SidebarHeader>
                    <SidebarContent>
                        {move || view! { <OrderDetails order=chosen.get() /> }}
                    </SidebarContent>
                </Sidebar>
            </SidebarProvider>
        </DemoFrame>
    }
}
