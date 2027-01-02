use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::core::motion_number::MotionNumber;

use super::data::{BUDGET_USD, TILES};
use super::tile::Tile;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

pub struct CostTile {
    key: Key,
    cost: f64,
}

component!(CostTile);
ndekoui_gpui::default_new!(CostTile);

#[allow(dead_code)]
impl CostTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            cost: 0.0,
        }
    }

    pub fn cost(mut self, cost: f64) -> Self {
        self.cost = cost;
        self
    }
}

impl RenderOnce for CostTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { cost, .. } = self;

        let share = (cost / BUDGET_USD).min(f64::from(1));
        let bar_style = Look::new().scale_x(share as f32);
        let budget = "0.25";
        let copy = &TILES.cost;
        let aria_valuenow = number_text((share * f64::from(100) + 0.5).floor());
        Tile::new(copy)
            .stage_look_name(Look::new().gap_4())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Spent this run"),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_size(rems(2.25))
                                    .line_height(rems(2.5))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(cost)
                            .prefix("$")
                            .format(MONEY),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .h_1p5()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .role(Role::ProgressIndicator)
                            .aria_label("Share of the budget spent")
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value(100f64)
                            .aria_numeric_value(html::number(&aria_valuenow))
                            .child(
                                div().look(cn([
                                    bar_style,
                                    Look::new()
                                        .bg(theme().primary)
                                        .h_full()
                                        .w_full()
                                        .origin(0.0, 0.5)
                                        .rounded_full()
                                        .transition(Moves::MOVE, 500, Curve::OutStrong)
                                        .motion_reduce(|look| look.no_transition()),
                                ])),
                            ),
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
                            .child(format!("Budget ${budget}")),
                    ),
            )
    }
}
