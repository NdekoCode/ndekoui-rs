use gpui::Role;
use ndekoui_gpui::icons::TriangleAlertIcon;
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{RunSnapshot, SeriesSlot, format_cost, series_color_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::mesh_tile::MeshTileSize;

use super::agent_parts::{AgentTile, CostFigure};
use super::data::{ALERT_SHARE, BUDGET_USD};
use super::panel::Panel;

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Percent,
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn slice_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 500, Curve::OutStrong)
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .items_center()
        .gap_2p5()
        .text_size(px(13.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn percent_of(share: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &PERCENT);
    let Ok(format) = format else {
        let percent = share * 100.0;
        let whole = percent.round();
        return format!("{whole}%");
    };
    format.format(share)
}

fn share_of(usd: f64) -> f64 {
    let share = usd / BUDGET_USD;
    share.min(1.0)
}

fn slice_text_of(series: SeriesSlot, start: f64, share: f64) -> Look {
    let color = series_color_of(series);
    let offset = start * 100.0;
    Look::new()
        .bg(color)
        .translate_x(relative(offset as f32 / 100.0))
        .scale_x(share as f32)
}

fn slice_style_of(run: &RunSnapshot, id: &str) -> Look {
    let mut start = 0.0;
    for agent in &run.agents {
        let cost = agent.cost_usd.unwrap_or(0.0);
        let share = share_of(cost);
        if agent.id == id {
            return slice_text_of(agent.series, start, share);
        }
        start += share;
    }
    Look::new()
}

fn is_dimmed_by(focus: Option<&str>, id: &str) -> bool {
    let Some(focus) = focus else {
        return false;
    };
    focus != id
}

fn dim_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

fn left_of(total: f64) -> f64 {
    let left = BUDGET_USD - total;
    left.max(0.0)
}

fn row_look_of(focus: Option<&str>, id: &str) -> Look {
    let is_dimmed = is_dimmed_by(focus, id);
    cn([row_look(), dim_of(is_dimmed)])
}

pub struct Budget {
    key: Key,
    run: RunSnapshot,
    focus_agent_id: Option<String>,
    look: Look,
}

component!(Budget);

#[allow(dead_code)]
impl Budget {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            focus_agent_id: None,
            look: Look::new(),
        }
    }

    pub fn focus_agent_id(mut self, focus_agent_id: Option<String>) -> Self {
        self.focus_agent_id = focus_agent_id;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Budget {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            focus_agent_id,
            look,
            ..
        } = self;

        let total = run.usage.cost_usd;
        let share = share_of(total);
        let is_over = share >= ALERT_SHARE;
        let spent = percent_of(share);
        let left = format_cost(left_of(total));
        let alert = percent_of(ALERT_SHARE);
        let budget = format_cost(BUDGET_USD);
        let marker_left = ALERT_SHARE * 100.0;
        let focus = focus_agent_id.as_deref();

        Panel::new()
            .look(look)
            .panel("budget")
            .title("Budget")
            .meta(
                Badge::new()
                    .variant(BadgeVariant::Secondary)
                    .child("Illustrative")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_2())
                    .child(
                        CostFigure::new()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .usd(total),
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
                            .child(format!("of {budget}")),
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
                                    .relative()
                                    .h_2()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .role(Role::Image)
                            .aria_label(format!("{spent} of the budget spent"))
                            .children(run.agents.iter().map(|agent| {
                                div()
                                    .id(agent.id.clone())
                                    .look(cn([slice_style_of(&run, &agent.id), slice_look()]))
                            }))
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().left(relative(marker_left as f32 / 100.0)),
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.4))
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .w_px(),
                                    ]))
                                    .data("aria-hidden", true),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child(format!("{spent} spent")))
                            .child(div().child(format!("Alert at {alert}"))),
                    ),
            )
            .child(
                Fold::new().open(is_over).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().warning.opacity(0.1))
                                .text_color(theme().warning_foreground)
                                .flex()
                                .items_start()
                                .gap_2()
                                .rounded(theme().radius_lg)
                                .p_2p5()
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .child(
                            TriangleAlertIcon::new()
                                .look(Look::new().mt_0p5().size_3p5().flex_shrink_0()),
                        )
                        .child(format!(
                            "Past 80% of the budget. {left} is left for this run."
                        )),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .aria_label("Spend by agent")
                    .children(run.agents.iter().map(|agent| {
                        div()
                            .id(agent.id.clone())
                            .look(row_look_of(focus, &agent.id))
                            .child(
                                AgentTile::new(agent.series)
                                    .name(agent.name.clone())
                                    .size(MeshTileSize::Sm),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(agent.name.clone()),
                            )
                            .child(
                                CostFigure::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .usd(agent.cost_usd.unwrap_or(0.0)),
                            )
                    })),
            )
    }
}
