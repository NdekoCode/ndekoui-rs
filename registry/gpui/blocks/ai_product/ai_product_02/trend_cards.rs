use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::core::motion_number::MotionNumber;

use super::data::{SPEND, TASKS_DONE, WEEK_DAYS};

const STAGGER_MS: usize = 60;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(672.0), |look| look.p_5())
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn eased_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::new().no_transition();
    }
    Look::new().transition(Moves::MOVE, 700, Curve::OutStrong)
}

fn tallest_of(values: &[f64]) -> f64 {
    let all = values.iter().copied();
    all.fold(f64::from(1), f64::max)
}

fn rolled_share_of(value: f64, tallest: f64, is_rolled: bool) -> f64 {
    if is_rolled {
        return value / tallest;
    }
    f64::from(0)
}

fn bar_style_of(value: f64, tallest: f64, is_rolled: bool, index: usize) -> Look {
    let share = rolled_share_of(value, tallest, is_rolled);
    let delay = index * STAGGER_MS;
    Look::new()
        .scale_y(share as f32)
        .transition_delay(delay as u64)
}

fn bar_tone_of(is_today: bool) -> Look {
    if is_today {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().primary.opacity(0.35))
}

fn bar_look_of(eased: Look, is_today: bool) -> Look {
    let tone = bar_tone_of(is_today);
    cn([
        Look::new().absolute().inset_0().origin(0.5, 1.0),
        eased,
        tone,
    ])
}

fn day_of(index: usize) -> &'static str {
    WEEK_DAYS[index]
}

fn cell_of(value: f64, unit: &str) -> String {
    let number = number_text(value);
    format!("{number} {unit}")
}

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

fn meter_style_of(share: f64, is_rolled: bool) -> Look {
    let shown = shown_of(is_rolled, share);
    let open = f64::from(1) - shown;
    Look::new().translate_x(relative(-open as f32))
}

struct MiniBars {
    key: Key,
    values: &'static [f64],
    is_rolled: bool,
    caption: &'static str,
    unit: &'static str,
}

component!(MiniBars);

impl MiniBars {
    #[track_caller]
    pub fn new(values: &'static [f64]) -> Self {
        Self {
            key: Key::here(),
            values,
            is_rolled: false,
            caption: "",
            unit: "",
        }
    }

    pub fn is_rolled(mut self, is_rolled: bool) -> Self {
        self.is_rolled = is_rolled;
        self
    }

    pub fn caption(mut self, caption: &'static str) -> Self {
        self.caption = caption;
        self
    }

    pub fn unit(mut self, unit: &'static str) -> Self {
        self.unit = unit;
        self
    }
}

impl RenderOnce for MiniBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            values,
            is_rolled,
            caption,
            unit,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let eased = eased_of(should_reduce_motion());
        let tallest = tallest_of(values);
        let last_index = values.len().saturating_sub(1);
        div()
            .look(Look::new().relative().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().h_16().items_stretch().gap_1p5())
                    .data("aria-hidden", true)
                    .children(values.iter().enumerate().map(|(index, value)| {
                        div()
                            .id(day_of(index))
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .relative()
                                    .flex_1()
                                    .overflow_hidden()
                                    .rounded(px(3.0)),
                            )
                            .child(div().look(cn([
                                bar_style_of(*value, tallest, is_rolled, index),
                                bar_look_of(eased.clone(), index == last_index),
                            ])))
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_1p5())
                    .data("aria-hidden", true)
                    .children(WEEK_DAYS.iter().map(|day| {
                        div()
                            .id(*day)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_1()
                                    .text_center()
                                    .text_size(px(11.0)),
                            )
                            .child(*day)
                    })),
            )
            .child(div().look(Look::new().sr_only()).child(
                html::table().child(html::caption().child(caption)).child(
                    html::table_part().children(values.iter().enumerate().map(|(index, value)| {
                        html::table_row()
                            .key(day_of(index))
                            .child(html::table_cell().child(day_of(index)))
                            .child(html::table_cell().child(cell_of(*value, unit)))
                    })),
                ),
            ))
    }
}

pub struct SpendCard {
    key: Key,
    is_rolled: bool,
}

component!(SpendCard);
ndekoui_gpui::default_new!(SpendCard);

#[allow(dead_code)]
impl SpendCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_rolled: false,
        }
    }

    pub fn is_rolled(mut self, is_rolled: bool) -> Self {
        self.is_rolled = is_rolled;
        self
    }
}

impl RenderOnce for SpendCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_rolled, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let eased = eased_of(should_reduce_motion());
        let share = SPEND.used_usd / SPEND.budget_usd;
        let meter_style = meter_style_of(share, is_rolled);
        let meter_look = cn([
            Look::new()
                .bg(theme().primary)
                .block()
                .h_full()
                .rounded_full(),
            eased,
        ]);
        let budget = number_text(SPEND.budget_usd);
        let budget_line = format!("of ${budget} budget");
        let used_text = number_text(SPEND.used_usd);
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Spend against budget")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Spend this month"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_2())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(shown_of(is_rolled, SPEND.used_usd))
                                    .prefix("$"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .tabular(),
                                    )
                                    .child(budget_line),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::Meter)
                    .aria_label("Budget used")
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value(html::number(&budget))
                    .aria_numeric_value(html::number(&used_text))
                    .child(div().look(cn([meter_style, meter_look]))),
            )
            .child(
                MiniBars::new(SPEND.by_day)
                    .is_rolled(is_rolled)
                    .caption("Dollars spent by day this week, illustrative")
                    .unit("dollars"),
            )
    }
}

pub struct TasksCard {
    key: Key,
    is_rolled: bool,
}

component!(TasksCard);
ndekoui_gpui::default_new!(TasksCard);

#[allow(dead_code)]
impl TasksCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_rolled: false,
        }
    }

    pub fn is_rolled(mut self, is_rolled: bool) -> Self {
        self.is_rolled = is_rolled;
        self
    }
}

impl RenderOnce for TasksCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_rolled, .. } = self;

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Tasks done this week")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Tasks done this week"),
                    )
                    .child(
                        div().look(Look::new().flex()).child(
                            MotionNumber::new()
                                .look(
                                    Look::new()
                                        .text_2xl()
                                        .line_height(rems(2.0))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .value(shown_of(is_rolled, TASKS_DONE.total)),
                        ),
                    ),
            )
            .child(
                MiniBars::new(TASKS_DONE.by_day)
                    .is_rolled(is_rolled)
                    .caption("Tasks done by day this week, illustrative")
                    .unit("tasks"),
            )
    }
}
