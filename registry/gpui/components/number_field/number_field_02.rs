use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::number_field::NumberField;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w_96()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn row_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .h_9()
        .items_center()
        .gap_3()
        .text_size(px(13.0))
        .transition(Moves::OPACITY, 150, Curve::Default)
        .has_data("checked", |look| look.opacity(0.5))
}

const FIRST_LOAVES: f64 = 2.0;

const GRAMS_PER_LOAF: f64 = 820.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ingredient {
    name: &'static str,
    amount: f64,
    unit: &'static str,
}

const INGREDIENTS: [Ingredient; 5] = [
    Ingredient {
        name: "Strong white flour",
        amount: 450.0,
        unit: "g",
    },
    Ingredient {
        name: "Rye flour",
        amount: 50.0,
        unit: "g",
    },
    Ingredient {
        name: "Water at 28 degrees",
        amount: 350.0,
        unit: "ml",
    },
    Ingredient {
        name: "Sourdough starter",
        amount: 100.0,
        unit: "g",
    },
    Ingredient {
        name: "Sea salt",
        amount: 9.5,
        unit: "g",
    },
];

fn amount_text_of(ingredient: Ingredient, loaves: f64) -> String {
    let amount = ingredient.amount * loaves;
    let unit = ingredient.unit;
    if amount >= 1000.0 {
        return large_amount_of(amount, unit);
    }
    let rounded = (amount * 2.0).round() / 2.0;
    format!("{rounded} {unit}")
}

fn large_amount_of(amount: f64, unit: &str) -> String {
    let thousands = amount / 1000.0;
    match unit {
        "ml" => format!("{thousands:.2} l"),
        _ => format!("{thousands:.2} kg"),
    }
}

fn oven_text_of(loaves: f64) -> String {
    let rounds = (loaves / 4.0).ceil();
    let kilos = loaves * GRAMS_PER_LOAF / 1000.0;
    if rounds <= 1.0 {
        return format!("{kilos:.1} kg of bread, all in one oven round.");
    }
    format!("{kilos:.1} kg of bread, {rounds} oven rounds of four loaves.")
}

pub struct NumberField02 {
    key: Key,
}

component!(NumberField02);
ndekoui_gpui::default_new!(NumberField02);

#[allow(dead_code)]
impl NumberField02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NumberField02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let loaves = use_signal(window, cx, || Some(FIRST_LOAVES));
        let weighed = use_signal(window, cx, Vec::<&'static str>::new);
        let count = loaves().unwrap_or(1.0);
        let is_ready = weighed.read().len() == INGREDIENTS.len();
        let change = {
            let weighed = weighed.clone();
            move |next: Option<f64>| {
                loaves.set(next);
                weighed.set(Vec::new());
            }
        };
        let check = {
            let weighed = weighed.clone();
            move |name: &'static str, is_checked: bool| {
                let mut listed = weighed.write();
                listed.retain(|listed| *listed != name);
                if is_checked {
                    listed.push(name);
                }
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Recipe")
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_4())
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Country loaf"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Ferment 5 hours, bake 45 minutes"),
                            ),
                    )
                    .child(
                        NumberField::new()
                            .look(Look::new().w(rems(7.0)).flex_shrink_0())
                            .label("Loaves")
                            .value(count)
                            .min(1.0)
                            .max(24.0)
                            .on_value_change(move |next: Option<f64>| change(next)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(INGREDIENTS.into_iter().map(|ingredient| {
                        div().id(ingredient.name).child(
                            html::label()
                                .look(row_look())
                                .child(
                                    Checkbox::new()
                                        .checked(weighed.read().contains(&ingredient.name))
                                        .on_checked_change({
                                            let check = check.clone();
                                            let ingredient = ingredient.clone();
                                            move |next: bool| check(ingredient.name, next)
                                        }),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .child(ingredient.name),
                                )
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                                        .child(amount_text_of(ingredient, count)),
                                ),
                        )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .map(|parent| {
                                if is_ready {
                                    return parent.child("Everything is weighed, start mixing.");
                                }
                                parent.child(oven_text_of(count))
                            }),
                    )
                    .when(is_ready, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| weighed.set(Vec::new()))
                                .child("Weigh again"),
                        )
                    }),
            )
    }
}
