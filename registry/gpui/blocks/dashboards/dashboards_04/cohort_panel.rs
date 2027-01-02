use ndekoui_gpui::css::{css_color, css_length};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chip::Chip;

use super::cohort_model::{
    COHORT_ROWS, Cohort, Selection, WEEK_AVERAGES, cell_of, format_count, percent_of, week_label_of,
};
use super::data::WEEK_COUNT;

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT);

const FADE_OUT: Transition = Transition::tween(0.12, EASE_OUT);

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CURVE_FADE: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

fn bar_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .rounded(px(3.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

#[derive(Clone, PartialEq)]
struct Comparison {
    label: String,
    color: &'static str,
}

fn comparison_of(delta_points: i32, week: usize) -> Comparison {
    if week == 0 {
        return Comparison {
            label: "Every cohort starts at 100%".to_string(),
            color: "var(--muted-foreground)",
        };
    }
    let average_name = format!("the week {week} average");
    if delta_points > 0 {
        return Comparison {
            label: format!("{delta_points} pts above {average_name}"),
            color: "var(--success)",
        };
    }
    if delta_points < 0 {
        let gap = delta_points.abs();
        return Comparison {
            label: format!("{gap} pts below {average_name}"),
            color: "var(--warning)",
        };
    }
    Comparison {
        label: format!("Level with {average_name}"),
        color: "var(--muted-foreground)",
    }
}

fn comparison_at(selection: Selection) -> Comparison {
    let (_, cell) = cell_of(selection);
    let average = WEEK_AVERAGES[selection.week];
    let percent = percent_of(cell.rate);
    let average_percent = percent_of(average.rate);
    let delta_points = percent - average_percent;
    comparison_of(delta_points, selection.week)
}

fn bar_tone_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.12))
}

fn height_of(rate: f64) -> String {
    let percent = rate * 100.0;
    format!("{percent}%")
}

fn curve_key_of(selection: &Selection) -> &'static str {
    let cohort = &COHORT_ROWS[selection.cohort_index];
    cohort.id
}

struct Bar {
    key: Key,
    cohort: &'static Cohort,
    week: usize,
    selected_week: usize,
}

component!(Bar);

impl Bar {
    #[track_caller]
    pub fn new(cohort: &'static Cohort) -> Self {
        Self {
            key: Key::here(),
            cohort,
            week: 0,
            selected_week: 0,
        }
    }

    pub fn week(mut self, week: usize) -> Self {
        self.week = week;
        self
    }

    pub fn selected_week(mut self, selected_week: usize) -> Self {
        self.selected_week = selected_week;
        self
    }
}

impl RenderOnce for Bar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cohort,
            week,
            selected_week,
            ..
        } = self;

        let Some(cell) = cohort.cells.get(week).copied() else {
            return div()
                .look(
                    Look::new()
                        .hairline_border()
                        .border_color(theme().foreground.opacity(0.15))
                        .h_2()
                        .flex_1()
                        .rounded(px(3.0))
                        .border_dashed(),
                )
                .into_any_element();
        };
        let average = WEEK_AVERAGES[week];
        let bar_height = height_of(cell.rate);
        let bar_style = Look::new().h(css_length(&bar_height));
        let line_bottom = height_of(average.rate);
        let line_style = Look::new().bottom(css_length(&line_bottom));
        let is_selected = selected_week == week;
        let tone = bar_tone_of(is_selected);
        let own_bar_look = cn([bar_look(), tone]);
        div()
            .look(Look::new().relative().h_full().flex_1())
            .child(div().look(cn([bar_style, own_bar_look])))
            .child(
                div().look(cn([
                    line_style,
                    Look::new()
                        .bg(theme().foreground.opacity(0.6))
                        .absolute()
                        .left_neg_0p5()
                        .right_neg_0p5()
                        .h_0p5()
                        .rounded_full(),
                ])),
            )
            .into_any_element()
    }
}

struct CohortCurve {
    key: Key,
    cohort: &'static Cohort,
    selected_week: usize,
}

component!(CohortCurve);

impl CohortCurve {
    #[track_caller]
    pub fn new(cohort: &'static Cohort) -> Self {
        Self {
            key: Key::here(),
            cohort,
            selected_week: 0,
        }
    }

    pub fn selected_week(mut self, selected_week: usize) -> Self {
        self.selected_week = selected_week;
        self
    }
}

impl RenderOnce for CohortCurve {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cohort,
            selected_week,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().h_24().items_end().gap_1p5())
                    .data("aria-hidden", true)
                    .children((0..WEEK_COUNT).map(|week| {
                        Bar::new(cohort)
                            .key(week)
                            .week(week)
                            .selected_week(selected_week)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .gap_1p5()
                            .text_size(px(11.0))
                            .tabular(),
                    )
                    .data("aria-hidden", true)
                    .children((0..WEEK_COUNT).map(|week| {
                        div()
                            .id(week)
                            .look(Look::new().flex_1().text_center())
                            .child(format!("W{week}"))
                    })),
            )
    }
}

struct CurveRow {
    key: Key,
    shown: Selection,
    presence: PresenceRow,
}

component!(CurveRow);

impl CurveRow {
    #[track_caller]
    pub fn new(shown: Selection, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            shown,
            presence,
        }
    }
}

impl RenderOnce for CurveRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, CURVE_FADE);
        let cohort = &COHORT_ROWS[shown.cohort_index];
        div()
            .look(presence.look())
            .child(CohortCurve::new(cohort).selected_week(shown.week))
            .carried(presence)
    }
}

pub struct CohortPanel {
    key: Key,
    selection: Selection,
}

component!(CohortPanel);

#[allow(dead_code)]
impl CohortPanel {
    #[track_caller]
    pub fn new(selection: Selection) -> Self {
        Self {
            key: Key::here(),
            selection,
        }
    }
}

impl RenderOnce for CohortPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { selection, .. } = self;

        let (cohort, cell) = cell_of(selection);
        let comparison = comparison_at(selection);
        let percent = percent_of(cell.rate);
        let percent_value = f64::from(percent);
        let week_label = week_label_of(selection.week);
        let retained = format_count(cell.retained);
        let size = format_count(cohort.size);
        let curves = use_swap(window, cx, &selection, curve_key_of);
        let rows = curves.rows();
        div()
            .look(Look::new().flex().flex_col().gap_5())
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
                            .child(format!("{} cohort · {week_label}", cohort.label)),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(percent_value)
                            .suffix("%"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(
                                format!("{retained} of {size} customers still subscribed"),
                            ),
                    ),
            )
            .child(
                Chip::new()
                    .look(Look::new().h_6().px_2().text_xs().line_height(rems(1.0)))
                    .color(css_color(comparison.color))
                    .child(comparison.label.clone()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("{} week by week", cohort.label)),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .children(
                                rows
                                    .into_iter()
                                    .map(|row| {
                                        CurveRow::new(row.item, row.presence).key(row.key)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "Bars are this cohort, the line on each is the average of every cohort",
                            ),
                    ),
            )
    }
}
