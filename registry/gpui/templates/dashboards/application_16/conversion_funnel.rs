use gpui::Role;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

use super::chart_card::ChartCard;
use super::data::STAGES;
use super::format::{COUNT_FORMAT, percent_of};
use super::period_data::PeriodData;

const MIN_SHARE: f64 = 0.16;

const PRECISE_PERCENT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const BAR_FILL: [fn() -> Look; 4] = [
    || Look::new().bg(theme().primary.opacity(0.9)),
    || Look::new().bg(theme().primary.opacity(0.72)),
    || Look::new().bg(theme().primary.opacity(0.54)),
    || Look::new().bg(theme().success.opacity(0.8)),
];

fn bar_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .rounded(px(6.0))
        .transition(Moves::SIZE, 500, Curve::OutStrong)
}

fn rate_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hidden()
        .w_9()
        .justify_end()
        .text_xs()
        .line_height(rems(1.0))
        .at_container_named("card", px(384.0), |look| look.flex())
}

fn width_share_of(count: f64, first: f64) -> f64 {
    if first == 0.0 {
        return MIN_SHARE;
    }
    let ratio = count / first;
    let share = ratio.sqrt();
    share.max(MIN_SHARE)
}

fn bar_style_of(share: f64) -> Look {
    let side = (1.0 - share) / 2.0;
    Look::new()
        .left(relative(side as f32))
        .w(relative(share as f32))
}

fn move_on_of(count: f64, before: f64) -> f64 {
    if before == 0.0 {
        return 0.0;
    }
    let share = count / before;
    percent_of(share)
}

fn invisible_if(is_hidden: bool) -> Look {
    if is_hidden {
        return Look::new().invisible();
    }
    Look::new()
}

#[derive(Clone)]
struct StageRow {
    label: &'static str,
    count: f64,
    bar_look: Look,
    bar_style: Look,
    move_on: f64,
    rate_look: Look,
}

fn stage_rows_of(funnel: &[f64]) -> Vec<StageRow> {
    let first = funnel[0];
    let mut rows = Vec::new();
    for (index, stage) in STAGES.iter().enumerate() {
        let count = funnel[index];
        let before_index = index.checked_sub(1);
        let before = before_index.map_or(0.0, |before_index| funnel[before_index]);
        let share = width_share_of(count, first);
        let has_rate = index > 0;
        let rate_hiding = invisible_if(!has_rate);
        rows.push(StageRow {
            label: stage.label,
            count,
            bar_look: cn([bar_look(), (BAR_FILL[index])()]),
            bar_style: bar_style_of(share),
            move_on: move_on_of(count, before),
            rate_look: cn([rate_look(), rate_hiding]),
        });
    }
    rows
}

pub struct ConversionFunnel {
    key: Key,
    data: &'static PeriodData,
}

component!(ConversionFunnel);

#[allow(dead_code)]
impl ConversionFunnel {
    #[track_caller]
    pub fn new(data: &'static PeriodData) -> Self {
        Self {
            key: Key::here(),
            data,
        }
    }
}

impl RenderOnce for ConversionFunnel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { data, .. } = self;

        let first = data.funnel[0];
        let last_index = data.funnel.len() - 1;
        let last = data.funnel[last_index];
        let overall = last / first * 100.0;
        let rows = stage_rows_of(&data.funnel);
        ChartCard::new()
            .title("Conversion funnel")
            .section("funnel")
            .description(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("From lead to customer")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::List)
                    .aria_label("Conversion funnel")
                    .children(rows.into_iter().map(|row| {
                        div()
                            .id(row.label)
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_columns(&[Track::Rem(6.5), Track::Fr(1.0), Track::Auto])
                                    .items_center()
                                    .gap_x_3(),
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
                                    .child(row.label),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative().h_7())
                                    .data("aria-hidden", true)
                                    .child(
                                        div().look(cn([
                                            row.bar_look.clone(),
                                            row.bar_style.clone(),
                                        ])),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline().justify_end().gap_2())
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .w(rems(3.5))
                                                    .justify_end()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .value(row.count)
                                            .format(COUNT_FORMAT),
                                    )
                                    .child(
                                        div()
                                            .look(row.rate_look.clone())
                                            .child(
                                                MotionNumber::new()
                                                    .value(row.move_on)
                                                    .format(COUNT_FORMAT)
                                                    .suffix("%"),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().sr_only())
                                                    .child(" of the stage before"),
                                            ),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_baseline()
                            .gap_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().look(Look::new()).child("Overall"))
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .value(overall)
                            .format(PRECISE_PERCENT)
                            .suffix("%"),
                    )
                    .child(div().look(Look::new()).child("of leads become customers")),
            )
    }
}
