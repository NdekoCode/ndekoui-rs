use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps,
};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::axis::position_labels_of;
use super::parts::chart_card::ChartCard;
use super::parts::chip_button::ChipButton;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::{SHORT_MONTH_NAMES, format_usd, js_number, js_round, noun_of};
use super::parts::legend::{Legend, LegendEntry};
use super::parts::morph_path::{MorphPath, line_stroke_look};
use super::parts::path::{Point, VIEW_WIDTH, line_path_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::question_form::QuestionForm;
use super::parts::random::{seeded_random, spread_of};
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{
    Domain, Scale, clamp, column_center_of, extent_of, nice_scale_of, with_zero,
};
use super::parts::today_mark::TodayMark;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};
use super::parts::wrapping_roll::WrappingRoll;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ForecastView {
    Line,
    Range,
}

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 420.0;

const FUTURE_COUNT: usize = 30;

const TAIL_SHARE: f64 = 0.1;

const SURPRISE_SHARE: f64 = 0.4;

const SEED_STEP: u32 = 2_654_435_761;

fn cash_color() -> Hsla {
    theme().primary
}

fn plan_color() -> Hsla {
    theme().foreground.opacity(0.35)
}

fn forecast_dash_look() -> Look {
    Look::new().stroke(theme().primary).stroke_dash(&[5.0, 5.0])
}

fn future_stroke_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .fill_none()
        .stroke_width(px(1.0))
}

fn glide_look() -> Look {
    Look::new().transition(Moves::MOVE | Moves::OPACITY, 300, Curve::OutStrong)
}

fn out_dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .ring(px(2.0), theme().card)
        .absolute()
        .top_0()
        .left_0()
        .size_2p5()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
}

fn out_bar_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.3))
        .absolute()
        .top_0()
        .left_0()
        .h_1()
        .w_full()
        .origin(0.0, 0.5)
        .translate_y(relative(-0.5))
}

fn unit_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
        .font_weight(FontWeight::NORMAL)
}

const ON_PLAN: &str = "No what-if yet, the forecast follows the plan";

fn figure_text_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

const LINE_VALUE: &str = "line";

const RANGE_VALUE: &str = "range";

fn views() -> Vec<Segment> {
    vec![
        Segment::new(LINE_VALUE, "Line"),
        Segment::new(RANGE_VALUE, "Range"),
    ]
}

fn value_of_view(forecast_view: ForecastView) -> &'static str {
    if forecast_view == ForecastView::Range {
        return RANGE_VALUE;
    }
    LINE_VALUE
}

fn view_of_value(value: &str) -> ForecastView {
    if value == RANGE_VALUE {
        return ForecastView::Range;
    }
    ForecastView::Line
}

fn legend() -> Vec<LegendEntry> {
    vec![
        LegendEntry {
            id: String::from("cash"),
            label: String::from("Cash"),
            color: cash_color(),
            is_off: false,
        },
        LegendEntry {
            id: String::from("plan"),
            label: String::from("Plan"),
            color: plan_color(),
            is_off: false,
        },
    ]
}

fn table_columns() -> Vec<String> {
    let columns = [
        "Month",
        "Cash",
        "Plan",
        "Forecast",
        "Likely low",
        "Likely high",
    ];
    columns.iter().map(|column| column.to_string()).collect()
}

fn likely_words() -> String {
    let tails_in_ten = TAIL_SHARE * 20.0;
    let kept_share_in_ten = 10.0 - tails_in_ten;
    let kept_in_ten = js_round(kept_share_in_ten);
    let kept = js_number(kept_in_ten);
    format!("in {kept} of 10 likely futures")
}

fn floored_of(balances: &[f64]) -> Vec<f64> {
    let mut is_out = false;
    balances
        .iter()
        .map(|balance| {
            if *balance <= 0.0 {
                is_out = true;
            }
            if is_out {
                return 0.0;
            }
            *balance
        })
        .collect()
}

fn runway_of(balances: &[f64]) -> Option<usize> {
    balances.iter().position(|balance| *balance <= 0.0)
}

fn place_of(rank: usize) -> f64 {
    let middle = rank as f64 + 0.5;
    let share = middle / FUTURE_COUNT as f64;
    if share < 0.5 {
        let doubled = share * 2.0;
        let rise = doubled.sqrt();
        return rise - 1.0;
    }
    let left = 1.0 - share;
    let doubled = left * 2.0;
    let fall = doubled.sqrt();
    1.0 - fall
}

fn future_of(forecast: &[f64], spread: f64, rank: usize) -> Vec<f64> {
    let order = rank as u32 + 1;
    let seed = order.wrapping_mul(SEED_STEP);
    let mut next = seeded_random(seed);
    let place = place_of(rank);
    let drift = place * spread;
    let surprise_size = spread * SURPRISE_SHARE;
    let mut strayed = 0.0;
    forecast
        .iter()
        .map(|balance| {
            let surprise = spread_of(&mut next) * surprise_size;
            let step = drift + surprise;
            strayed += step;
            balance + strayed
        })
        .collect()
}

fn futures_of(forecast: &[f64], spread: f64) -> Vec<Vec<f64>> {
    (0..FUTURE_COUNT)
        .map(|rank| future_of(forecast, spread, rank))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RunwayRange {
    low: Option<usize>,
    high: Option<usize>,
}

fn lasting_of(runway: Option<usize>) -> f64 {
    let Some(runway) = runway else {
        return f64::INFINITY;
    };
    runway as f64
}

fn tail_count_of(count: usize) -> usize {
    let tail = count as f64 * TAIL_SHARE;
    tail.floor() as usize
}

fn runway_range_of(futures: &[Vec<f64>]) -> RunwayRange {
    let mut ordered: Vec<Option<usize>> = futures.iter().map(|future| runway_of(future)).collect();
    ordered.sort_by(|first, second| lasting_of(*first).total_cmp(&lasting_of(*second)));
    let tail = tail_count_of(ordered.len());
    let last_index = ordered.len().saturating_sub(1);
    let high_index = last_index.saturating_sub(tail);
    let low = ordered.get(tail).copied().flatten();
    let high = ordered.get(high_index).copied().flatten();
    RunwayRange { low, high }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    low: f64,
    high: f64,
}

fn band_at(futures: &[Vec<f64>], month: usize) -> Band {
    let mut ordered: Vec<f64> = futures
        .iter()
        .map(|future| future.get(month).copied().unwrap_or(0.0))
        .collect();
    ordered.sort_by(f64::total_cmp);
    let tail = tail_count_of(ordered.len());
    let last_index = ordered.len().saturating_sub(1);
    let high_index = last_index.saturating_sub(tail);
    let low = ordered.get(tail).copied().unwrap_or(0.0);
    let high = ordered.get(high_index).copied().unwrap_or(0.0);
    Band { low, high }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Months {
    value: usize,
    is_beyond: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Runway {
    line: Months,
    low: Months,
    high: Months,
}

fn months_of(runway: Option<usize>, horizon: usize) -> Months {
    let Some(runway) = runway else {
        return Months {
            value: horizon,
            is_beyond: true,
        };
    };
    Months {
        value: runway,
        is_beyond: false,
    }
}

fn runway_model_of(line: Option<usize>, range: RunwayRange, horizon: usize) -> Runway {
    Runway {
        line: months_of(line, horizon),
        low: months_of(range.low, horizon),
        high: months_of(range.high, horizon),
    }
}

fn plus_of(months: Months) -> Option<&'static str> {
    if months.is_beyond {
        return Some("+");
    }
    None
}

fn months_text_of(months: Months) -> String {
    let plus = plus_of(months).unwrap_or_default();
    format!("{}{plus}", months.value)
}

fn is_same_months(first: Months, second: Months) -> bool {
    let is_same_value = first.value == second.value;
    let is_same_reach = first.is_beyond == second.is_beyond;
    is_same_value && is_same_reach
}

fn is_spread(runway: Runway) -> bool {
    !is_same_months(runway.low, runway.high)
}

fn unit_of(months: Months) -> &'static str {
    noun_of(months.value as f64, "month", "months")
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum RunwayWord {
    Figure { key: &'static str, months: Months },
    To,
    Unit(Months),
}

fn runway_words_of(forecast_view: ForecastView, runway: Runway) -> Vec<RunwayWord> {
    if forecast_view == ForecastView::Line {
        let figure = RunwayWord::Figure {
            key: "low",
            months: runway.line,
        };
        return vec![figure, RunwayWord::Unit(runway.line)];
    }
    let low = RunwayWord::Figure {
        key: "low",
        months: runway.low,
    };
    if !is_spread(runway) {
        return vec![low, RunwayWord::Unit(runway.low)];
    }
    let high = RunwayWord::Figure {
        key: "high",
        months: runway.high,
    };
    vec![low, RunwayWord::To, high, RunwayWord::Unit(runway.high)]
}

fn lead_of(forecast_view: ForecastView, runway: Runway) -> usize {
    if forecast_view == ForecastView::Line {
        return runway.line.value;
    }
    runway.low.value
}

fn word_text_of(word: &RunwayWord) -> String {
    match word {
        RunwayWord::Figure { months, .. } => months_text_of(*months),
        RunwayWord::To => String::from("to"),
        RunwayWord::Unit(months) => unit_of(*months).to_string(),
    }
}

fn spoken_words_of(words: &[RunwayWord]) -> String {
    let texts: Vec<String> = words.iter().map(word_text_of).collect();
    texts.join(" ")
}

fn plan_figure_of(forecast_view: ForecastView, plan: Runway) -> String {
    if forecast_view == ForecastView::Line {
        return months_text_of(plan.line);
    }
    if !is_spread(plan) {
        return months_text_of(plan.low);
    }
    let low = months_text_of(plan.low);
    let high = months_text_of(plan.high);
    format!("{low} to {high}")
}

fn line_comparison_of(has_what_if: bool, plan: Runway) -> String {
    if !has_what_if {
        return String::from("on the current plan");
    }
    let figure = plan_figure_of(ForecastView::Line, plan);
    format!("was {figure} on plan")
}

fn range_comparison_of(has_what_if: bool, plan: Runway) -> String {
    let likely = likely_words();
    if !has_what_if {
        return likely;
    }
    let figure = plan_figure_of(ForecastView::Range, plan);
    format!("{likely}, was {figure}")
}

fn comparison_of(forecast_view: ForecastView, has_what_if: bool, plan: Runway) -> String {
    if forecast_view == ForecastView::Line {
        return line_comparison_of(has_what_if, plan);
    }
    range_comparison_of(has_what_if, plan)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Plot {
    count: usize,
    domain: Domain,
}

fn point_at(index: usize, value: f64, plot: Plot) -> Point {
    let share = column_center_of(index, plot.count);
    let x = share * VIEW_WIDTH;
    let y = y_of(value, plot.domain, PLOT_HEIGHT);
    Point { x, y }
}

fn path_from(first_index: usize, values: &[f64], plot: Plot) -> String {
    let points: Vec<Point> = values
        .iter()
        .enumerate()
        .map(|(offset, value)| {
            let index = first_index + offset;
            point_at(index, *value, plot)
        })
        .collect();
    line_path_of(&points)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Start {
    index: usize,
    cash: f64,
}

fn ahead_path_of(start: Start, ahead: &[f64], plot: Plot) -> String {
    let mut values = vec![start.cash];
    values.extend_from_slice(ahead);
    path_from(start.index, &values, plot)
}

fn scale_of(actuals: &[f64], plan: &[f64], forecast: &[f64], futures: &[Vec<f64>]) -> Scale {
    let future_values = futures.iter().flatten();
    let values: Vec<f64> = actuals
        .iter()
        .chain(plan)
        .chain(forecast)
        .chain(future_values)
        .copied()
        .collect();
    let extent = extent_of(&values);
    let domain = with_zero(extent);
    nice_scale_of(domain, MAX_LINES)
}

fn future_shape_of<'a>(forecast_view: ForecastView, future: &'a str, forecast: &'a str) -> &'a str {
    if forecast_view == ForecastView::Range {
        return future;
    }
    forecast
}

fn shown_in(forecast_view: ForecastView, shown_view: ForecastView) -> Look {
    if forecast_view == shown_view {
        return Look::new();
    }
    Look::new().opacity(0.0)
}

fn future_tone_of(forecast_view: ForecastView) -> Look {
    if forecast_view == ForecastView::Range {
        return Look::new().opacity(0.2);
    }
    Look::new().opacity(0.0)
}

fn out_share_of(runway: Option<usize>, today_index: usize, count: usize) -> Option<f64> {
    let runway = runway?;
    let months_ahead = runway + 1;
    let out_index = today_index + months_ahead;
    let last_index = count.saturating_sub(1);
    let index = out_index.min(last_index);
    Some(column_center_of(index, count))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct OutSpan {
    from: Option<f64>,
    to: Option<f64>,
}

fn out_span_of(
    forecast_view: ForecastView,
    runway: Option<usize>,
    range: RunwayRange,
    today_index: usize,
    count: usize,
) -> OutSpan {
    if forecast_view == ForecastView::Line {
        let share = out_share_of(runway, today_index, count);
        return OutSpan {
            from: share,
            to: share,
        };
    }
    let from = out_share_of(range.low, today_index, count);
    let to = out_share_of(range.high, today_index, count);
    OutSpan { from, to }
}

fn faded_unless(is_shown: bool) -> Look {
    if is_shown {
        return Look::new();
    }
    Look::new().opacity(0.0)
}

fn from_of(span: OutSpan) -> f64 {
    span.from.unwrap_or(0.0)
}

fn to_of(span: OutSpan) -> f64 {
    span.to.unwrap_or(1.0)
}

fn bar_style_of(span: OutSpan) -> Look {
    let from = from_of(span);
    let to = to_of(span);
    let reach = to - from;
    let from_percent = (from * 100.0) as f32;
    Look::new()
        .using(move |look, vars| look.translate_x(vars.cqw(from_percent)))
        .scale_x(reach as f32)
}

fn dot_style_of(share: f64) -> Look {
    let percent = (share * 100.0) as f32;
    Look::new().using(move |look, vars| look.translate_x(vars.cqw(percent)))
}

fn zero_style_of(zero_top: f64) -> Look {
    Look::new().translate_y(px(zero_top as f32))
}

#[derive(Clone, Debug, PartialEq)]
struct Drawing {
    scale: Scale,
    plan: Vec<f64>,
    forecast: Vec<f64>,
    futures: Vec<Vec<f64>>,
    forecast_runway: Option<usize>,
    forecast_range: RunwayRange,
    runway: Runway,
    actual_path: String,
    plan_path: String,
    forecast_path: String,
    future_paths: Vec<String>,
    today_top: f64,
    zero_top: f64,
}

fn drawing_of(actuals: &[f64], plan: &[f64], forecast: &[f64], monthly_spread: f64) -> Drawing {
    let horizon = plan.len();
    let count = actuals.len() + horizon;
    let safe_count = count.max(1);
    let today_index = actuals.len().saturating_sub(1);
    let today = actuals.last().copied().unwrap_or(0.0);
    let raw_futures = futures_of(forecast, monthly_spread);
    let floor_plan = floored_of(plan);
    let floor_forecast = floored_of(forecast);
    let futures: Vec<Vec<f64>> = raw_futures
        .iter()
        .map(|future| floored_of(future))
        .collect();
    let forecast_runway = runway_of(forecast);
    let forecast_range = runway_range_of(&raw_futures);
    let runway = runway_model_of(forecast_runway, forecast_range, horizon);
    let scale = scale_of(actuals, &floor_plan, &floor_forecast, &futures);
    let domain = scale.domain();
    let plot = Plot {
        count: safe_count,
        domain,
    };
    let start = Start {
        index: today_index,
        cash: today,
    };
    let actual_path = path_from(0, actuals, plot);
    let plan_path = ahead_path_of(start, &floor_plan, plot);
    let forecast_path = ahead_path_of(start, &floor_forecast, plot);
    let future_paths = futures
        .iter()
        .map(|future| ahead_path_of(start, future, plot))
        .collect();
    let today_top = y_of(today, domain, PLOT_HEIGHT);
    let zero_top = y_of(0.0, domain, PLOT_HEIGHT);
    Drawing {
        scale,
        plan: floor_plan,
        forecast: floor_forecast,
        futures,
        forecast_runway,
        forecast_range,
        runway,
        actual_path,
        plan_path,
        forecast_path,
        future_paths,
        today_top,
        zero_top,
    }
}

fn plan_runway_of(plan: &[f64], monthly_spread: f64) -> Runway {
    let plan_futures = futures_of(plan, monthly_spread);
    let plan_line = runway_of(plan);
    let plan_range = runway_range_of(&plan_futures);
    runway_model_of(plan_line, plan_range, plan.len())
}

#[derive(Clone, Debug, PartialEq)]
enum MonthReading {
    Past {
        label: String,
        cash: f64,
    },
    Ahead {
        label: String,
        plan: f64,
        forecast: f64,
        likely: Band,
    },
}

fn label_of(reading: &MonthReading) -> String {
    match reading {
        MonthReading::Past { label, .. } => label.clone(),
        MonthReading::Ahead { label, .. } => label.clone(),
    }
}

fn reading_at(index: usize, labels: &[String], actuals: &[f64], drawing: &Drawing) -> MonthReading {
    let label = labels.get(index).cloned().unwrap_or_default();
    let today_index = actuals.len().saturating_sub(1);
    if index <= today_index {
        let cash = actuals.get(index).copied().unwrap_or(0.0);
        return MonthReading::Past { label, cash };
    }
    let gap = index - today_index;
    let month = gap - 1;
    MonthReading::Ahead {
        label,
        plan: drawing.plan.get(month).copied().unwrap_or(0.0),
        forecast: drawing.forecast.get(month).copied().unwrap_or(0.0),
        likely: band_at(&drawing.futures, month),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    top: f64,
    color: Hsla,
}

fn spots_of(reading: &MonthReading, forecast_view: ForecastView, domain: Domain) -> Vec<Spot> {
    let (plan, forecast) = match reading {
        MonthReading::Past { cash, .. } => {
            let cash_spot = Spot {
                top: y_of(*cash, domain, PLOT_HEIGHT),
                color: cash_color(),
            };
            return vec![cash_spot];
        }
        MonthReading::Ahead { plan, forecast, .. } => (*plan, *forecast),
    };
    let plan_spot = Spot {
        top: y_of(plan, domain, PLOT_HEIGHT),
        color: plan_color(),
    };
    if forecast_view == ForecastView::Range {
        return vec![plan_spot];
    }
    let forecast_spot = Spot {
        top: y_of(forecast, domain, PLOT_HEIGHT),
        color: cash_color(),
    };
    vec![forecast_spot, plan_spot]
}

fn likely_top_of(
    reading: &MonthReading,
    forecast_view: ForecastView,
    domain: Domain,
) -> Option<f64> {
    if forecast_view == ForecastView::Line {
        return None;
    }
    let MonthReading::Ahead { likely, .. } = reading else {
        return None;
    };
    Some(y_of(likely.high, domain, PLOT_HEIGHT))
}

fn bubble_top_of(
    reading: &MonthReading,
    forecast_view: ForecastView,
    spots: &[Spot],
    domain: Domain,
) -> f64 {
    let mut tops: Vec<f64> = spots.iter().map(|spot| spot.top).collect();
    let likely_top = likely_top_of(reading, forecast_view, domain);
    if let Some(likely_top) = likely_top {
        tops.push(likely_top);
    }
    tops.into_iter().fold(f64::INFINITY, f64::min)
}

fn spoken_reading_of(reading: &MonthReading, forecast_view: ForecastView) -> String {
    let (label, plan, forecast, likely) = match reading {
        MonthReading::Past { label, cash } => {
            let cash = format_usd(*cash);
            return format!("{label}: cash {cash}");
        }
        MonthReading::Ahead {
            label,
            plan,
            forecast,
            likely,
        } => (label, *plan, *forecast, *likely),
    };
    let plan = format_usd(plan);
    if forecast_view == ForecastView::Range {
        let low = format_usd(likely.low);
        let high = format_usd(likely.high);
        return format!("{label}: likely {low} to {high}, plan {plan}");
    }
    let forecast = format_usd(forecast);
    format!("{label}: forecast {forecast}, plan {plan}")
}

fn cells_of(reading: &MonthReading) -> Vec<String> {
    match reading {
        MonthReading::Past { cash, .. } => {
            let cash = format_usd(*cash);
            vec![
                cash,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ]
        }
        MonthReading::Ahead {
            plan,
            forecast,
            likely,
            ..
        } => {
            vec![
                String::new(),
                format_usd(*plan),
                format_usd(*forecast),
                format_usd(likely.low),
                format_usd(likely.high),
            ]
        }
    }
}

fn rows_of(labels: &[String], actuals: &[f64], drawing: &Drawing) -> Vec<DataRow> {
    labels
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let row = reading_at(index, labels, actuals, drawing);
            DataRow {
                id: format!("{index}-{label}"),
                label: label.clone(),
                cells: cells_of(&row),
            }
        })
        .collect()
}

fn what_if_tone_of(is_on_plan: bool) -> Look {
    if is_on_plan {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new().text_color(theme().foreground)
}

#[derive(Clone, Debug, PartialEq)]
struct WhatIf {
    label: String,
    from_month: usize,
    monthly: f64,
    once: f64,
}

const PAST_MONTHS: usize = 6;

const HORIZON: usize = 24;

const FIRST_YEAR: usize = 2025;

const FIRST_CALENDAR_MONTH: usize = 6;

const TODAY_INDEX: usize = PAST_MONTHS - 1;

const TODAY_CALENDAR_MONTH: usize = FIRST_CALENDAR_MONTH + TODAY_INDEX;

const MONTHS_IN_YEAR: usize = 12;

const MONTH_COUNT: usize = PAST_MONTHS + HORIZON;

fn month_label_at(index: usize) -> String {
    let month = FIRST_CALENDAR_MONTH + index;
    let years_on = month / MONTHS_IN_YEAR;
    let year = FIRST_YEAR + years_on;
    let month_of_year = month % MONTHS_IN_YEAR;
    let name = SHORT_MONTH_NAMES[month_of_year];
    format!("{name} {year}")
}

fn month_labels() -> Vec<String> {
    (0..MONTH_COUNT).map(month_label_at).collect()
}

const ACTUALS: [f64; 6] = [
    3_250_000.0,
    3_090_000.0,
    2_950_000.0,
    2_790_000.0,
    2_610_000.0,
    2_400_000.0,
];

const CASH_TODAY: f64 = ACTUALS[TODAY_INDEX];

const BURN: f64 = 150_000.0;

const BURN_EASING: f64 = 1_500.0;

const MONTHLY_SPREAD: f64 = 30_000.0;

const HEAD_COST: f64 = 18_000.0;

const REVENUE: f64 = 210_000.0;

const BIGGEST_CUSTOMER: f64 = 70_000.0;

const AVERAGE_CUSTOMER: f64 = 6_000.0;

const DEFAULT_PERCENT: f64 = 10.0;

fn plan_of(cash: f64) -> Vec<f64> {
    let mut plan = Vec::new();
    let mut balance = cash;
    for month in 1..=HORIZON {
        let easing = BURN_EASING * month as f64;
        let burn = BURN - easing;
        balance -= burn;
        plan.push(balance);
    }
    plan
}

fn impact_at(what_if: &WhatIf, month: usize) -> f64 {
    let months_before = month as i64 - what_if.from_month as i64;
    let months_in = months_before + 1;
    if months_in <= 0 {
        return 0.0;
    }
    let flow = what_if.monthly * months_in as f64;
    flow + what_if.once
}

fn forecast_of(what_if: Option<&WhatIf>) -> Vec<f64> {
    let plan = plan_of(CASH_TODAY);
    let Some(what_if) = what_if else {
        return plan;
    };
    plan.iter()
        .enumerate()
        .map(|(index, balance)| {
            let month = index + 1;
            let impact = impact_at(what_if, month);
            balance + impact
        })
        .collect()
}

const CALENDAR_MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

const NUMBER_WORDS: [(&str, f64); 12] = [
    ("a", 1.0),
    ("an", 1.0),
    ("one", 1.0),
    ("two", 2.0),
    ("three", 3.0),
    ("four", 4.0),
    ("five", 5.0),
    ("six", 6.0),
    ("seven", 7.0),
    ("eight", 8.0),
    ("nine", 9.0),
    ("ten", 10.0),
];

const COUNT_NAMES: [&str; 11] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];

const AMOUNT_UNITS: [(&str, f64); 4] = [
    ("k", 1_000.0),
    ("m", 1_000_000.0),
    ("thousand", 1_000.0),
    ("million", 1_000_000.0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct RoleName {
    one: &'static str,
    many: &'static str,
}

const PEOPLE: RoleName = RoleName {
    one: "person",
    many: "people",
};

const ROLES: [RoleName; 6] = [
    RoleName {
        one: "engineer",
        many: "engineers",
    },
    RoleName {
        one: "developer",
        many: "developers",
    },
    RoleName {
        one: "designer",
        many: "designers",
    },
    RoleName {
        one: "marketer",
        many: "marketers",
    },
    RoleName {
        one: "salesperson",
        many: "salespeople",
    },
    PEOPLE,
];

const PRICE_WORDS: [&str; 3] = ["price", "prices", "pricing"];

const PRICE_DOWN_WORDS: [&str; 6] = ["lower", "cut", "drop", "reduce", "down", "discount"];

const HIRE_WORDS: [&str; 6] = ["hire", "hiring", "add", "adding", "recruit", "onboard"];

const LOSS_WORDS: [&str; 5] = ["lose", "losing", "lost", "churn", "churns"];

const WIN_WORDS: [&str; 6] = ["win", "winning", "sign", "signing", "land", "landing"];

const CUSTOMER_WORDS: [&str; 4] = ["customer", "customers", "client", "clients"];

const BIGGEST_WORDS: [&str; 5] = ["biggest", "largest", "top", "main", "big"];

const CUT_WORDS: [&str; 6] = ["cut", "cutting", "reduce", "reducing", "trim", "save"];

const SPEND_WORDS: [&str; 8] = [
    "spend",
    "spending",
    "cost",
    "costs",
    "burn",
    "budget",
    "ads",
    "marketing",
];

const FUNDING_WORDS: [&str; 5] = ["raise", "raising", "funding", "round", "loan"];

fn is_digit_at(characters: &[char], index: usize) -> bool {
    characters.get(index).is_some_and(char::is_ascii_digit)
}

fn is_letter_at(characters: &[char], index: usize) -> bool {
    characters.get(index).is_some_and(char::is_ascii_lowercase)
}

fn is_word_character(character: &char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_underscore = *character == '_';
    is_alphanumeric || is_underscore
}

fn figure_end_at(characters: &[char], start: usize) -> Option<usize> {
    if !is_digit_at(characters, start) {
        return None;
    }
    let mut end = start;
    while is_digit_at(characters, end) {
        end += 1;
    }
    let has_point = characters.get(end) == Some(&'.');
    let has_decimals = is_digit_at(characters, end + 1);
    if has_point && has_decimals {
        end += 1;
        while is_digit_at(characters, end) {
            end += 1;
        }
    }
    Some(end)
}

fn letters_end_at(characters: &[char], start: usize) -> usize {
    let mut end = start;
    while is_letter_at(characters, end) {
        end += 1;
    }
    end
}

fn token_end_at(characters: &[char], start: usize) -> Option<usize> {
    let letters_end = letters_end_at(characters, start);
    if letters_end > start {
        return Some(letters_end);
    }
    figure_end_at(characters, start)
}

fn text_between(characters: &[char], start: usize, end: usize) -> String {
    characters[start..end].iter().collect()
}

fn words_in(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < characters.len() {
        let end = token_end_at(&characters, index);
        let Some(end) = end else {
            index += 1;
            continue;
        };
        tokens.push(text_between(&characters, index, end));
        index = end;
    }
    tokens
}

fn has_any(tokens: &[String], candidates: &[&str]) -> bool {
    tokens
        .iter()
        .any(|token| candidates.contains(&token.as_str()))
}

fn number_of(text: &str) -> f64 {
    text.parse::<f64>().unwrap_or(f64::NAN)
}

fn count_of(token: Option<&String>) -> Option<f64> {
    let token = token?;
    let named = NUMBER_WORDS.iter().find(|(word, _)| word == token);
    if let Some((_, count)) = named {
        return Some(*count);
    }
    let digits = number_of(token);
    let is_whole = digits.fract() == 0.0;
    let is_positive = digits > 0.0;
    let is_count = is_whole && is_positive;
    if is_count {
        return Some(digits);
    }
    None
}

fn token_before(tokens: &[String], index: usize, distance: usize) -> Option<&String> {
    let before = index.checked_sub(distance)?;
    tokens.get(before)
}

fn count_before(tokens: &[String], index: usize) -> f64 {
    let nearest = count_of(token_before(tokens, index, 1));
    if let Some(nearest) = nearest {
        return nearest;
    }
    let further = count_of(token_before(tokens, index, 2));
    if let Some(further) = further {
        return further;
    }
    1.0
}

fn count_name_of(count: f64) -> String {
    let name = COUNT_NAMES.get(count as usize);
    if let Some(name) = name {
        return name.to_string();
    }
    js_number(count)
}

fn count_title_of(count: f64) -> String {
    let name = count_name_of(count);
    let mut characters = name.chars();
    let first = characters.next();
    let Some(first) = first else {
        return name;
    };
    let capital = first.to_uppercase();
    let rest: String = characters.collect();
    format!("{capital}{rest}")
}

fn calendar_month_of(token: &str) -> Option<usize> {
    let is_long_enough = token.chars().count() >= 3;
    if !is_long_enough {
        return None;
    }
    CALENDAR_MONTHS
        .iter()
        .position(|name| name.starts_with(token))
}

fn months_ahead_of(calendar_month: usize) -> usize {
    let shifted = calendar_month as i64 - TODAY_CALENDAR_MONTH as i64;
    let wrapped = shifted + MONTHS_IN_YEAR as i64;
    let ahead = wrapped % MONTHS_IN_YEAR as i64;
    if ahead == 0 {
        return MONTHS_IN_YEAR;
    }
    ahead as usize
}

fn start_month_of(tokens: &[String]) -> usize {
    for token in tokens {
        let calendar_month = calendar_month_of(token);
        if let Some(calendar_month) = calendar_month {
            return months_ahead_of(calendar_month);
        }
    }
    let months_index = tokens.iter().position(|token| token == "months");
    let count_token = months_index.and_then(|index| token_before(tokens, index, 1));
    let count = count_of(count_token);
    if let Some(count) = count {
        let months = clamp(count, 1.0, HORIZON as f64);
        return months as usize;
    }
    1
}

fn month_label_of(from_month: usize) -> String {
    let index = TODAY_INDEX + from_month;
    if index >= MONTH_COUNT {
        return String::new();
    }
    month_label_at(index)
}

fn starts_with_at(characters: &[char], index: usize, word: &str) -> bool {
    let rest = characters.get(index..).unwrap_or_default();
    let wanted: Vec<char> = word.chars().collect();
    rest.starts_with(&wanted)
}

fn after_space(characters: &[char], index: usize) -> usize {
    if characters.get(index) == Some(&' ') {
        return index + 1;
    }
    index
}

fn percent_at(characters: &[char], start: usize) -> Option<f64> {
    let end = figure_end_at(characters, start)?;
    let after = after_space(characters, end);
    let is_sign = starts_with_at(characters, after, "%");
    let is_word = starts_with_at(characters, after, "percent");
    let is_percent = is_sign || is_word;
    if !is_percent {
        return None;
    }
    let figure = text_between(characters, start, end);
    Some(number_of(&figure))
}

fn percent_in(text: &str) -> Option<f64> {
    let characters: Vec<char> = text.chars().collect();
    (0..characters.len()).find_map(|start| percent_at(&characters, start))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct AmountMatch {
    figure: f64,
    unit: Option<f64>,
}

fn unit_at(characters: &[char], index: usize) -> Option<(&'static str, f64)> {
    let unit = AMOUNT_UNITS
        .iter()
        .find(|(word, _)| starts_with_at(characters, index, word));
    unit.copied()
}

fn signed_amount_at(characters: &[char], start: usize) -> Option<AmountMatch> {
    if characters.get(start) != Some(&'$') {
        return None;
    }
    let figure_start = after_space(characters, start + 1);
    let end = figure_end_at(characters, figure_start)?;
    let figure_text = text_between(characters, figure_start, end);
    let unit_start = after_space(characters, end);
    let unit = unit_at(characters, unit_start);
    let unit = unit.map(|(_, size)| size);
    let figure = number_of(&figure_text);
    Some(AmountMatch { figure, unit })
}

fn is_boundary_at(characters: &[char], index: usize) -> bool {
    let next = characters.get(index);
    !next.is_some_and(is_word_character)
}

fn bounded_unit_at(characters: &[char], index: usize) -> Option<f64> {
    let unit = AMOUNT_UNITS.iter().find(|(word, _)| {
        let is_there = starts_with_at(characters, index, word);
        let end = index + word.chars().count();
        let ends_word = is_boundary_at(characters, end);
        is_there && ends_word
    });
    unit.map(|(_, size)| *size)
}

fn unit_amount_at(characters: &[char], start: usize) -> Option<AmountMatch> {
    let end = figure_end_at(characters, start)?;
    let unit_start = after_space(characters, end);
    let unit = bounded_unit_at(characters, unit_start)?;
    let figure_text = text_between(characters, start, end);
    let figure = number_of(&figure_text);
    Some(AmountMatch {
        figure,
        unit: Some(unit),
    })
}

fn amount_match_of(text: &str) -> Option<AmountMatch> {
    let characters: Vec<char> = text.chars().collect();
    let mut places = 0..characters.len();
    let signed = places
        .clone()
        .find_map(|start| signed_amount_at(&characters, start));
    if signed.is_some() {
        return signed;
    }
    places.find_map(|start| unit_amount_at(&characters, start))
}

fn amount_in(text: &str) -> Option<f64> {
    let found = amount_match_of(text)?;
    let unit = found.unit.unwrap_or(1.0);
    Some(found.figure * unit)
}

fn sign_of(is_down: bool) -> f64 {
    if is_down {
        return -1.0;
    }
    1.0
}

fn way_of(is_down: bool) -> &'static str {
    if is_down {
        return "down";
    }
    "up"
}

#[derive(Clone)]
struct Sentence {
    text: String,
    tokens: Vec<String>,
}

fn price_change_of(sentence: &Sentence) -> Option<WhatIf> {
    let tokens = &sentence.tokens;
    let is_about_prices = has_any(tokens, &PRICE_WORDS);
    if !is_about_prices {
        return None;
    }
    let percent = percent_in(&sentence.text).unwrap_or(DEFAULT_PERCENT);
    let is_down = has_any(tokens, &PRICE_DOWN_WORDS);
    let share = percent / 100.0;
    let change = REVENUE * share;
    let sign = sign_of(is_down);
    let from_month = start_month_of(tokens);
    let way = way_of(is_down);
    let month = month_label_of(from_month);
    let amount = format_usd(change);
    let percent_text = js_number(percent);
    Some(WhatIf {
        label: format!("Prices {way} {percent_text}% from {month}, {amount} a month"),
        from_month,
        monthly: sign * change,
        once: 0.0,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FoundRole {
    role: RoleName,
    index: usize,
}

fn is_role(role: &RoleName, token: &str) -> bool {
    let is_one = role.one == token;
    let is_many = role.many == token;
    is_one || is_many
}

fn role_in(tokens: &[String]) -> Option<FoundRole> {
    for (index, token) in tokens.iter().enumerate() {
        let role = ROLES.iter().find(|candidate| is_role(candidate, token));
        if let Some(role) = role {
            return Some(FoundRole { role: *role, index });
        }
    }
    None
}

fn count_after_hire(tokens: &[String]) -> f64 {
    let hire_index = tokens
        .iter()
        .position(|token| HIRE_WORDS.contains(&token.as_str()));
    let after_index = hire_index.map_or(0, |index| index + 1);
    let after = tokens.get(after_index..).unwrap_or_default();
    for token in after {
        let count = count_of(Some(token));
        if let Some(count) = count {
            return count;
        }
    }
    1.0
}

fn hire_of(sentence: &Sentence) -> Option<WhatIf> {
    let tokens = &sentence.tokens;
    let is_hiring = has_any(tokens, &HIRE_WORDS);
    if !is_hiring {
        return None;
    }
    let found = role_in(tokens);
    let role = found.map_or(PEOPLE, |found| found.role);
    let mut count = count_after_hire(tokens);
    if let Some(found) = found {
        count = count_before(tokens, found.index);
    }
    let cost = count * HEAD_COST;
    let from_month = start_month_of(tokens);
    let who = count_title_of(count);
    let noun = noun_of(count, role.one, role.many);
    let month = month_label_of(from_month);
    let amount = format_usd(cost);
    Some(WhatIf {
        label: format!("{who} {noun} from {month}, {amount} a month"),
        from_month,
        monthly: -cost,
        once: 0.0,
    })
}

fn big_customer_of(is_loss: bool) -> &'static str {
    if is_loss {
        return "Biggest customer";
    }
    "A big customer"
}

#[derive(Clone)]
struct Customers {
    amount: f64,
    name: String,
}

fn customers_of(tokens: &[String], is_loss: bool) -> Customers {
    let is_biggest = has_any(tokens, &BIGGEST_WORDS);
    if is_biggest {
        return Customers {
            amount: BIGGEST_CUSTOMER,
            name: big_customer_of(is_loss).to_string(),
        };
    }
    let customer_index = tokens
        .iter()
        .position(|token| CUSTOMER_WORDS.contains(&token.as_str()));
    let count = customer_index.map_or(1.0, |index| count_before(tokens, index));
    let amount = count * AVERAGE_CUSTOMER;
    let who = count_title_of(count);
    let noun = noun_of(count, "customer", "customers");
    Customers {
        amount,
        name: format!("{who} {noun}"),
    }
}

fn outcome_of(is_loss: bool) -> &'static str {
    if is_loss {
        return "lost";
    }
    "won"
}

fn customer_change_of(sentence: &Sentence) -> Option<WhatIf> {
    let tokens = &sentence.tokens;
    let is_about_customers = has_any(tokens, &CUSTOMER_WORDS);
    let is_loss = has_any(tokens, &LOSS_WORDS);
    let is_win = has_any(tokens, &WIN_WORDS);
    let is_change = is_loss || is_win;
    let is_customer_change = is_about_customers && is_change;
    if !is_customer_change {
        return None;
    }
    let customers = customers_of(tokens, is_loss);
    let sign = sign_of(is_loss);
    let from_month = start_month_of(tokens);
    let month = month_label_of(from_month);
    let amount = format_usd(customers.amount);
    let outcome = outcome_of(is_loss);
    let name = customers.name;
    Some(WhatIf {
        label: format!("{name} {outcome} from {month}, {amount} a month"),
        from_month,
        monthly: sign * customers.amount,
        once: 0.0,
    })
}

fn saving_of(text: &str) -> f64 {
    let amount = amount_in(text);
    if let Some(amount) = amount {
        return amount;
    }
    let percent = percent_in(text).unwrap_or(DEFAULT_PERCENT);
    let share = percent / 100.0;
    BURN * share
}

fn spending_cut_of(sentence: &Sentence) -> Option<WhatIf> {
    let tokens = &sentence.tokens;
    let is_cut = has_any(tokens, &CUT_WORDS);
    let is_about_spending = has_any(tokens, &SPEND_WORDS);
    let is_spending_cut = is_cut && is_about_spending;
    if !is_spending_cut {
        return None;
    }
    let saving = saving_of(&sentence.text);
    let from_month = start_month_of(tokens);
    let month = month_label_of(from_month);
    let amount = format_usd(saving);
    Some(WhatIf {
        label: format!("Spending down {amount} a month from {month}"),
        from_month,
        monthly: saving,
        once: 0.0,
    })
}

fn funding_of(sentence: &Sentence) -> Option<WhatIf> {
    let tokens = &sentence.tokens;
    let is_funding = has_any(tokens, &FUNDING_WORDS);
    if !is_funding {
        return None;
    }
    let amount = amount_in(&sentence.text)?;
    let from_month = start_month_of(tokens);
    let month = month_label_of(from_month);
    let figure = format_usd(amount);
    Some(WhatIf {
        label: format!("{figure} raised in {month}"),
        from_month,
        monthly: 0.0,
        once: amount,
    })
}

type Rule = fn(&Sentence) -> Option<WhatIf>;

const RULES: [Rule; 5] = [
    price_change_of,
    hire_of,
    customer_change_of,
    spending_cut_of,
    funding_of,
];

const MAX_SENTENCE_LENGTH: usize = 200;

fn what_if_of(words: &str) -> Option<WhatIf> {
    let lowered = words.to_lowercase();
    let text: String = lowered.chars().take(MAX_SENTENCE_LENGTH).collect();
    let tokens = words_in(&text);
    let sentence = Sentence { text, tokens };
    RULES.iter().find_map(|rule| rule(&sentence))
}

const SUGGESTIONS: [&str; 3] = [
    "Hire two engineers in March",
    "Lose our biggest customer",
    "Raise prices 10% in May",
];

const NOT_UNDERSTOOD: &str =
    "Not understood. Try a hire, a customer lost or won, a price change, a spending cut or a raise";

const RESTING_TEXT: &str = "hire two engineers in March";

const DEMO_TEXT: &str = "lose our biggest customer";

const TRY: &str = "try";

fn roll_word_of(word: &RunwayWord) -> WordRollWord {
    let text = word_text_of(word);
    match *word {
        RunwayWord::Figure { key, months } => {
            let value = months.value as f64;
            let suffix = plus_of(months).map(str::to_string);
            WordRollWord::node(
                key,
                text,
                MotionNumber::new()
                    .value(value)
                    .when_some(suffix, |parent, suffix| parent.suffix(suffix))
                    .into_any_element(),
            )
        }
        RunwayWord::To => WordRollWord::node(
            "to",
            text,
            div().look(unit_look()).child("to").into_any_element(),
        ),
        RunwayWord::Unit(months) => {
            let unit = unit_of(months);
            WordRollWord::node(
                "unit",
                text,
                div().look(unit_look()).child(unit).into_any_element(),
            )
        }
    }
}

struct OutMarks {
    key: Key,
    out_span: OutSpan,
    zero_top: f64,
}

component!(OutMarks);

impl OutMarks {
    #[track_caller]
    pub fn new(out_span: OutSpan) -> Self {
        Self {
            key: Key::here(),
            out_span,
            zero_top: 0.0,
        }
    }

    pub fn zero_top(mut self, zero_top: f64) -> Self {
        self.zero_top = zero_top;
        self
    }
}

impl RenderOnce for OutMarks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            out_span, zero_top, ..
        } = self;

        let has_from = out_span.from.is_some();
        let has_to = out_span.to.is_some();
        let bar_looks = cn([out_bar_look(), glide_look(), faded_unless(has_from)]);
        let from_looks = cn([out_dot_look(), glide_look(), faded_unless(has_from)]);
        let to_looks = cn([out_dot_look(), glide_look(), faded_unless(has_to)]);
        div()
            .look(cn([
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .h_0(),
                zero_style_of(zero_top),
            ]))
            .data("aria-hidden", true)
            .child(div().look(cn([bar_looks, bar_style_of(out_span)])))
            .child(div().look(cn([from_looks, dot_style_of(from_of(out_span))])))
            .child(div().look(cn([to_looks, dot_style_of(to_of(out_span))])))
    }
}

struct ReadoutLines {
    key: Key,
    reading: MonthReading,
    forecast_view: ForecastView,
}

roots!(ReadoutLines);

impl ReadoutLines {
    #[track_caller]
    pub fn new(reading: MonthReading, forecast_view: ForecastView) -> Self {
        Self {
            key: Key::here(),
            reading,
            forecast_view,
        }
    }
}

impl RenderRoots for ReadoutLines {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            reading,
            forecast_view,
            ..
        } = self;

        let (plan, forecast, likely) = match reading {
            MonthReading::Past { cash, .. } => {
                let cash = format_usd(cash);
                return Roots::new().child(
                    ReadoutRow::new()
                        .value(cash)
                        .name("Cash")
                        .color(cash_color()),
                );
            }
            MonthReading::Ahead {
                plan,
                forecast,
                likely,
                ..
            } => (plan, forecast, likely),
        };
        let plan = format_usd(plan);
        if forecast_view == ForecastView::Range {
            let low = format_usd(likely.low);
            let high = format_usd(likely.high);
            return Roots::new()
                .child(
                    html::inline()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child("Likely ")
                        .child(div().look(figure_text_look()).child(low))
                        .child(" to ")
                        .child(div().look(figure_text_look()).child(high)),
                )
                .child(
                    ReadoutRow::new()
                        .value(plan)
                        .name("Plan")
                        .color(plan_color()),
                );
        }
        let forecast = format_usd(forecast);
        Roots::new()
            .child(
                ReadoutRow::new()
                    .value(forecast)
                    .name("Forecast")
                    .color(cash_color()),
            )
            .child(
                ReadoutRow::new()
                    .value(plan)
                    .name("Plan")
                    .color(plan_color()),
            )
    }
}

struct WhatIfLine {
    key: Key,
    what_if: Option<String>,
    on_clear: Callback<()>,
}

component!(WhatIfLine);

impl WhatIfLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            what_if: None,
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn what_if(mut self, what_if: impl Into<String>) -> Self {
        self.what_if = Some(what_if.into());
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for WhatIfLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            what_if, on_clear, ..
        } = self;

        let is_on_plan = what_if.is_none();
        let text = what_if.unwrap_or_else(|| ON_PLAN.to_string());
        let tone = what_if_tone_of(is_on_plan);
        let looks = cn([
            Look::new()
                .min_w_0()
                .text_xs()
                .line_height(rems(1.0))
                .transition(Moves::COLORS, 200, Curve::Default),
            tone,
        ]);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_7()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_x_3()
                    .gap_y_1(),
            )
            .child(div().look(looks).child(WrappingRoll::new().text(text)))
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0(),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(is_on_plan)
                    .on_click(move |_| on_clear.call(()))
                    .child("Back to plan"),
            )
    }
}

struct ForecastWhatIf {
    key: Key,
    title: String,
    labels: Vec<String>,
    actuals: Vec<f64>,
    plan: Vec<f64>,
    forecast: Vec<f64>,
    monthly_spread: f64,
    forecast_view: ForecastView,
    on_view_change: Callback<ForecastView>,
    what_if: Option<String>,
    on_clear: Callback<()>,
    question: String,
    on_question_change: Callback<String>,
    on_ask: Callback<String>,
    suggestions: Vec<&'static str>,
    hint: Option<String>,
    is_try_pressed: bool,
}

component!(ForecastWhatIf);

impl ForecastWhatIf {
    #[track_caller]
    pub fn new(
        labels: Vec<String>,
        actuals: Vec<f64>,
        plan: Vec<f64>,
        forecast: Vec<f64>,
        forecast_view: ForecastView,
        suggestions: Vec<&'static str>,
    ) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            labels,
            actuals,
            plan,
            forecast,
            monthly_spread: 0.0,
            forecast_view,
            on_view_change: Callback::new(|_| {}),
            what_if: None,
            on_clear: Callback::new(|_| {}),
            question: String::new(),
            on_question_change: Callback::new(|_| {}),
            on_ask: Callback::new(|_| {}),
            suggestions,
            hint: None,
            is_try_pressed: false,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn monthly_spread(mut self, monthly_spread: f64) -> Self {
        self.monthly_spread = monthly_spread;
        self
    }

    pub fn on_view_change(mut self, on_view_change: impl Fn(ForecastView) + 'static) -> Self {
        self.on_view_change = Callback::new(on_view_change);
        self
    }

    pub fn what_if(mut self, what_if: impl Into<String>) -> Self {
        self.what_if = Some(what_if.into());
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }

    pub fn question(mut self, question: impl Into<String>) -> Self {
        self.question = question.into();
        self
    }

    pub fn on_question_change(mut self, on_question_change: impl Fn(String) + 'static) -> Self {
        self.on_question_change = Callback::new(on_question_change);
        self
    }

    pub fn on_ask(mut self, on_ask: impl Fn(String) + 'static) -> Self {
        self.on_ask = Callback::new(on_ask);
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn is_try_pressed(mut self, is_try_pressed: bool) -> Self {
        self.is_try_pressed = is_try_pressed;
        self
    }
}

impl RenderOnce for ForecastWhatIf {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            labels,
            actuals,
            plan,
            forecast,
            monthly_spread,
            forecast_view,
            on_view_change,
            what_if,
            on_clear,
            question,
            on_question_change,
            on_ask,
            suggestions,
            hint,
            is_try_pressed,
            ..
        } = self;

        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let has_acted = use_signal(window, cx, || false);
        let horizon = plan.len();
        let count = actuals.len() + horizon;
        let safe_count = count.max(1);
        let last_index = count.saturating_sub(1);
        let today_index = actuals.len().saturating_sub(1);
        let has_what_if = what_if.is_some();
        let drawing = drawing_of(&actuals, &plan, &forecast, monthly_spread);
        let plan_runway = plan_runway_of(&plan, monthly_spread);
        let runway = drawing.runway;
        let domain = drawing.scale.domain();
        let today_share = column_center_of(today_index, safe_count);
        let out_span = out_span_of(
            forecast_view,
            drawing.forecast_runway,
            drawing.forecast_range,
            today_index,
            safe_count,
        );
        let words = runway_words_of(forecast_view, runway);
        let runway_text = spoken_words_of(&words);
        let roll_words: Vec<WordRollWord> = words.iter().map(roll_word_of).collect();
        let lead = lead_of(forecast_view, runway) as f64;
        let comparison = comparison_of(forecast_view, has_what_if, plan_runway);
        let sentence = format!("Runway {runway_text}, {comparison}");
        let reading = use_reading(window, cx, count, last_index, None, None);
        let shown_index = reading.shown_index();
        let shown = reading_at(shown_index, &labels, &actuals, &drawing);
        let shown_label = label_of(&shown);
        let spots = spots_of(&shown, forecast_view, domain);
        let bubble_top = bubble_top_of(&shown, forecast_view, &spots, domain);
        let said_reading = spoken_reading_of(&shown, forecast_view);
        let spoken_reading = reading_aloud(reading.is_reading_by_keys(), said_reading);
        let readout_ratio = column_center_of(shown_index, safe_count);
        let can_try = !question.trim().is_empty();
        let said = hint.clone().unwrap_or_else(|| sentence.clone());
        let is_demonstrating = !has_acted();
        let spoken = spoken_unless(is_demonstrating, &said).to_string();
        let first_label = labels.first().cloned().unwrap_or_default();
        let today_label = labels.get(today_index).cloned().unwrap_or_default();
        let last_label = labels.get(last_index).cloned().unwrap_or_default();
        let summary = format!(
            "Cash from {first_label} to {today_label}, then the plan and the forecast to {last_label}. {sentence}."
        );
        let rows = rows_of(&labels, &actuals, &drawing);
        let axis_labels = position_labels_of(&labels, plot_width.width(), Some(today_index));
        let ask_by_hand = use_callback(window, cx, {
            let has_acted = has_acted.clone();
            move |text: String| {
                has_acted.set(true);
                on_ask.call(text);
            }
        });
        let clear_by_hand = use_callback(window, cx, {
            let has_acted = has_acted.clone();
            move |()| {
                has_acted.set(true);
                on_clear.call(());
            }
        });
        let change_view_by_hand = use_callback(window, cx, move |value: String| {
            has_acted.set(true);
            on_view_change.call(view_of_value(&value));
        });
        let tick_format = use_callback(window, cx, format_usd);
        let plot_label = format!("{title}. Use the arrow keys to read each month.");
        let caption = title.clone();
        let future_tone = future_tone_of(forecast_view);
        let future_look = cn([
            future_stroke_look(),
            Look::new().transition(Moves::OPACITY, 300, Curve::Default),
            future_tone,
        ]);
        let forecast_shown = shown_in(forecast_view, ForecastView::Line);
        let forecast_look = cn([
            line_stroke_look(),
            forecast_dash_look(),
            Look::new().transition(Moves::OPACITY, 200, Curve::Default),
            forecast_shown,
        ]);
        let actual_look = cn([line_stroke_look(), Look::new().stroke(theme().primary)]);
        let plan_style = Look::new().stroke(plan_color());
        ChartCard::new()
            .look(Look::new().w_full())
            .title(title)
            .note("Illustrative")
            .summary(summary)
            .actions(
                Segments::new()
                    .value(value_of_view(forecast_view))
                    .segments(views())
                    .on_value_change(move |event| change_view_by_hand.call(event))
                    .label("How to draw the forecast")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        QuestionForm::new()
                            .value(question)
                            .on_value_change(move |event| on_question_change.call(event))
                            .on_submit({
                                let ask_by_hand = ask_by_hand.clone();
                                move |event| ask_by_hand.call(event)
                            })
                            .label("A what-if to try, in plain words")
                            .placeholder("What if we raise $1M in June?")
                            .submit_label("Try")
                            .is_submit_disabled(!can_try)
                            .is_submit_pressed(is_try_pressed)
                            .when_some(hint, |parent, hint| parent.hint(hint)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_1p5())
                            .role(Role::Group)
                            .aria_label("What-ifs to try")
                            .children(suggestions.into_iter().map(|suggestion| {
                                ChipButton::new()
                                    .key(suggestion)
                                    .on_click({
                                        let ask_by_hand = ask_by_hand.clone();
                                        let suggestion = suggestion;
                                        move |()| ask_by_hand.call(suggestion.to_string())
                                    })
                                    .child(suggestion)
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        WhatIfLine::new()
                            .when_some(what_if, |parent, what_if| parent.what_if(what_if))
                            .on_clear(move |event| clear_by_hand.call(event)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(WordRoll::new().words(roll_words).value(lead)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WrappingRoll::new().text(comparison)),
                    ),
            )
            .child(
                PlotFrame::new(
                    drawing.scale.clone(),
                    move |event| tick_format.call(event),
                    axis_labels,
                    plot_width,
                    reading.clone(),
                )
                .label(plot_label)
                .height(PLOT_HEIGHT)
                .child(
                    PathLayer::new()
                        .height(PLOT_HEIGHT)
                        .children(drawing.future_paths.iter().enumerate().map(|(rank, path)| {
                            MorphPath::new()
                                .key(rank)
                                .look(future_look.clone())
                                .d(future_shape_of(forecast_view, path, &drawing.forecast_path)
                                    .to_string())
                        }))
                        .child(
                            MorphPath::new()
                                .look(cn([line_stroke_look(), plan_style]))
                                .d(drawing.plan_path.clone()),
                        )
                        .child(
                            MorphPath::new()
                                .look(forecast_look)
                                .d(drawing.forecast_path.clone()),
                        )
                        .child(
                            MorphPath::new()
                                .look(actual_look)
                                .d(drawing.actual_path.clone()),
                        ),
                )
                .child(TodayMark::new().ratio(today_share).top(drawing.today_top))
                .child(OutMarks::new(out_span).zero_top(drawing.zero_top))
                .child(
                    Readout::new()
                        .ratio(readout_ratio)
                        .top(bubble_top)
                        .is_visible(reading.is_active())
                        .is_gliding(reading.is_gliding())
                        .marks(
                            Roots::new()
                                .children(spots.into_iter().enumerate().map(|(index, spot)| {
                                    ReadoutDot::new().color(spot.color).key(index).top(spot.top)
                                }))
                                .into_any_element(),
                        )
                        .child(ReadoutTitle::new().child(shown_label))
                        .children(ReadoutLines::new(shown, forecast_view).roots(window, cx)),
                ),
            )
            .child(Legend::new(legend()).label("What the lines are"))
            .child(LiveRegion::new().message(spoken))
            .child(LiveRegion::new().message(spoken_reading))
            .child(DataTable::new(table_columns(), rows).caption(caption))
    }
}

pub struct Chart16 {
    key: Key,
}

component!(Chart16);
ndekoui_gpui::default_new!(Chart16);

#[allow(dead_code)]
impl Chart16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let forecast_view = use_signal(window, cx, || ForecastView::Line);
        let what_if = use_signal(window, cx, || what_if_of(RESTING_TEXT));
        let question = use_signal(window, cx, String::new);
        let hint = use_signal(window, cx, || None::<String>);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let forecast = forecast_of(what_if.read().as_ref());
        let what_if_label = what_if.read().as_ref().map(|what_if| what_if.label.clone());
        let try_what_if = {
            let hint = hint.clone();
            let question = question.clone();
            let what_if = what_if.clone();
            move |text: &str| {
                let next = what_if_of(text);
                let Some(next) = next else {
                    hint.set(Some(NOT_UNDERSTOOD.to_string()));
                    return;
                };
                hint.set(None);
                question.set(String::new());
                what_if.set(Some(next));
            }
        };
        let change_question = {
            let hint = hint.clone();
            let question = question.clone();
            move |text: String| {
                hint.set(None);
                question.set(text);
            }
        };
        let back_to_plan = {
            let hint = hint.clone();
            let what_if = what_if.clone();
            move |()| {
                hint.set(None);
                what_if.set(None);
            }
        };
        let reset_demo = {
            let forecast_view = forecast_view.clone();
            let hint = hint.clone();
            let question = question.clone();
            move || {
                forecast_view.set(ForecastView::Line);
                what_if.set(what_if_of(RESTING_TEXT));
                question.set(String::new());
                hint.set(None);
            }
        };
        let write_question = {
            let question = question.clone();
            move |text: String| question.set(text)
        };
        let typing = TypingOptions {
            start_after: 1200.0,
            ..TypingOptions::default()
        };
        let press_lead = PRESS_LEAD_MS as f64;
        let mut steps = vec![
            AutoplayStep::new(1600.0, {
                let forecast_view = forecast_view.clone();
                move || forecast_view.set(ForecastView::Range)
            }),
            AutoplayStep::new(3000.0, {
                let forecast_view = forecast_view.clone();
                move || forecast_view.set(ForecastView::Line)
            }),
        ];
        steps.extend(typing_steps(DEMO_TEXT, write_question, typing));
        steps.push(AutoplayStep::new(420.0, {
            let press = press.clone();
            move || press.call(TRY)
        }));
        steps.push(AutoplayStep::new(press_lead, {
            let try_what_if = try_what_if.clone();
            move || try_what_if(DEMO_TEXT)
        }));
        steps.push(AutoplayStep::new(2600.0, {
            let forecast_view = forecast_view.clone();
            move || {
                forecast_view.set(ForecastView::Range);
            }
        }));
        steps.push(AutoplayStep::new(3000.0, {
            let forecast_view = forecast_view.clone();
            move || {
                forecast_view.set(ForecastView::Line);
            }
        }));
        steps.extend(typing_steps(RESTING_TEXT, write_question, typing));
        steps.push(AutoplayStep::new(420.0, move || press.call(TRY)));
        steps.push(AutoplayStep::new(press_lead, {
            let try_what_if = try_what_if.clone();
            move || try_what_if(RESTING_TEXT)
        }));
        steps.push(AutoplayStep::new(2000.0, hold));
        let options = AutoplayOptions::new()
            .loop_after(1200.0)
            .on_reset(reset_demo);
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let is_try_pressed = pressed() == Some(TRY);
        let change_view = {
            let forecast_view = forecast_view.clone();
            move |next: ForecastView| forecast_view.set(next)
        };
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(31.0))
                    .w_full()
                    .max_w(rems(36.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ForecastWhatIf::new(
                    month_labels(),
                    ACTUALS.to_vec(),
                    plan_of(CASH_TODAY),
                    forecast,
                    forecast_view(),
                    SUGGESTIONS.to_vec(),
                )
                .title("Cash runway")
                .monthly_spread(MONTHLY_SPREAD)
                .on_view_change(change_view)
                .when_some(what_if_label, |parent, what_if| parent.what_if(what_if))
                .on_clear(back_to_plan)
                .question(question())
                .on_question_change(change_question)
                .on_ask(move |text: String| try_what_if(&text))
                .when_some(hint(), |parent, hint| parent.hint(hint))
                .is_try_pressed(is_try_pressed),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
