use ndekoui_gpui::html;
use ndekoui_gpui::icons::GitBranchIcon;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::format_tokens;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;

use super::data::{MODEL, REPOSITORY};

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

pub struct StatusFooter {
    key: Key,
    tokens: f64,
    cost_usd: f64,
}

component!(StatusFooter);
ndekoui_gpui::default_new!(StatusFooter);

#[allow(dead_code)]
impl StatusFooter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tokens: 0.0,
            cost_usd: 0.0,
        }
    }

    pub fn tokens(mut self, tokens: f64) -> Self {
        self.tokens = tokens;
        self
    }

    pub fn cost_usd(mut self, cost_usd: f64) -> Self {
        self.cost_usd = cost_usd;
        self
    }
}

impl RenderOnce for StatusFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tokens, cost_usd, ..
        } = self;

        let tokens_text = format_tokens(tokens);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_1()
                    .px_4()
                    .py_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                    .child(GitBranchIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                    .child(div().look(Look::new().sr_only()).child("Branch"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .truncate()
                                    .font_family(MONO),
                            )
                            .child(REPOSITORY.branch),
                    ),
            )
            .child(
                html::inline()
                    .look(Look::new().tabular())
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground))
                            .child(tokens_text),
                    )
                    .child(" tokens"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .child(div().look(Look::new().sr_only()).child("Cost of this run"))
                    .child(
                        MotionNumber::new()
                            .look(Look::new().text_color(theme().foreground))
                            .value(cost_usd)
                            .format(COST_FORMAT),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_1p5())
                    .child(BrandTile::new().brand(MODEL.brand))
                    .child(
                        div()
                            .look(Look::new().sr_only().at_container(px(384.0), |look| {
                                look.relative()
                                    .w_auto()
                                    .h_auto()
                                    .overflow_visible()
                                    .visible()
                            }))
                            .child(MODEL.name),
                    ),
            )
    }
}
