use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::smooth_scroll::SmoothScroll;

#[derive(Clone)]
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

fn order_row(order: Order) -> AnyElement {
    div()
        .id(order.id)
        .look(
            Look::new()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .rounded(theme().radius_md)
                .px_3()
                .py_2()
                .text_size(px(13.0)),
        )
        .child(
            div()
                .look(Look::new().text_color(theme().muted_foreground).tabular())
                .child(order.id),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .flex_1()
                        .truncate(),
                )
                .child(order.trader),
        )
        .child(
            div()
                .look(Look::new().text_color(theme().foreground).tabular())
                .child(order.total),
        )
        .into_any_element()
}

pub struct SmoothScrollNested {
    key: Key,
}

component!(SmoothScrollNested);
ndekoui_gpui::default_new!(SmoothScrollNested);

#[allow(dead_code)]
impl SmoothScrollNested {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SmoothScrollNested {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let notes = NOTES.into_iter().map(|note| {
            div()
                .id(note)
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_sm()
                        .line_height(rems(1.25)),
                )
                .child(note)
                .into_any_element()
        });

        SmoothScroll::new()
            .look(Look::new().h(px(420.0)).w_full().px_6().py_10())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(28.0))
                            .flex_col()
                            .gap_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Saturday orders"),
                    )
                    .children(notes)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .h_48()
                                    .overflow_y_scroll()
                                    .rounded(theme().radius_xl)
                                    .px_1()
                                    .py_1(),
                            )
                            .role(Role::List)
                            .aria_label("Orders")
                            .children(ORDERS.into_iter().map(order_row)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.025))
                                    .text_color(theme().muted_foreground)
                                    .h_32()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_xl)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("The wheel here stays native"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_sm()
                                    .line_height(rems(1.25)),
                            )
                            .child("The rest of the page goes on below, smoothed again."),
                    )
                    .child(div().look(Look::new().h_48())),
            )
    }
}
