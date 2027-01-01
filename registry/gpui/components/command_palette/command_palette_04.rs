use gpui::Role;
use ndekoui_gpui::command::CommandRoot;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::command::{CommandEmpty, CommandInput, CommandItem, CommandList};
use crate::components::ui::kbd::Kbd;

use super::parts::looks::{foot_look, hint_look, inner_look, palette_look};

#[derive(Clone)]
struct Product {
    name: &'static str,
    kind: &'static str,
    price: &'static str,
    left: usize,
    note: &'static str,
    week: [u32; 7],
}

const PRODUCTS: [Product; 7] = [
    Product {
        name: "Rye loaf",
        kind: "Bread",
        price: "$6.40",
        left: 14,
        note: "Dark, dense, keeps for five days. Sliced on request.",
        week: [30, 42, 38, 51, 60, 72, 20],
    },
    Product {
        name: "Spelt loaf",
        kind: "Bread",
        price: "$7.20",
        left: 3,
        note: "Lighter than the rye, with toasted seeds on the crust.",
        week: [22, 18, 25, 24, 31, 40, 12],
    },
    Product {
        name: "Poppy roll",
        kind: "Rolls",
        price: "$1.10",
        left: 48,
        note: "Baked twice a day, at six and at noon.",
        week: [80, 76, 92, 88, 97, 99, 54],
    },
    Product {
        name: "Barley roll",
        kind: "Rolls",
        price: "$1.30",
        left: 0,
        note: "Sold out for today. The next batch leaves the oven at noon.",
        week: [40, 44, 39, 52, 58, 61, 30],
    },
    Product {
        name: "Plum cake",
        kind: "Cakes",
        price: "$24.00",
        left: 2,
        note: "Whole or by the slice, with late plums from Pinecrest.",
        week: [4, 6, 5, 8, 12, 16, 10],
    },
    Product {
        name: "Honey cake",
        kind: "Cakes",
        price: "$21.00",
        left: 5,
        note: "Six thin layers, best on the second day.",
        week: [3, 3, 4, 7, 9, 14, 8],
    },
    Product {
        name: "Almond biscuit",
        kind: "Biscuits",
        price: "$0.90",
        left: 120,
        note: "Dry and crisp, sold by weight in paper bags.",
        week: [50, 61, 55, 49, 70, 82, 41],
    },
];

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn preview_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .sm(|look| look.hairline_l().w_64().flex_shrink_0().border_t_0())
        .starting(|look| look.opacity(0.0))
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.7))
        .block()
        .w_full()
        .rounded_t_xs()
}

fn index_of(name: &str) -> usize {
    let mut products = PRODUCTS.iter();
    let found = products.position(|product| product.name.eq_ignore_ascii_case(name));
    found.unwrap_or(0)
}

fn bar_style_of(product: &Product, day: usize) -> Look {
    let highest = product.week.iter().copied().max().unwrap_or(1);
    let height = product.week[day] * 100 / highest.max(1);
    Look::new().h(relative(height as f32 / 100.0))
}

fn stock_text_of(left: usize) -> String {
    match left {
        0 => "Sold out".to_string(),
        left => format!("{left} left"),
    }
}

fn stock_variant_of(left: usize) -> BadgeVariant {
    match left {
        0 => BadgeVariant::Destructive,
        1..=3 => BadgeVariant::Warning,
        _ => BadgeVariant::Success,
    }
}

fn basket_text_of(basket: &[usize]) -> String {
    let Some(last) = basket.last() else {
        return "The basket is empty".to_string();
    };
    let count = count_of(basket.len(), "item", None);
    format!("{} added, {count} in the basket", PRODUCTS[*last].name)
}

pub struct CommandPalette04 {
    key: Key,
}

component!(CommandPalette04);
ndekoui_gpui::default_new!(CommandPalette04);

#[allow(dead_code)]
impl CommandPalette04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CommandPalette04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lit = use_signal(window, cx, || 0_usize);
        let basket = use_signal(window, cx, Vec::<usize>::new);
        let add = {
            let basket = basket.clone();
            move |index: usize| {
                if PRODUCTS[index].left > 0 {
                    basket.write().push(index);
                }
            }
        };
        div()
            .look(Look::new().w_full().max_w(rems(42.0)))
            .role(Role::Region)
            .aria_label("Products")
            .child(
                div().look(palette_look()).child(
                    CommandRoot::new()
                        .look(inner_look())
                        .label("Find a product")
                        .on_value_change({
                            let lit = lit.clone();
                            move |next: String| lit.set(index_of(&next))
                        })
                        .child(
                            CommandInput::new()
                                .placeholder("Find a product")
                                .aria_label("Find a product"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .sm(|look| look.h_80().flex_row()),
                                )
                                .child(
                                    CommandList::new()
                                        .look(
                                            Look::new()
                                                .max_h(rems(13.0))
                                                .min_w_0()
                                                .flex_1()
                                                .sm(|look| look.max_h_auto()),
                                        )
                                        .child(
                                            CommandEmpty::new().child("No product has that name"),
                                        )
                                        .children((0..PRODUCTS.len()).map(|index| {
                                            CommandItem::new()
                                                .key(index)
                                                .value(PRODUCTS[index].name)
                                                .disabled(PRODUCTS[index].left == 0)
                                                .on_select({
                                                    let add = add.clone();
                                                    let index = index.clone();
                                                    move |_: String| add(index)
                                                })
                                                .child(
                                                    div()
                                                        .look(Look::new().flex_1().truncate())
                                                        .child(PRODUCTS[index].name),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(PRODUCTS[index].kind),
                                                )
                                        })),
                                )
                                .children([*lit.read()].into_iter().map(|index| {
                                    div()
                                        .id(index)
                                        .look(preview_look())
                                        .role(Role::Complementary)
                                        .aria_label("Preview")
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_start()
                                                        .justify_between()
                                                        .gap_2(),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().flex_col())
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        ),
                                                                )
                                                                .child(PRODUCTS[index].name),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0))
                                                                        .tabular(),
                                                                )
                                                                .child(PRODUCTS[index].price),
                                                        ),
                                                )
                                                .child(
                                                    Badge::new()
                                                        .variant(stock_variant_of(
                                                            PRODUCTS[index].left,
                                                        ))
                                                        .child(stock_text_of(PRODUCTS[index].left)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_size(px(13.0)),
                                                )
                                                .child(PRODUCTS[index].note),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .mt_auto()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_1p5(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child("Sold last week"),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .h_16()
                                                                .items_end()
                                                                .gap_1(),
                                                        )
                                                        .children((0..DAYS.len()).map(|day| {
                                                            div()
                                                                .id(day)
                                                                .look(
                                                                    Look::new()
                                                                        .flex()
                                                                        .h_full()
                                                                        .flex_1()
                                                                        .items_end(),
                                                                )
                                                                .role(Role::Image)
                                                                .aria_label(format!(
                                                                    "{}: {}",
                                                                    DAYS[day],
                                                                    PRODUCTS[index].week[day]
                                                                ))
                                                                .child(div().look(cn([
                                                                    bar_look(),
                                                                    bar_style_of(
                                                                        &PRODUCTS[index],
                                                                        day,
                                                                    ),
                                                                ])))
                                                        })),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .flex()
                                                                .gap_1()
                                                                .text_size(px(10.0)),
                                                        )
                                                        .data("aria-hidden", true)
                                                        .children(DAYS.into_iter().map(|day| {
                                                            div()
                                                                .id(day)
                                                                .look(
                                                                    Look::new()
                                                                        .flex_1()
                                                                        .text_center(),
                                                                )
                                                                .child(day)
                                                        })),
                                                ),
                                        )
                                })),
                        )
                        .child(
                            div()
                                .look(foot_look())
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .role(Role::Status)
                                        .child(basket_text_of(&basket.read())),
                                )
                                .child(
                                    div()
                                        .look(hint_look())
                                        .child(Kbd::new().child("Enter"))
                                        .child("add to the basket"),
                                ),
                        ),
                ),
            )
    }
}
