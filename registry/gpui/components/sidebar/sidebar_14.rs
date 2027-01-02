use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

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

#[derive(Clone)]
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

fn order_row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.06))
        })
}

fn fact_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .text_size(px(13.0))
}

fn details_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_5()
        .px_3()
        .pb_4()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn step_dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.25))
        .mt_1p5()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
}

struct OrderRow {
    key: Key,
    order: &'static Order,
    chosen: Signal<&'static Order>,
}

component!(OrderRow);

impl OrderRow {
    #[track_caller]
    pub fn new(order: &'static Order, chosen: Signal<&'static Order>) -> Self {
        Self {
            key: Key::here(),
            order,
            chosen,
        }
    }
}

impl RenderOnce for OrderRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { order, chosen, .. } = self;

        let sidebar = use_sidebar(window, cx);
        let chosen = chosen;
        let is_chosen = chosen() == order;
        let open = {
            let order = order;
            move |_: ClickEvent| {
                chosen.set(order);
                if !sidebar.is_shown() {
                    sidebar.toggle();
                }
            }
        };
        div().child(
            html::button()
                .look(order_row_look())
                .aria_pressed(is_chosen)
                .on_click(open)
                .child(
                    CompanyMark::new()
                        .seed(order.customer)
                        .size(CompanyMarkSize::Sm),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(order.customer),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(format!("Order {}", order.id)),
                        ),
                )
                .child(
                    Badge::new()
                        .variant(order.status.badge())
                        .child(order.status.label()),
                ),
        )
    }
}

struct OrderDetails {
    key: Key,
    order: &'static Order,
}

component!(OrderDetails);

impl OrderDetails {
    #[track_caller]
    pub fn new(order: &'static Order) -> Self {
        Self {
            key: Key::here(),
            order,
        }
    }
}

impl RenderOnce for OrderDetails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { order, .. } = self;

        div()
            .look(details_look())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(CompanyMark::new().seed(order.customer))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(order.customer),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("Order {}", order.id)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .child(
                        div()
                            .look(fact_look())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Total"),
                            )
                            .child(div().look(Look::new().tabular()).child(order.total)),
                    )
                    .child(
                        div()
                            .look(fact_look())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Owner"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                                    .child(
                                        Avatar::new().look(Look::new().size_4()).seed(order.owner),
                                    )
                                    .child(div().look(Look::new().truncate()).child(order.owner)),
                            ),
                    )
                    .child(
                        div()
                            .look(fact_look())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Address"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_right().balance())
                                    .child(order.address),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("History"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .children(order.steps.iter().map(|step| {
                                div()
                                    .id(step.label)
                                    .look(Look::new().flex().gap_2().text_size(px(13.0)))
                                    .child(div().look(step_dot_look()))
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(step.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(step.time),
                                    )
                            })),
                    ),
            )
    }
}

pub struct Sidebar14 {
    key: Key,
}

component!(Sidebar14);
ndekoui_gpui::default_new!(Sidebar14);

#[allow(dead_code)]
impl Sidebar14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chosen = use_signal(window, cx, || &ORDERS[0]);
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    SidebarInset::new()
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .h_12()
                                        .flex_shrink_0()
                                        .items_center()
                                        .gap_2()
                                        .pr_2p5()
                                        .pl_5(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Orders"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Illustrative"),
                                )
                                .child(
                                    SidebarTrigger::new()
                                        .side(SidebarSide::Right)
                                        .label("Toggle the order details"),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_h_0()
                                        .flex_1()
                                        .flex_col()
                                        .gap_px()
                                        .overflow_y_scroll()
                                        .px_2()
                                        .pb_3(),
                                )
                                .role(Role::List)
                                .children(
                                    ORDERS
                                        .iter()
                                        .map(|order| OrderRow::new(order, chosen).key(order.id)),
                                ),
                        ),
                )
                .child(
                    Sidebar::new()
                        .side(SidebarSide::Right)
                        .label("Order details")
                        .close_label("Close the order details")
                        .child(
                            SidebarHeader::new()
                                .look(Look::new().h_12().justify_center().px_3())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Details"),
                                ),
                        )
                        .child(
                            SidebarContent::new().children(
                                std::iter::once(chosen())
                                    .map(|order| OrderDetails::new(order).key(order.id)),
                            ),
                        ),
                ),
        )
    }
}
