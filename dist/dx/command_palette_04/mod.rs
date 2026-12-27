use dioxus::prelude::*;
use ndekoui_dioxus::command::CommandRoot;

use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::command::{CommandEmpty, CommandInput, CommandItem, CommandList};
use crate::components::kbd::Kbd;

use self::parts::looks::{FOOT, HINT, INNER, PALETTE};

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

const PREVIEW: &str = "hairline-t border-border flex flex-col gap-3 p-4 transition-opacity duration-150 starting:opacity-0 sm:hairline-l sm:w-64 sm:shrink-0 sm:border-t-0";

const BAR: &str = "bg-primary/70 block w-full rounded-t-xs";

fn index_of(name: &str) -> usize {
    let mut products = PRODUCTS.iter();
    let found = products.position(|product| product.name.eq_ignore_ascii_case(name));
    found.unwrap_or(0)
}

fn bar_style_of(product: &Product, day: usize) -> String {
    let highest = product.week.iter().copied().max().unwrap_or(1);
    let height = product.week[day] * 100 / highest.max(1);
    format!("height:{height}%")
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

#[component]
pub fn CommandPalette04() -> Element {
    let mut lit = use_signal(|| 0_usize);
    let mut basket = use_signal(Vec::<usize>::new);
    let mut add = move |index: usize| {
        if PRODUCTS[index].left > 0 {
            basket.write().push(index);
        }
    };
    rsx! {
        section { aria_label: "Products", class: "w-full max-w-2xl",
            div { class: PALETTE,
                CommandRoot {
                    label: "Find a product",
                    class: INNER,
                    on_value_change: move |next: String| lit.set(index_of(&next)),
                    CommandInput { placeholder: "Find a product", aria_label: "Find a product" }
                    div { class: "flex flex-col sm:h-80 sm:flex-row",
                        CommandList { class: "max-h-52 min-w-0 flex-1 sm:max-h-none",
                            CommandEmpty { "No product has that name" }
                            for index in 0..PRODUCTS.len() {
                                CommandItem {
                                    key: "{index}",
                                    value: PRODUCTS[index].name,
                                    disabled: PRODUCTS[index].left == 0,
                                    on_select: move |_: String| add(index),
                                    span { class: "flex-1 truncate", {PRODUCTS[index].name} }
                                    span { class: "text-muted-foreground text-xs",
                                        {PRODUCTS[index].kind}
                                    }
                                }
                            }
                        }
                        for index in [*lit.read()] {
                            aside { key: "{index}", aria_label: "Preview", class: PREVIEW,
                                div { class: "flex items-start justify-between gap-2",
                                    div { class: "flex flex-col",
                                        h3 { class: "text-sm font-medium", {PRODUCTS[index].name} }
                                        p { class: "text-muted-foreground text-xs tabular-nums",
                                            {PRODUCTS[index].price}
                                        }
                                    }
                                    Badge { variant: stock_variant_of(PRODUCTS[index].left),
                                        {stock_text_of(PRODUCTS[index].left)}
                                    }
                                }
                                p { class: "text-muted-foreground text-[13px] text-pretty",
                                    {PRODUCTS[index].note}
                                }
                                div { class: "mt-auto flex flex-col gap-1.5",
                                    p { class: "text-xs font-medium", "Sold last week" }
                                    div { class: "flex h-16 items-end gap-1",
                                        for day in 0..DAYS.len() {
                                            div {
                                                key: "{day}",
                                                class: "flex h-full flex-1 items-end",
                                                role: "img",
                                                aria_label: format!("{}: {}", DAYS[day], PRODUCTS[index].week[day]),
                                                span {
                                                    class: BAR,
                                                    style: bar_style_of(&PRODUCTS[index], day),
                                                }
                                            }
                                        }
                                    }
                                    div {
                                        aria_hidden: "true",
                                        class: "text-muted-foreground flex gap-1 text-[10px]",
                                        for day in DAYS {
                                            span { key: "{day}", class: "flex-1 text-center",
                                                {day}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: FOOT,
                        p { role: "status", class: "min-w-0 flex-1 truncate",
                            {basket_text_of(&basket.read())}
                        }
                        span { class: HINT,
                            Kbd { "Enter" }
                            "add to the basket"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
