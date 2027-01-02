use ndekoui_gpui::number_format::{NumberFormatOptions, NumberStyle, SignDisplay};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

const PERIODS: [&str; 3] = ["7d", "30d", "90d"];

#[derive(Clone)]
struct PeriodFigures {
    label: &'static str,
    teams: u32,
    change: f64,
}

const FIGURES: [PeriodFigures; 3] = [
    PeriodFigures {
        label: "7 days",
        teams: 1284,
        change: 0.042,
    },
    PeriodFigures {
        label: "30 days",
        teams: 1197,
        change: -0.018,
    },
    PeriodFigures {
        label: "90 days",
        teams: 1046,
        change: 0.125,
    },
];

const CHANGE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Percent,
    sign_display: SignDisplay::ExceptZero,
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

fn change_badge_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn falling_tone_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.1))
        .text_color(theme().destructive_ink)
}

fn rising_tone_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
}

fn is_period(value: &str) -> bool {
    PERIODS.contains(&value)
}

fn figures_of(period: &str) -> &'static PeriodFigures {
    let position = PERIODS.iter().position(|known| *known == period);
    let index = position.unwrap_or(0);
    &FIGURES[index]
}

fn change_tone_of(change: f64) -> Look {
    if change < 0.0 {
        return falling_tone_look();
    }
    rising_tone_look()
}

fn period_tab(period: &'static str) -> AnyElement {
    let figures = figures_of(period);
    TabsTab::new()
        .key(period)
        .value(period)
        .child(figures.label)
        .into_any_element()
}

pub struct MotionNumberChange {
    key: Key,
}

component!(MotionNumberChange);
ndekoui_gpui::default_new!(MotionNumberChange);

#[allow(dead_code)]
impl MotionNumberChange {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MotionNumberChange {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period = use_signal(window, cx, || PERIODS[0].to_string());
        let current = period();
        let figures = figures_of(&current);
        let teams = f64::from(figures.teams);
        let tone = change_tone_of(figures.change);
        let badge_looks = cn([change_badge_look(), tone]);
        let tabs = PERIODS.map(period_tab);

        let select_period = move |next_period: String| {
            let is_known = is_period(&next_period);
            if is_known {
                period.set(next_period);
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                Tabs::new()
                    .value(current)
                    .on_value_change(select_period)
                    .child(
                        TabsList::new()
                            .variant(TabsListVariant::Segmented)
                            .aria_label("Period")
                            .children(tabs.into_iter()),
                    ),
            )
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
                            .child("Active teams"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_3xl()
                                            .line_height(rems(2.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(teams),
                            )
                            .child(
                                div().look(badge_looks).child(
                                    MotionNumber::new()
                                        .value(figures.change)
                                        .format(CHANGE_FORMAT),
                                ),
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
                            .child("Illustrative figures"),
                    ),
            )
    }
}
