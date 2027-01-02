use std::f64::consts::PI;

use gpui::Role;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_COUNT, AGENT_ORDER, AgentId, BUDGET_LABEL, BUDGET_USD, agent_of};
use super::session::total_spend_of;

const CENTS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const VIEW: f64 = 36.0;

const CENTRE: f64 = VIEW / 2.0;

const RADIUS: f64 = 15.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RADIUS;

const VIEW_BOX: &str = "0 0 36 36";

fn share_of(amount: f64) -> f64 {
    let share = amount / BUDGET_USD;
    share.min(1.0)
}

fn empty_length_of(share: f64) -> f64 {
    CIRCUMFERENCE * (1.0 - share)
}

fn percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

fn bar_style_of(color: Hsla, share: f64) -> Look {
    Look::new().bg(color).scale_x(share as f32)
}

struct UsageRing {
    key: Key,
    share: f64,
}

component!(UsageRing);

impl UsageRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }
}

impl RenderOnce for UsageRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { share, .. } = self;

        let percent = percent_of(share);
        let empty_length = empty_length_of(share);
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .size_24()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center(),
            )
            .child(
                paint::vector_in(VIEW_BOX)
                    .look(Look::new().absolute().inset_0().size_full().rotate(-90.0))
                    .data("aria-hidden", true)
                    .shape(
                        paint::circle(CENTRE as f32, CENTRE as f32, RADIUS as f32)
                            .look(cn([
                                Look::new().stroke_width(px(3.0)),
                                Look::new().stroke(theme().foreground.opacity(0.1)),
                            ]))
                            .attribute("fill", "none"),
                    )
                    .shape(
                        paint::circle(CENTRE as f32, CENTRE as f32, RADIUS as f32)
                            .look(cn([
                                Look::new().stroke_width(px(3.0)),
                                Look::new().stroke(theme().primary).transition(
                                    Moves::SIZE,
                                    500,
                                    Curve::OutStrong,
                                ),
                            ]))
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-dasharray", CIRCUMFERENCE)
                            .attribute("stroke-dashoffset", empty_length),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .text_xl()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(MotionNumber::new().value(percent))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child("%"),
                    ),
            )
    }
}

struct AgentSpend {
    key: Key,
    agent_id: AgentId,
    amount: f64,
}

component!(AgentSpend);

impl AgentSpend {
    #[track_caller]
    pub fn new(agent_id: AgentId) -> Self {
        Self {
            key: Key::here(),
            agent_id,
            amount: 0.0,
        }
    }

    pub fn amount(mut self, amount: f64) -> Self {
        self.amount = amount;
        self
    }
}

impl RenderOnce for AgentSpend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent_id, amount, ..
        } = self;

        let agent = agent_of(agent_id);
        let color = series_color_of(agent.series);
        let share = share_of(amount);
        let bar_style = bar_style_of(color, share);
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        MeshTile::new()
                            .seed(agent.name)
                            .color(color)
                            .size(MeshTileSize::Sm),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(agent.name),
                    )
                    .child(
                        MotionNumber::new()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .value(amount)
                            .format(CENTS),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .block()
                            .h_1()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .child(
                        div().look(cn([
                            bar_style,
                            Look::new()
                                .block()
                                .h_full()
                                .origin(0.0, 0.5)
                                .rounded_full()
                                .transition(Moves::MOVE, 500, Curve::OutStrong),
                        ])),
                    ),
            )
    }
}

pub struct UsageCard {
    key: Key,
    spend: [f64; AGENT_COUNT],
}

component!(UsageCard);

#[allow(dead_code)]
impl UsageCard {
    #[track_caller]
    pub fn new(spend: [f64; AGENT_COUNT]) -> Self {
        Self {
            key: Key::here(),
            spend,
        }
    }
}

impl RenderOnce for UsageCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { spend, .. } = self;

        let total = total_spend_of(&spend);
        let share = share_of(total);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_5()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Usage this month"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(UsageRing::new().share(share))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Spent so far"),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(total)
                                    .format(CENTS),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("of {BUDGET_LABEL} budget")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3p5())
                    .role(Role::List)
                    .aria_label("Spend by agent")
                    .children(AGENT_ORDER.into_iter().map(|agent_id| {
                        AgentSpend::new(agent_id)
                            .key(agent_id.index())
                            .amount(spend[agent_id.index()])
                    })),
            )
    }
}
