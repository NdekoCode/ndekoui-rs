use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::data::ORIGINS;
use super::format::{COUNT_FORMAT, percent_of};
use super::period_data::PeriodData;

fn segment_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .px(px(1.0))
        .transition(Moves::SIZE, 500, Curve::OutStrong)
}

struct Segment {
    place: Look,
    color: Look,
}

fn segments_of(leads: &[f64], total: f64) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut used = 0.0;
    for (origin, count) in ORIGINS.iter().zip(leads) {
        let share = count / total;
        let start = used;
        used += share;
        let place = segment_look()
            .left(relative(start as f32))
            .w(relative(share as f32));
        let color = dot_style_of(origin.series);
        segments.push(Segment { place, color });
    }
    segments
}

fn dot_style_of(series: SeriesSlot) -> Look {
    let color = series_color_of(series);
    Look::new().bg(color)
}

fn percents_of(leads: &[f64], total: f64) -> Vec<f64> {
    let mut percents = Vec::new();
    for count in leads {
        let share = count / total;
        percents.push(percent_of(share));
    }
    percents
}

pub struct LeadSplit {
    key: Key,
    data: &'static PeriodData,
}

component!(LeadSplit);

#[allow(dead_code)]
impl LeadSplit {
    #[track_caller]
    pub fn new(data: &'static PeriodData) -> Self {
        Self {
            key: Key::here(),
            data,
        }
    }
}

impl RenderOnce for LeadSplit {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { data, .. } = self;

        let segments = segments_of(&data.leads, data.total_leads);
        let percents = percents_of(&data.leads, data.total_leads);
        ChartCard::new()
            .title("Leads by origin")
            .section("leads")
            .description(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Where each lead came from")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1p5())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(data.total_leads)
                                    .format(COUNT_FORMAT),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("leads"),
                            ),
                    )
                    .child(
                        Swap::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .swap_key(data.leads_change.clone())
                            .content({
                                let data = data.clone();
                                move || data.leads_change.clone()
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .relative()
                            .h_3()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .children(segments.into_iter().enumerate().map(|(index, segment)| {
                        let fill = Look::new().size_full().rounded(px(6.0));
                        div()
                            .id(index)
                            .look(segment.place)
                            .child(div().look(cn([fill, segment.color])))
                    })),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_x_6().gap_y_2().at_container_named(
                        "card",
                        px(448.0),
                        |look| look.grid_cols(2),
                    ))
                    .role(Role::List)
                    .aria_label("Leads by origin")
                    .children(ORIGINS.iter().enumerate().map(|(index, origin)| {
                        div()
                            .id(origin.name)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().size_2().flex_shrink_0().rounded_full(),
                                        dot_style_of(origin.series),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .flex_1()
                                            .truncate(),
                                    )
                                    .child(origin.name),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .value(data.leads[index])
                                    .format(COUNT_FORMAT),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_10()
                                            .justify_end()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .value(percents[index])
                                    .format(COUNT_FORMAT)
                                    .suffix("%"),
                            )
                    })),
            )
    }
}
