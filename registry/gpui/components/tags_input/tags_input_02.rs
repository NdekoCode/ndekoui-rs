use gpui::Role;
use ndekoui_gpui::icons::RestaurantIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::tags_input::TagsInput;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_col()
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1()
}

fn list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .min_h_72()
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

pub struct TagsInput02 {
    key: Key,
}

component!(TagsInput02);
ndekoui_gpui::default_new!(TagsInput02);

#[allow(dead_code)]
impl TagsInput02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TagsInput02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let have = use_signal(window, cx, first_have);
        let dishes = matches_of(&have.read());
        let is_empty = dishes.is_empty();
        let found = count_of(dishes.len(), "dish", Some("dishes"));
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Cook with what you have")
            .child(
                div().look(Look::new().p_3()).child(
                    TagsInput::new()
                        .label("What is in the kitchen")
                        .placeholder("Add an ingredient")
                        .value(have())
                        .suggestions(pantry())
                        .on_value_change({
                            let have = have.clone();
                            move |next: Vec<String>| have.set(next)
                        }),
                ),
            )
            .child(
                div()
                    .look(list_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_2()
                                    .py_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{found} you can start")),
                    )
                    .when(is_empty, |parent| {
                        parent.child(
                            EmptyState::new()
                                .title("No dish uses these")
                                .description("Try onion, eggs or lemon.")
                                .icon(RestaurantIcon::new().into_any_element())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .on_click({
                                            let have = have.clone();
                                            move |_| have.set(first_have())
                                        })
                                        .child("Start from the basics"),
                                ),
                        )
                    })
                    .child(div().look(Look::new()).role(Role::List).children(
                        dishes.into_iter().map(|dish| {
                            div()
                                .id(dish.name)
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .px_2()
                                        .py_2()
                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(dish.name),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(buy_text_of(&missing_of(
                                                    dish,
                                                    &have.read(),
                                                ))),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(format!("{} min", dish.minutes)),
                                )
                                .child(
                                    Badge::new()
                                        .variant(tone_of(&missing_of(dish, &have.read())))
                                        .child(missing_label_of(&missing_of(dish, &have.read()))),
                                )
                        }),
                    )),
            )
    }
}
