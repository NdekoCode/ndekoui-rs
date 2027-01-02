pub mod data;
pub mod figure_cell;
pub mod period_switch;
pub mod proofs;

use ndekoui_gpui::icons::{ChartBarIcon, InfoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{
    DRAFTS, EDIT_BUCKETS, EDIT_SHARES, FIGURES, Figure, FigureId, HANDOFF, HANDOFF_BY_WEEKDAY,
    PeriodId, REPLY, REPLY_TREND, REPLY_TREND_MAX, SECTION, WEEKDAYS, period_of,
};
use self::figure_cell::FigureCell;
use self::period_switch::PeriodSwitch;
use self::proofs::{Distribution, TrendLine, WeekdayBars};

const LOOP_AFTER_MS: f64 = 2200.0;

fn formatted_of(figure: &Figure, value: f64) -> String {
    let digits = usize::from(figure.fraction_digits);
    let figure_text = format!("{value:.digits$}");
    format!("{figure_text}{}", figure.suffix)
}

fn minutes_of(value: f64) -> String {
    formatted_of(&REPLY, value)
}

fn spoken_figure_of(figure: &Figure, period: PeriodId) -> String {
    let reading = figure.readings.of(period);
    let value = formatted_of(figure, reading.value);
    format!("{} {value}", figure.label)
}

fn spoken_period_of(id: PeriodId) -> String {
    let period = period_of(id);
    let figures: Vec<String> = FIGURES
        .iter()
        .map(|figure| spoken_figure_of(figure, id))
        .collect();
    let figures_line = figures.join(". ");
    format!("Showing {}. {figures_line}", period.spoken)
}

fn trend_caption_of(point_name: &str) -> String {
    let unit = point_name.to_lowercase();
    format!("{} by {unit}, illustrative", REPLY.label)
}

pub struct Stats01 {
    key: Key,
}

component!(Stats01);
ndekoui_gpui::default_new!(Stats01);

#[allow(dead_code)]
impl Stats01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stats01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period = use_signal(window, cx, || PeriodId::Days90);
        let lit_id: Signal<Option<FigureId>> = use_signal(window, cx, || None);
        let message = use_signal(window, cx, String::new);
        let (pressed, press) = use_press::<PeriodId>(window, cx);
        let shown_period = period_of(period());
        let point_name = shown_period.trend_point_name;
        let trend_caption = trend_caption_of(point_name);
        let lead = PRESS_LEAD_MS as f64;
        let steps = vec![
            AutoplayStep::new(2400.0, {
                let press = press.clone();
                move || press.call(PeriodId::Months12)
            }),
            AutoplayStep::new(lead, {
                let period = period.clone();
                move || period.set(PeriodId::Months12)
            }),
            AutoplayStep::new(2600.0, {
                let lit_id = lit_id.clone();
                move || lit_id.set(Some(FigureId::Handoff))
            }),
            AutoplayStep::new(2600.0, {
                let lit_id = lit_id.clone();
                move || lit_id.set(None)
            }),
            AutoplayStep::new(1400.0, move || press.call(PeriodId::Days90)),
            AutoplayStep::new(lead, {
                let period = period.clone();
                move || period.set(PeriodId::Days90)
            }),
            AutoplayStep::new(2600.0, {
                let lit_id = lit_id.clone();
                move || lit_id.set(Some(FigureId::Reply))
            }),
            AutoplayStep::new(2600.0, {
                let lit_id = lit_id.clone();
                move || lit_id.set(None)
            }),
        ];
        let options = AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
            let lit_id = lit_id.clone();
            let period = period.clone();
            move || {
                period.set(PeriodId::Days90);
                lit_id.set(None);
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let is_autoplaying = autoplay.is_autoplaying();
        let shown_lit_id = lit_id();
        let is_lit = move |id: FigureId| {
            let is_shown_by_demonstration = shown_lit_id == Some(id);
            is_autoplaying && is_shown_by_demonstration
        };
        let pick_period = {
            let message = message.clone();
            let period = period.clone();
            move |next: PeriodId| {
                period.set(next);
                message.set(spoken_period_of(next));
            }
        };
        let shown = period();
        let weekday_caption = format!("{} by day of the week, illustrative", HANDOFF.label);

        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_x_6()
                                    .gap_y_4(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().max_w(rems(42.0)).flex_col().gap_3(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(ChartBarIcon::new().look(Look::new().size_4()))
                                            .child(SECTION.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(
                                                        px(672.0),
                                                        |look| look.text_3xl().line_height(rems(2.25)),
                                                    ),
                                            )
                                            .child(SECTION.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(SECTION.lead),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .child(
                                        PeriodSwitch::new(shown)
                                            .when_some(
                                                pressed(),
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .on_value_change(pick_period),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Illustrative"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .gap_3()
                                            .at_container(px(576.0), |look| look.grid_cols(2))
                                            .at_container(px(896.0), |look| look.grid_cols(4)),
                                    )
                                    .child(
                                        FigureCell::new(REPLY, REPLY.readings.of(shown))
                                            .look(
                                                Look::new().at_container(px(576.0), |look| look.col_span(2)),
                                            )
                                            .is_lit(is_lit(FigureId::Reply))
                                            .child(
                                                TrendLine::new(REPLY_TREND.of(shown), minutes_of)
                                                    .max(REPLY_TREND_MAX)
                                                    .caption(trend_caption)
                                                    .point_name(point_name),
                                            ),
                                    )
                                    .child(
                                        FigureCell::new(HANDOFF, HANDOFF.readings.of(shown))
                                            .is_lit(is_lit(FigureId::Handoff))
                                            .child(
                                                WeekdayBars::new(HANDOFF_BY_WEEKDAY.of(shown), WEEKDAYS)
                                                    .caption(weekday_caption),
                                            ),
                                    )
                                    .child(
                                        FigureCell::new(DRAFTS, DRAFTS.readings.of(shown))
                                            .is_lit(is_lit(FigureId::Drafts))
                                            .child(
                                                Distribution::new(EDIT_SHARES.of(shown), EDIT_BUCKETS)
                                                    .caption(
                                                        "Words changed before a draft is sent, illustrative",
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_start()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        InfoIcon::new()
                                            .look(Look::new().mt_px().size_3p5().flex_shrink_0()),
                                    )
                                    .child(SECTION.source),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message()))
            .child(autoplay.probe())
    }
}
