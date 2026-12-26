use dioxus::prelude::*;
use ndekoui_dioxus::icons::RestaurantIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::tags_input::TagsInput;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-1 rounded-2xl p-1";

const LIST: &str =
    "bg-card hairline-ring ring-border min-h-72 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Dish {
    name: &'static str,
    minutes: u32,
    needs: &'static [&'static str],
}

const DISHES: [Dish; 6] = [
    Dish {
        name: "Tomato and white bean stew",
        minutes: 35,
        needs: &["tomato", "white beans", "onion", "garlic"],
    },
    Dish {
        name: "Leek omelette",
        minutes: 15,
        needs: &["eggs", "leek", "butter"],
    },
    Dish {
        name: "Lemon rice with peas",
        minutes: 25,
        needs: &["rice", "lemon", "peas", "onion"],
    },
    Dish {
        name: "Garlic mushrooms on toast",
        minutes: 12,
        needs: &["mushrooms", "garlic", "bread", "butter"],
    },
    Dish {
        name: "Chickpea salad",
        minutes: 10,
        needs: &["chickpeas", "lemon", "tomato", "onion"],
    },
    Dish {
        name: "Onion tart",
        minutes: 55,
        needs: &["onion", "eggs", "flour", "butter"],
    },
];

const FIRST_HAVE: [&str; 3] = ["Onion", "Garlic", "Tomato"];

fn first_have() -> Vec<String> {
    let have = FIRST_HAVE.map(str::to_string);
    have.to_vec()
}

fn pantry() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for need in DISHES.iter().flat_map(|dish| dish.needs) {
        let name = need.to_string();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn has(have: &[String], need: &str) -> bool {
    have.iter().any(|name| name.eq_ignore_ascii_case(need))
}

fn missing_of(dish: Dish, have: &[String]) -> Vec<&'static str> {
    let missing = dish.needs.iter().filter(|need| !has(have, need));
    missing.copied().collect()
}

fn matches_of(have: &[String]) -> Vec<Dish> {
    let mut dishes = DISHES.to_vec();
    dishes.retain(|dish| missing_of(*dish, have).len() < dish.needs.len());
    dishes.sort_by_key(|dish| missing_of(*dish, have).len());
    dishes
}

fn buy_text_of(missing: &[&str]) -> String {
    if missing.is_empty() {
        return "You have everything".to_string();
    }
    format!("Buy {}", missing.join(", "))
}

fn tone_of(missing: &[&str]) -> BadgeVariant {
    if missing.is_empty() {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn missing_label_of(missing: &[&str]) -> String {
    match missing.len() {
        0 => "Ready".to_string(),
        count => format!("{count} missing"),
    }
}

#[component]
pub fn TagsInput02() -> Element {
    let mut have = use_signal(first_have);
    let dishes = matches_of(&have.read());
    let is_empty = dishes.is_empty();
    let found = count_of(dishes.len(), "dish", Some("dishes"));
    rsx! {
        section { aria_label: "Cook with what you have", class: FRAME,
            div { class: "p-3",
                TagsInput {
                    label: "What is in the kitchen",
                    placeholder: "Add an ingredient",
                    value: have(),
                    suggestions: pantry(),
                    on_value_change: move |next: Vec<String>| have.set(next),
                }
            }
            div { class: LIST,
                p { "aria-live": "polite", class: "text-muted-foreground px-2 py-1 text-xs tabular-nums", "{found} you can start" }
                if is_empty {
                    EmptyState {
                        title: "No dish uses these",
                        description: "Try onion, eggs or lemon.",
                        icon: rsx! {
                            RestaurantIcon {}
                        },
                        Button { variant: ButtonVariant::Outline, onclick: move |_| have.set(first_have()),
                            "Start from the basics"
                        }
                    }
                }
                ul {
                    for dish in dishes {
                        li {
                            key: "{dish.name}",
                            class: "flex items-center gap-3 px-2 py-2 transition-opacity duration-200 starting:opacity-0",
                            div { class: "min-w-0 flex-1",
                                p { class: "truncate text-[13px] font-medium", "{dish.name}" }
                                p { class: "text-muted-foreground truncate text-xs", "{buy_text_of(&missing_of(dish, &have.read()))}" }
                            }
                            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{dish.minutes} min" }
                            Badge { variant: tone_of(&missing_of(dish, &have.read())),
                                "{missing_label_of(&missing_of(dish, &have.read()))}"
                            }
                        }
                    }
                }
            }
        }
    }
}
