use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::core::motion_number::MotionNumber;

use super::chart_card::ChartCard;
use super::data::GOALS;
use super::format::{COUNT_FORMAT, format_count};
use super::period_data::{GoalResult, PeriodData};

const TICK_COUNT: usize = 28;

const TICK_WAVE_MS: usize = 14;

fn tick_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .rounded(px(2.0))
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn filled_of(share: f64) -> usize {
    let capped = share.min(1.0);
    let ticks = capped * TICK_COUNT as f64;
    let rounded = ticks.round();
    rounded as usize
}

fn tick_tone_of(is_filled: bool, is_reached: bool) -> Look {
    if !is_filled {
        return Look::new().bg(theme().foreground.opacity(0.08));
    }
    if is_reached {
        return Look::new().bg(theme().success);
    }
    Look::new().bg(theme().primary)
}

fn tick_look_of(tick: usize, filled: usize, is_reached: bool) -> Look {
    let is_filled = tick < filled;
    let tone = tick_tone_of(is_filled, is_reached);
    cn([tick_look(), tone])
}

fn tick_style_of(tick: usize) -> Look {
    let delay = tick * TICK_WAVE_MS;
    Look::new().transition_delay(delay as u64)
}

fn whole_percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

struct TickMeter {
    key: Key,
    label: &'static str,
    noun: &'static str,
    result: GoalResult,
}

component!(TickMeter);

impl TickMeter {
    #[track_caller]
    pub fn new(result: GoalResult) -> Self {
        Self {
            key: Key::here(),
            label: "",
            noun: "",
            result,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn noun(mut self, noun: &'static str) -> Self {
        self.noun = noun;
        self
    }
}

impl RenderOnce for TickMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            noun,
            result,
            ..
        } = self;

        let filled = filled_of(result.share);
        let is_reached = result.share >= 1.0;
        let actual = format_count(result.actual);
        let target = format_count(result.target);
        let spoken = format!("{label}: {actual} of {target} {noun}");
        let value_max = number_text(result.target);
        let value_now = number_text(result.actual);
        div()
            .look(Look::new().flex().h_4().gap_0p5())
            .role(Role::Meter)
            .aria_label(spoken)
            .aria_min_numeric_value(0f64)
            .aria_max_numeric_value(html::number(&value_max))
            .aria_numeric_value(html::number(&value_now))
            .children((0..TICK_COUNT).map(|tick| {
                div()
                    .id(tick)
                    .look(cn([
                        tick_look_of(tick, filled, is_reached),
                        tick_style_of(tick),
                    ]))
                    .data("aria-hidden", true)
            }))
    }
}

pub struct GoalMeters {
    key: Key,
    data: &'static PeriodData,
}

component!(GoalMeters);

#[allow(dead_code)]
impl GoalMeters {
    #[track_caller]
    pub fn new(data: &'static PeriodData) -> Self {
        Self {
            key: Key::here(),
            data,
        }
    }
}

impl RenderOnce for GoalMeters {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { data, .. } = self;

        let results = data.goals.iter().copied();
        ChartCard::new()
            .title("Goals")
            .description(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Against the target for the period")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .role(Role::List)
                    .children(GOALS.iter().zip(results).map(|(goal, result)| {
                        div()
                            .id(goal.label)
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(goal.label),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .value(whole_percent_of(result.share))
                                            .format(COUNT_FORMAT)
                                            .suffix("%"),
                                    ),
                            )
                            .child(TickMeter::new(result).label(goal.label).noun(goal.noun))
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
                                    .child(
                                        MotionNumber::new()
                                            .value(result.actual)
                                            .format(COUNT_FORMAT),
                                    )
                                    .child(div().look(Look::new()).child("of"))
                                    .child(
                                        MotionNumber::new()
                                            .value(result.target)
                                            .format(COUNT_FORMAT),
                                    )
                                    .child(div().look(Look::new()).child(goal.noun)),
                            )
                    })),
            )
    }
}
