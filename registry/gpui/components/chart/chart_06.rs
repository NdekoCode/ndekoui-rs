use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;

use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps};
use super::parts::format::{js_number, js_round};
use super::parts::scale::{clamp, clamp_index, positions_to};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_step_drag::{Placement, use_step_drag};

#[derive(PartialEq, Clone)]
struct GoalTrack {
    id: &'static str,
    name: &'static str,
    progress: [f64; 12],
}

const GOAL_PX: f64 = 100.0;

const OVER_ROOM_PX: f64 = 28.0;

const GAP_PX: f64 = 2.0;

const RUBBER_PX: f64 = 3.0;

const BAR_HEIGHT: f64 = GOAL_PX + GAP_PX + OVER_ROOM_PX;

const HOLD_HEIGHT: f64 = GOAL_PX + RUBBER_PX;

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn scrubber_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .container()
        .relative()
        .flex()
        .h_8()
        .items_center()
        .rounded(theme().radius_lg)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn period_look() -> Look {
    Look::new()
        .pointer_events_none()
        .relative()
        .min_w_0()
        .flex_1()
        .text_center()
        .text_size(px(11.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .transition(Moves::MOVE | Moves::SIZE, 300, Curve::Default)
}

fn over_bar_look() -> Look {
    Look::new()
        .bg(theme().warning)
        .absolute()
        .inset_0()
        .rounded_t(px(4.0))
        .transition(Moves::MOVE, 300, Curve::OutStrong)
}

const TITLE: &str = "Goals for the year";

const PERIOD_LABEL: &str = "Month";

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

static GOALS: [GoalTrack; 4] = [
    GoalTrack {
        id: "revenue",
        name: "Revenue",
        progress: [
            0.06, 0.13, 0.21, 0.3, 0.39, 0.49, 0.58, 0.68, 0.79, 0.91, 1.0, 1.12,
        ],
    },
    GoalTrack {
        id: "customers",
        name: "New signups",
        progress: [
            0.09, 0.19, 0.3, 0.42, 0.55, 0.67, 0.78, 0.9, 1.04, 1.17, 1.26, 1.31,
        ],
    },
    GoalTrack {
        id: "retention",
        name: "Renewals",
        progress: [
            0.08, 0.15, 0.22, 0.3, 0.37, 0.45, 0.52, 0.6, 0.67, 0.75, 0.82, 0.89,
        ],
    },
    GoalTrack {
        id: "support",
        name: "Help articles",
        progress: [
            0.07, 0.16, 0.24, 0.31, 0.4, 0.48, 0.59, 0.66, 0.74, 0.83, 0.94, 1.0,
        ],
    },
];

const SEPTEMBER: usize = 8;

const DECEMBER: usize = 11;

const JUNE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing {
    Under,
    Met,
    Over,
}

fn standing_of(percent: f64) -> Standing {
    if percent > 100.0 {
        return Standing::Over;
    }
    if percent == 100.0 {
        return Standing::Met;
    }
    Standing::Under
}

fn standing_key_of(standing: Standing) -> &'static str {
    match standing {
        Standing::Under => "under",
        Standing::Met => "met",
        Standing::Over => "over",
    }
}

fn percent_at(goal: &GoalTrack, period_index: usize) -> f64 {
    let share = goal.progress.get(period_index).copied().unwrap_or(0.0);
    js_round(share * 100.0)
}

fn percent_text_at(goal: &GoalTrack, period_index: usize) -> String {
    let percent = percent_at(goal, period_index);
    let text = js_number(percent);
    format!("{text}%")
}

fn arrival_of(standing: Standing) -> Look {
    if standing == Standing::Under {
        return Look::new().transition_curve(Curve::OutStrong);
    }
    Look::new().transition_curve(Curve::Bezier(0.3, 1.5, 0.6, 1.0))
}

fn cap_of(standing: Standing) -> Look {
    if standing == Standing::Over {
        return Look::new().rounded_t_none();
    }
    Look::new().rounded_t(px(4.0))
}

fn breakthrough_of(standing: Standing) -> Look {
    if standing == Standing::Over {
        return Look::new().transition_delay(150);
    }
    Look::new().transition_delay(0)
}

fn cursor_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().cursor_grabbing();
    }
    Look::new().cursor_grab()
}

fn initial_of(period: &str) -> String {
    period.chars().take(1).collect()
}

fn period_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new()
            .text_color(theme().foreground)
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn reached_count_of(percents: &[f64]) -> usize {
    percents.iter().filter(|percent| **percent >= 100.0).count()
}

fn sentence_of(period: &str, reached_count: usize, goal_count: usize) -> String {
    format!("By {period}, {reached_count} of {goal_count} goals reached")
}

fn sentences_of(periods: &[&str], goal_count: usize) -> Vec<String> {
    let mut sentences = Vec::new();
    for period in periods {
        for reached in 0..=goal_count {
            let sentence = sentence_of(period, reached, goal_count);
            sentences.push(sentence);
        }
    }
    sentences
}

struct GoalColumn {
    key: Key,
    goal: &'static GoalTrack,
    percent: f64,
}

component!(GoalColumn);

impl GoalColumn {
    #[track_caller]
    pub fn new(goal: &'static GoalTrack) -> Self {
        Self {
            key: Key::here(),
            goal,
            percent: 0.0,
        }
    }

    pub fn percent(mut self, percent: f64) -> Self {
        self.percent = percent;
        self
    }
}

impl RenderOnce for GoalColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { goal, percent, .. } = self;

        let standing = standing_of(percent);
        let reached = clamp(percent, 0.0, 100.0);
        let hidden_share = (1.0 - reached / 100.0) as f32;
        let past_goal = percent - 100.0;
        let over_px = clamp(past_goal, 0.0, OVER_ROOM_PX);
        let hidden_over_px = OVER_ROOM_PX - over_px;
        let bar_looks = cn([bar_look(), arrival_of(standing), cap_of(standing)]);
        let over_looks = cn([over_bar_look(), breakthrough_of(standing)]);
        let bar_height = px(BAR_HEIGHT as f32);
        let goal_height = px(GOAL_PX as f32);
        let hold_height = px(HOLD_HEIGHT as f32);
        let over_room = px(OVER_ROOM_PX as f32);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .items_center()
                    .gap_1p5(),
            )
            .child(div().look(Look::new().sr_only()).child(goal.name))
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .at_container(px(320.0), |look| look.text_xl().line_height(rems(1.75)))
                            .at_container(px(448.0), |look| look.text_2xl()),
                    )
                    .value(percent)
                    .suffix("%"),
            )
            .child(
                div().look(Look::new().flex().h_5().items_center()).child(
                    Swap::new()
                        .swap_key(standing_key_of(standing))
                        .content(move || {
                            Roots::new()
                                .when(standing == Standing::Over, |parent| {
                                    parent.child(
                                        Badge::new()
                                            .variant(BadgeVariant::Warning)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .at_container(px(320.0), |look| {
                                                                look.hidden()
                                                            }),
                                                    )
                                                    .data("aria-hidden", true)
                                                    .child("Over"),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().sr_only().at_container(
                                                        px(320.0),
                                                        |look| {
                                                            look.relative()
                                                                .w_auto()
                                                                .h_auto()
                                                                .overflow_visible()
                                                                .visible()
                                                        },
                                                    ))
                                                    .child("Over goal"),
                                            ),
                                    )
                                })
                                .when(standing == Standing::Met, |parent| {
                                    parent.child(
                                        Badge::new()
                                            .variant(BadgeVariant::Success)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .at_container(px(320.0), |look| {
                                                                look.hidden()
                                                            }),
                                                    )
                                                    .data("aria-hidden", true)
                                                    .child("Met"),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().sr_only().at_container(
                                                        px(320.0),
                                                        |look| {
                                                            look.relative()
                                                                .w_auto()
                                                                .h_auto()
                                                                .overflow_visible()
                                                                .visible()
                                                        },
                                                    ))
                                                    .child("Goal met"),
                                            ),
                                    )
                                })
                        }),
                ),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().relative().w_6(),
                        Look::new().h(bar_height),
                    ]))
                    .data("aria-hidden", true)
                    .child(
                        div().look(cn([
                            Look::new()
                                .bg(theme().foreground.opacity(0.05))
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom_0()
                                .rounded_t(px(4.0)),
                            Look::new().h(goal_height),
                        ])),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .bottom_0()
                                    .overflow_hidden(),
                                Look::new().h(hold_height),
                            ]))
                            .child(div().look(cn([
                                bar_looks,
                                cn([
                                    Look::new().h(goal_height),
                                    Look::new().translate_y(relative(hidden_share)),
                                ]),
                            ]))),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .top_0()
                                    .overflow_hidden(),
                                Look::new().h(over_room),
                            ]))
                            .child(div().look(cn([
                                over_looks,
                                Look::new().translate_y(px(hidden_over_px as f32)),
                            ]))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_full()
                            .text_center()
                            .text_size(px(11.0))
                            .line_height(rems(1.0))
                            .balance()
                            .at_container(px(320.0), |look| look.text_xs()),
                    )
                    .data("aria-hidden", true)
                    .child(goal.name),
            )
    }
}

struct PeriodScrubber {
    key: Key,
    index: usize,
    on_index_change: Callback<usize>,
}

component!(PeriodScrubber);

impl PeriodScrubber {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            on_index_change: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn on_index_change(mut self, on_index_change: impl Fn(usize) + 'static) -> Self {
        self.on_index_change = Callback::new(on_index_change);
        self
    }
}

impl RenderOnce for PeriodScrubber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            on_index_change,
            ..
        } = self;

        let count = MONTHS.len().max(1);
        let drag = use_step_drag(
            window,
            cx,
            count,
            index,
            on_index_change,
            Placement::Columns,
        );
        let column_share = 100.0 / count as f64;
        let offset = (index as f64 * column_share) as f32;
        let width = column_share as f32;
        let looks = cn([scrubber_look(), cursor_of(drag.is_dragging())]);
        let value_text = MONTHS.get(index).copied().unwrap_or_default();
        let thumb_looks = cn([
            Look::new().block().size_full().rounded(theme().radius_md),
            thumb_look(),
        ]);
        let value_max = count - 1;
        html::tag()
            .look(looks)
            .role(Role::Slider)
            .tabindex(0)
            .aria_label(PERIOD_LABEL)
            .aria_min_numeric_value(0f64)
            .aria_max_numeric_value((value_max) as f64)
            .aria_numeric_value((index) as f64)
            .aria_value(value_text)
            .on_mounted({
                let drag = drag.clone();
                move |event| drag.mount(event)
            })
            .captures_pointer(true)
            .on_pointer_down({
                let drag = drag.clone();
                move |event| drag.start_drag(event)
            })
            .on_pointer_move({
                let drag = drag.clone();
                move |event| drag.drag(event)
            })
            .on_pointer_up({
                let drag = drag.clone();
                move |_| drag.end_drag()
            })
            .on_pointer_cancel({
                let drag = drag.clone();
                move |_| drag.cancel_drag()
            })
            .on_key_down(move |event| drag.press_key(event))
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .top_0p5()
                            .bottom_0p5()
                            .left_0()
                            .p_px()
                            .transition(Moves::MOVE, 150, Curve::OutStrong),
                        Look::new().using(move |look, vars| {
                            look.w(vars.cqw(width)).translate_x(vars.cqw(offset))
                        }),
                    ]))
                    .data("aria-hidden", true)
                    .child(div().look(thumb_looks)),
            )
            .children(MONTHS.iter().enumerate().map(|(period_index, period)| {
                div()
                    .id(format!("{period_index}-{period}"))
                    .look(cn([period_look(), period_tone_of(period_index == index)]))
                    .data("aria-hidden", true)
                    .child(
                        div()
                            .look(Look::new().at_container(px(320.0), |look| look.hidden()))
                            .child(initial_of(period)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(320.0), |look| look.block()),
                            )
                            .child(*period),
                    )
            }))
    }
}

struct GoalNumerals {
    key: Key,
    period_index: usize,
    on_period_index_change: Callback<usize>,
}

component!(GoalNumerals);

impl GoalNumerals {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            period_index: 0,
            on_period_index_change: Callback::new(|_| {}),
        }
    }

    pub fn period_index(mut self, period_index: usize) -> Self {
        self.period_index = period_index;
        self
    }

    pub fn on_period_index_change(
        mut self,
        on_period_index_change: impl Fn(usize) + 'static,
    ) -> Self {
        self.on_period_index_change = Callback::new(on_period_index_change);
        self
    }
}

impl RenderOnce for GoalNumerals {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            period_index,
            on_period_index_change,
            ..
        } = self;

        let last_index = MONTHS.len().saturating_sub(1);
        let index = clamp_index(period_index, 0, last_index);
        let period = MONTHS.get(index).copied().unwrap_or_default();
        let percents: Vec<f64> = GOALS.iter().map(|goal| percent_at(goal, index)).collect();
        let reached_count = reached_count_of(&percents);
        let sentence = sentence_of(period, reached_count, GOALS.len());
        let sentences = sentences_of(&MONTHS, GOALS.len());
        let readings: Vec<String> = GOALS
            .iter()
            .map(|goal| {
                let percent = percent_text_at(goal, index);
                format!("{} {percent}", goal.name)
            })
            .collect();
        let reading_list = readings.join(", ");
        let summary = format!("Progress by {period}: {reading_list}.");
        let goal_count = GOALS.len();
        let rows: Vec<DataRow> = MONTHS
            .iter()
            .enumerate()
            .map(|(row_index, label)| DataRow {
                id: format!("{row_index}-{label}"),
                label: label.to_string(),
                cells: GOALS
                    .iter()
                    .map(|goal| percent_text_at(goal, row_index))
                    .collect(),
            })
            .collect();
        let mut columns = vec![PERIOD_LABEL.to_string()];
        columns.extend(GOALS.iter().map(|goal| goal.name.to_string()));
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note("Illustrative")
            .summary(summary)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_sm()
                            .line_height(rems(1.25)),
                    )
                    .child(
                        WordRoll::new()
                            .text(sentence)
                            .labels(sentences)
                            .value(index as f64),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().grid().gap_2(),
                        Look::new().grid_cols(goal_count as u16),
                    ]))
                    .role(Role::List)
                    .children(GOALS.iter().enumerate().map(|(goal_index, goal)| {
                        GoalColumn::new(goal)
                            .key(goal.id)
                            .percent(percents.get(goal_index).copied().unwrap_or(0.0))
                    })),
            )
            .child(
                PeriodScrubber::new()
                    .index(index)
                    .on_index_change(move |event| on_period_index_change.call(event)),
            )
            .child(DataTable::new(columns, rows).caption(TITLE))
    }
}

pub struct Chart06 {
    key: Key,
}

component!(Chart06);
ndekoui_gpui::default_new!(Chart06);

#[allow(dead_code)]
impl Chart06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period_index = use_signal(window, cx, || SEPTEMBER);
        let set_period = {
            let period_index = period_index.clone();
            move |index: usize| period_index.set(index)
        };
        let to_year_end = positions_to(SEPTEMBER, DECEMBER);
        let back_to_june = positions_to(DECEMBER, JUNE);
        let to_september = positions_to(JUNE, SEPTEMBER);
        let year_end_walk = WalkOptions {
            start_after: 1500,
            step_ms: 620,
        };
        let june_walk = WalkOptions {
            start_after: 2200,
            step_ms: 130,
        };
        let september_walk = WalkOptions {
            start_after: 1600,
            step_ms: 420,
        };
        let mut steps = walk_steps(&to_year_end, set_period, year_end_walk);
        steps.extend(walk_steps(&back_to_june, set_period, june_walk));
        steps.extend(walk_steps(&to_september, set_period, september_walk));
        steps.push(AutoplayStep::new(1200.0, hold));
        let options = AutoplayOptions::new().loop_after(1800.0).on_reset({
            let period_index = period_index.clone();
            move || period_index.set(SEPTEMBER)
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let change_period = use_callback(window, cx, set_period);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(23.5))
                    .w_full()
                    .max_w(rems(26.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                GoalNumerals::new()
                    .period_index(period_index())
                    .on_period_index_change(move |event| change_period.call(event)),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
