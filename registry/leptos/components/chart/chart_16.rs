use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::axis::{TickFormat, position_labels_of};
use super::parts::chart_card::ChartCard;
use super::parts::chip_button::ChipButton;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::{SHORT_MONTH_NAMES, format_usd, js_number, js_round, noun_of};
use super::parts::legend::{Legend, LegendEntry};
use super::parts::morph_path::{LINE_STROKE, MorphPath};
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
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps,
};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

/// One line for the forecast, or a swarm of the futures it could become.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ForecastView {
    Line,
    Range,
}

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 420.0;

/// How many likely futures the range is read from, and the share of them left out at each end.
const FUTURE_COUNT: usize = 30;

const TAIL_SHARE: f64 = 0.1;

/// The part of a future's spread that is surprise from month to month; the rest is a drift that
/// builds up.
const SURPRISE_SHARE: f64 = 0.4;

/// Spreads the seeds of the futures over the whole range of the generator, so no two of them start
/// alike.
const SEED_STEP: u32 = 2_654_435_761;

const CASH_COLOR: &str = "var(--primary)";

const PLAN_COLOR: &str = "color-mix(in oklab, var(--foreground) 35%, transparent)";

const FORECAST_DASH: &str = "stroke-primary [stroke-dasharray:5_5]";

const FUTURE_STROKE: &str =
    "stroke-primary fill-none stroke-1 [stroke-linecap:round] [stroke-linejoin:round]";

const GLIDE: &str = "transition-[transform,opacity] duration-300 ease-(--ease-out-strong)";

const OUT_DOT: &str =
    "bg-primary ring-card absolute top-0 left-0 size-2.5 -translate-1/2 rounded-full ring-2";

const OUT_BAR: &str = "bg-primary/30 absolute top-0 left-0 h-1 w-full origin-left -translate-y-1/2";

const UNIT: &str = "text-muted-foreground text-[13px] font-normal";

const ON_PLAN: &str = "No what-if yet, the forecast follows the plan";

const FIGURE_TEXT: &str = "text-foreground font-medium tabular-nums";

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
            color: CASH_COLOR.to_string(),
            is_off: false,
        },
        LegendEntry {
            id: String::from("plan"),
            label: String::from("Plan"),
            color: PLAN_COLOR.to_string(),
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

/// Cash that has run out stays at zero: it does not come back on its own.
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

/// The whole months the cash lasts, or none when it lasts past the last month drawn.
fn runway_of(balances: &[f64]) -> Option<usize> {
    balances.iter().position(|balance| *balance <= 0.0)
}

/// Where a future sits among the others, from -1 to 1: most of them near the middle and a few at
/// the edges, so the heart of the swarm looks solid and its edges thin.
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

/// One likely future: the forecast plus a drift that builds month after month, and small surprises
/// on the way.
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
    /// None when even that future lasts past the last month drawn.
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

/// The runways most futures fall between, once the tenth that runs out soonest and the tenth that
/// lasts longest are left out.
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
    /// True when the cash lasts past the last month drawn: the figure is that many months and more.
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

/// A range whose two ends meet is said as one figure.
fn is_spread(runway: Runway) -> bool {
    !is_same_months(runway.low, runway.high)
}

fn unit_of(months: Months) -> &'static str {
    noun_of(months.value as f64, "month", "months")
}

/// A word of the runway: a figure whose digits turn, or a word around it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum RunwayWord {
    Figure { key: &'static str, months: Months },
    To,
    Unit(Months),
}

/// The runway in words that roll: the figure keeps its place and its digits turn, the words around
/// it come and go.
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

/// On the line view the futures lie folded on the forecast, so switching view spreads them out
/// from it.
fn future_shape_of<'a>(forecast_view: ForecastView, future: &'a str, forecast: &'a str) -> &'a str {
    if forecast_view == ForecastView::Range {
        return future;
    }
    forecast
}

fn shown_in(forecast_view: ForecastView, shown_view: ForecastView) -> &'static str {
    if forecast_view == shown_view {
        return "";
    }
    "opacity-0"
}

fn future_tone_of(forecast_view: ForecastView) -> &'static str {
    if forecast_view == ForecastView::Range {
        return "opacity-20";
    }
    "opacity-0"
}

/// Where the month the cash runs out sits across the plot, or none when it lasts past the last
/// month.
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

fn faded_unless(is_shown: bool) -> &'static str {
    if is_shown {
        return "";
    }
    "opacity-0"
}

fn from_of(span: OutSpan) -> f64 {
    span.from.unwrap_or(0.0)
}

fn to_of(span: OutSpan) -> f64 {
    span.to.unwrap_or(1.0)
}

/// The bar runs from the soonest month out to the latest; when the latest futures outlast the
/// plot, it runs to its edge.
fn bar_style_of(span: OutSpan) -> String {
    let from = from_of(span);
    let to = to_of(span);
    let reach = to - from;
    let from_percent = js_number(from * 100.0);
    let reach_text = js_number(reach);
    format!("transform:translateX({from_percent}cqw) scaleX({reach_text})")
}

fn dot_style_of(share: f64) -> String {
    let percent = js_number(share * 100.0);
    format!("transform:translateX({percent}cqw)")
}

fn zero_style_of(zero_top: f64) -> String {
    let top = js_number(zero_top);
    format!("transform:translateY({top}px)")
}

/// Everything a forecast gives the chart: its likely futures, its runway and the shapes drawn for
/// it.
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

fn future_shape_at(forecast_view: ForecastView, drawing: &Drawing, rank: usize) -> String {
    let future = drawing.future_paths.get(rank);
    let future = future.map_or("", String::as_str);
    let shape = future_shape_of(forecast_view, future, &drawing.forecast_path);
    shape.to_string()
}

/// The runway of the plan alone, the figure a what-if is compared with.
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
    color: &'static str,
}

fn spots_of(reading: &MonthReading, forecast_view: ForecastView, domain: Domain) -> Vec<Spot> {
    let (plan, forecast) = match reading {
        MonthReading::Past { cash, .. } => {
            let cash_spot = Spot {
                top: y_of(*cash, domain, PLOT_HEIGHT),
                color: CASH_COLOR,
            };
            return vec![cash_spot];
        }
        MonthReading::Ahead { plan, forecast, .. } => (*plan, *forecast),
    };
    let plan_spot = Spot {
        top: y_of(plan, domain, PLOT_HEIGHT),
        color: PLAN_COLOR,
    };
    if forecast_view == ForecastView::Range {
        return vec![plan_spot];
    }
    let forecast_spot = Spot {
        top: y_of(forecast, domain, PLOT_HEIGHT),
        color: CASH_COLOR,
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

/// The bubble sits above the highest thing read at that month, the top of the likely range
/// included.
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
        } => vec![
            String::new(),
            format_usd(*plan),
            format_usd(*forecast),
            format_usd(likely.low),
            format_usd(likely.high),
        ],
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

fn what_if_tone_of(is_on_plan: bool) -> &'static str {
    if is_on_plan {
        return "text-muted-foreground";
    }
    "text-foreground"
}

/// A change to the plan, read from a sentence.
#[derive(Clone, Debug, PartialEq)]
struct WhatIf {
    /// What the words were understood as, in a few words.
    label: String,
    /// The month ahead it starts in, from 1 for the month after today.
    from_month: usize,
    /// What it does to the cash every month from then on: below zero when it costs.
    monthly: f64,
    /// What it does to the cash once, in its first month.
    once: f64,
}

const PAST_MONTHS: usize = 6;

const HORIZON: usize = 24;

const FIRST_YEAR: usize = 2025;

/// July, counted from 0 for January.
const FIRST_CALENDAR_MONTH: usize = 6;

const TODAY_INDEX: usize = PAST_MONTHS - 1;

const TODAY_CALENDAR_MONTH: usize = FIRST_CALENDAR_MONTH + TODAY_INDEX;

const MONTHS_IN_YEAR: usize = 12;

const MONTH_COUNT: usize = PAST_MONTHS + HORIZON;

/// A month as `{ month: 'short', year: 'numeric' }` writes it, counted from the first month drawn.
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

/// What the plan burns in its first month ahead, and how much less each month after as revenue
/// grows.
const BURN: f64 = 150_000.0;

const BURN_EASING: f64 = 1_500.0;

const MONTHLY_SPREAD: f64 = 30_000.0;

/// The figures the rules work with: a fully loaded hire, monthly revenue, and what customers pay a
/// month.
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

/// The units an amount may carry, in the order the patterns try them, and what each one counts.
const AMOUNT_UNITS: [(&str, f64); 4] = [
    ("k", 1_000.0),
    ("m", 1_000_000.0),
    ("thousand", 1_000.0),
    ("million", 1_000_000.0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Role {
    one: &'static str,
    many: &'static str,
}

const PEOPLE: Role = Role {
    one: "person",
    many: "people",
};

const ROLES: [Role; 6] = [
    Role {
        one: "engineer",
        many: "engineers",
    },
    Role {
        one: "developer",
        many: "developers",
    },
    Role {
        one: "designer",
        many: "designers",
    },
    Role {
        one: "marketer",
        many: "marketers",
    },
    Role {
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

/// Where a figure that starts at `start` ends, as `\d+(?:\.\d+)?` reads it: digits, then a point
/// and digits when digits follow the point.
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

/// A run of letters first, then a figure, as `[a-z]+|\d+(?:\.\d+)?` tries them.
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

/// The words and figures of a text, in order.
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

/// `Number(text)` for a figure the patterns read.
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

/// The count said just before a word, one adjective allowed between them: "two engineers",
/// "3 senior designers".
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

/// How many months ahead a named month is: March means the next March to come.
fn months_ahead_of(calendar_month: usize) -> usize {
    let shifted = calendar_month as i64 - TODAY_CALENDAR_MONTH as i64;
    let wrapped = shifted + MONTHS_IN_YEAR as i64;
    let ahead = wrapped % MONTHS_IN_YEAR as i64;
    if ahead == 0 {
        return MONTHS_IN_YEAR;
    }
    ahead as usize
}

/// The month a what-if starts in: a month it names, "in 3 months", or else the next month.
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

/// One space, when there is one, as ` ?` takes it.
fn after_space(characters: &[char], index: usize) -> usize {
    if characters.get(index) == Some(&' ') {
        return index + 1;
    }
    index
}

/// `/(\d+(?:\.\d+)?) ?(?:%|percent)/` at one place in the text.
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

/// A figure and the unit after it, if any.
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

/// `/\$ ?(\d+(?:\.\d+)?) ?(k|m|thousand|million)?/` at one place in the text.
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

/// The first unit that reads at `index` and ends a word, as `(k|m|thousand|million)\b` tries them.
fn bounded_unit_at(characters: &[char], index: usize) -> Option<f64> {
    let unit = AMOUNT_UNITS.iter().find(|(word, _)| {
        let is_there = starts_with_at(characters, index, word);
        let end = index + word.chars().count();
        let ends_word = is_boundary_at(characters, end);
        is_there && ends_word
    });
    unit.map(|(_, size)| *size)
}

/// `/(\d+(?:\.\d+)?) ?(k|m|thousand|million)\b/` at one place in the text.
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

/// An amount with a dollar sign, or with a unit such as 20k or 1m.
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

/// A sentence as the rules read it: the text in lower case, and its words and figures in order.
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
    role: Role,
    index: usize,
}

fn is_role(role: &Role, token: &str) -> bool {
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

/// The first count said after the word that hires, when no role is named: "hire two".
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

/// A saving said as an amount, as a share of the burn, or a tenth of the burn when no figure is
/// given.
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

/// The first rule that recognises the sentence reads it. Prices come first, since "raise prices" is
/// not a raise.
const RULES: [Rule; 5] = [
    price_change_of,
    hire_of,
    customer_change_of,
    spending_cut_of,
    funding_of,
];

/// Longer than any what-if: the patterns never read more than this, however much is pasted.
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

/// The months of a figure word, or the last ones it showed once it has left the phrase.
fn figure_months_in(words: &[RunwayWord], key: &str, last: Option<&Months>) -> Months {
    let found = words.iter().find_map(|word| match word {
        RunwayWord::Figure {
            key: word_key,
            months,
        } if *word_key == key => Some(*months),
        _ => None,
    });
    found.or(last.copied()).unwrap_or_default()
}

/// The months the unit word counts, or the last ones it counted once it has left the phrase.
fn unit_months_in(words: &[RunwayWord], last: Option<&Months>) -> Months {
    let found = words.iter().find_map(|word| match word {
        RunwayWord::Unit(months) => Some(*months),
        _ => None,
    });
    found.or(last.copied()).unwrap_or_default()
}

/// A word of the roll. Its view is drawn once, when its slot first shows it, so it reads the words
/// for the figure it shows while its key stays.
fn roll_word_of(word: &RunwayWord, words: Memo<Vec<RunwayWord>>) -> WordRollWord {
    let text = word_text_of(word);
    match *word {
        RunwayWord::Figure { key, .. } => WordRollWord::node(key, text, move || {
            let shown = Memo::new(move |last: Option<&Months>| {
                words.with(|words| figure_months_in(words, key, last))
            });
            let value = Signal::derive(move || shown.get().value as f64);
            let suffix = Signal::derive(move || plus_of(shown.get()).map(str::to_string));
            view! { <MotionNumber value=value suffix=suffix /> }
        }),
        RunwayWord::To => WordRollWord::node("to", text, || view! { <span class=UNIT>"to"</span> }),
        RunwayWord::Unit(_) => WordRollWord::node("unit", text, move || {
            let shown = Memo::new(move |last: Option<&Months>| {
                words.with(|words| unit_months_in(words, last))
            });
            let unit = move || unit_of(shown.get());
            view! { <span class=UNIT>{unit}</span> }
        }),
    }
}

/// Where the cash runs out, on the zero line: one mark under the line, or the soonest and the
/// latest of the likely futures with a bar between them. The marks only move, so the one mark parts
/// in two. When the latest futures outlast the plot, the bar runs to its edge.
#[component]
fn OutMarks(
    #[prop(into)] out_span: Signal<OutSpan>,
    /// Pixels from the top of the plot down to zero.
    #[prop(into)]
    zero_top: Signal<f64>,
) -> impl IntoView {
    let style = move || zero_style_of(zero_top.get());
    let bar_classes = move || {
        let has_from = out_span.get().from.is_some();
        cn(&[OUT_BAR, GLIDE, faded_unless(has_from)])
    };
    let bar_style = move || bar_style_of(out_span.get());
    let from_classes = move || {
        let has_from = out_span.get().from.is_some();
        cn(&[OUT_DOT, GLIDE, faded_unless(has_from)])
    };
    let from_style = move || dot_style_of(from_of(out_span.get()));
    let to_classes = move || {
        let has_to = out_span.get().to.is_some();
        cn(&[OUT_DOT, GLIDE, faded_unless(has_to)])
    };
    let to_style = move || dot_style_of(to_of(out_span.get()));
    view! {
        <div
            aria-hidden="true"
            class="pointer-events-none absolute inset-x-0 top-0 h-0"
            style=style
        >
            <span class=bar_classes style=bar_style></span>
            <span class=from_classes style=from_style></span>
            <span class=to_classes style=to_style></span>
        </div>
    }
}

fn readout_lines_of(reading: MonthReading, forecast_view: ForecastView) -> AnyView {
    let (plan, forecast, likely) = match reading {
        MonthReading::Past { cash, .. } => {
            let cash = format_usd(cash);
            return view! { <ReadoutRow value=cash name="Cash" color=CASH_COLOR /> }.into_any();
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
        return view! {
            <span class="text-muted-foreground">
                "Likely " <span class=FIGURE_TEXT>{low}</span> " to "
                <span class=FIGURE_TEXT>{high}</span>
            </span>
            <ReadoutRow value=plan name="Plan" color=PLAN_COLOR />
        }
        .into_any();
    }
    let forecast = format_usd(forecast);
    view! {
        <ReadoutRow value=forecast name="Forecast" color=CASH_COLOR />
        <ReadoutRow value=plan name="Plan" color=PLAN_COLOR />
    }
    .into_any()
}

/// What the words were understood as, so a person sees what the forecast now holds.
#[component]
fn WhatIfLine(
    #[prop(into)] what_if: Signal<Option<String>>,
    /// Leaves the what-if and goes back to the plan.
    on_clear: Callback<()>,
) -> impl IntoView {
    let is_on_plan = Signal::derive(move || what_if.with(Option::is_none));
    let text = Signal::derive(move || {
        let what_if = what_if.get();
        what_if.unwrap_or_else(|| ON_PLAN.to_string())
    });
    let classes = move || {
        let tone = what_if_tone_of(is_on_plan.get());
        cn(&["min-w-0 text-xs transition-colors duration-200", tone])
    };
    let clear = Callback::new(move |_: MouseEvent| on_clear.run(()));
    view! {
        <div class="flex min-h-7 flex-wrap items-center justify-between gap-x-3 gap-y-1">
            <p class=classes>
                <WrappingRoll text=text />
            </p>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                disabled=is_on_plan
                on_click=clear
                class="text-muted-foreground shrink-0"
            >
                "Back to plan"
            </Button>
        </div>
    }
}

/// Cash so far, then the plan and a forecast that a what-if in plain words reshapes, drawn as one
/// line or as a swarm of likely futures, with the runway they leave in words that roll.
#[component]
fn ForecastWhatIf(
    #[prop(into)] title: String,
    /// One label per month: the months that happened, then the months ahead.
    labels: Vec<String>,
    /// The cash at the end of each month that happened. The last one is today.
    actuals: Vec<f64>,
    /// The cash the plan expects at the end of each month ahead. It may fall below zero: the chart
    /// stops at zero.
    plan: Vec<f64>,
    /// The cash at the end of each month ahead with the what-if, or the plan when there is none.
    #[prop(into)]
    forecast: Signal<Vec<f64>>,
    /// How far the cash flow of a month can stray from the forecast: each likely future drifts and
    /// wanders within it.
    monthly_spread: f64,
    #[prop(into)] forecast_view: Signal<ForecastView>,
    on_view_change: Callback<ForecastView>,
    /// The what-if as it was understood. None on the plan.
    #[prop(into)]
    what_if: Signal<Option<String>>,
    /// Leaves the what-if and goes back to the plan.
    on_clear: Callback<()>,
    #[prop(into)] question: Signal<String>,
    on_question_change: Callback<String>,
    on_ask: Callback<String>,
    /// What-ifs offered under the field.
    suggestions: Vec<&'static str>,
    /// Said under the field when a what-if was not understood: what to try next.
    #[prop(into)]
    hint: Signal<Option<String>>,
    /// Shows Try held down, for a demonstration that presses it.
    #[prop(into)]
    is_try_pressed: Signal<bool>,
) -> impl IntoView {
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let has_acted = RwSignal::new(false);
    let horizon = plan.len();
    let count = actuals.len() + horizon;
    let safe_count = count.max(1);
    let last_index = count.saturating_sub(1);
    let today_index = actuals.len().saturating_sub(1);
    let plan_runway = plan_runway_of(&plan, monthly_spread);
    let first_label = labels.first().cloned().unwrap_or_default();
    let today_label = labels.get(today_index).cloned().unwrap_or_default();
    let last_label = labels.get(last_index).cloned().unwrap_or_default();
    let labels = StoredValue::new(labels);
    let actuals = StoredValue::new(actuals);
    let plan = StoredValue::new(plan);
    let drawing = Memo::new(move |_| {
        forecast.with(|forecast| {
            actuals.with_value(|actuals| {
                plan.with_value(|plan| drawing_of(actuals, plan, forecast, monthly_spread))
            })
        })
    });
    let runway = Memo::new(move |_| drawing.with(|drawing| drawing.runway));
    let scale = Memo::new(move |_| drawing.with(|drawing| drawing.scale.clone()));
    let has_what_if = Memo::new(move |_| what_if.with(Option::is_some));
    let words = Memo::new(move |_| runway_words_of(forecast_view.get(), runway.get()));
    let roll_words = Signal::derive(move || {
        words.with(|current| {
            current
                .iter()
                .map(|word| roll_word_of(word, words))
                .collect::<Vec<_>>()
        })
    });
    let lead = Signal::derive(move || {
        let lead = lead_of(forecast_view.get(), runway.get());
        lead as f64
    });
    let comparison =
        Signal::derive(move || comparison_of(forecast_view.get(), has_what_if.get(), plan_runway));
    let sentence = Memo::new(move |_| {
        let runway_text = words.with(|words| spoken_words_of(words));
        let comparison = comparison.get();
        format!("Runway {runway_text}, {comparison}")
    });
    let out_span = Signal::derive(move || {
        let forecast_view = forecast_view.get();
        drawing.with(|drawing| {
            out_span_of(
                forecast_view,
                drawing.forecast_runway,
                drawing.forecast_range,
                today_index,
                safe_count,
            )
        })
    });
    let zero_top = Signal::derive(move || drawing.with(|drawing| drawing.zero_top));
    let today_top = Signal::derive(move || drawing.with(|drawing| drawing.today_top));
    let today_share = column_center_of(today_index, safe_count);
    let reading = use_reading(
        Signal::stored(count),
        last_index,
        Signal::stored(None),
        None,
    );
    let shown = Memo::new(move |_| {
        let index = reading.shown_index();
        drawing.with(|drawing| {
            labels.with_value(|labels| {
                actuals.with_value(|actuals| reading_at(index, labels, actuals, drawing))
            })
        })
    });
    let spots = Memo::new(move |_| {
        let forecast_view = forecast_view.get();
        let domain = scale.with(Scale::domain);
        shown.with(|shown| spots_of(shown, forecast_view, domain))
    });
    let bubble_top = Signal::derive(move || {
        let forecast_view = forecast_view.get();
        let domain = scale.with(Scale::domain);
        spots.with(|spots| shown.with(|shown| bubble_top_of(shown, forecast_view, spots, domain)))
    });
    let spoken_reading = Signal::derive(move || {
        let forecast_view = forecast_view.get();
        let said = shown.with(|shown| spoken_reading_of(shown, forecast_view));
        reading_aloud(reading.is_reading_by_keys(), said)
    });
    let is_try_disabled = Signal::derive(move || {
        let can_try = question.with(|question| !question.trim().is_empty());
        !can_try
    });
    let spoken = Signal::derive(move || {
        let said = hint.get().unwrap_or_else(|| sentence.get());
        let is_demonstrating = !has_acted.get();
        spoken_unless(is_demonstrating, &said).to_string()
    });
    let summary = Signal::derive(move || {
        let sentence = sentence.get();
        format!(
            "Cash from {first_label} to {today_label}, then the plan and the forecast to {last_label}. {sentence}."
        )
    });
    let rows = Signal::derive(move || {
        drawing.with(|drawing| {
            labels.with_value(|labels| {
                actuals.with_value(|actuals| rows_of(labels, actuals, drawing))
            })
        })
    });
    let axis_labels = Signal::derive(move || {
        let width = plot_width.width();
        labels.with_value(|labels| position_labels_of(labels, width, Some(today_index)))
    });
    // What a person does is said aloud; what a demonstration does stays silent.
    let ask_by_hand = Callback::new(move |text: String| {
        has_acted.set(true);
        on_ask.run(text);
    });
    let clear_by_hand = Callback::new(move |()| {
        has_acted.set(true);
        on_clear.run(());
    });
    let change_view_by_hand = Callback::new(move |value: String| {
        has_acted.set(true);
        on_view_change.run(view_of_value(&value));
    });
    let view_value = Signal::derive(move || value_of_view(forecast_view.get()).to_string());
    let chips = suggestions
        .into_iter()
        .map(|suggestion| {
            let ask = Callback::new(move |()| ask_by_hand.run(suggestion.to_string()));
            view! { <ChipButton on_click=ask>{suggestion}</ChipButton> }
        })
        .collect_view();
    let future_lines = (0..FUTURE_COUNT)
        .map(|rank| {
            let d = Signal::derive(move || {
                let forecast_view = forecast_view.get();
                drawing.with(|drawing| future_shape_at(forecast_view, drawing, rank))
            });
            let class = Signal::derive(move || {
                let tone = future_tone_of(forecast_view.get());
                cn(&[FUTURE_STROKE, "transition-opacity duration-300", tone])
            });
            view! { <MorphPath d=d class=class /> }
        })
        .collect_view();
    let plan_path = Signal::derive(move || drawing.with(|drawing| drawing.plan_path.clone()));
    let forecast_path =
        Signal::derive(move || drawing.with(|drawing| drawing.forecast_path.clone()));
    let actual_path = Signal::derive(move || drawing.with(|drawing| drawing.actual_path.clone()));
    let forecast_class = Signal::derive(move || {
        let shown = shown_in(forecast_view.get(), ForecastView::Line);
        cn(&[
            LINE_STROKE,
            FORECAST_DASH,
            "transition-opacity duration-200",
            shown,
        ])
    });
    let actual_class = cn(&[LINE_STROKE, "stroke-primary"]);
    let plan_style = format!("stroke:{PLAN_COLOR}");
    let readout_ratio = Signal::derive(move || {
        let index = reading.shown_index();
        column_center_of(index, safe_count)
    });
    let is_readout_shown = Signal::derive(move || reading.is_active());
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let dots = move || {
        spots
            .get()
            .into_iter()
            .map(|spot| {
                let color = spot.color.to_string();
                view! { <ReadoutDot top=spot.top color=color /> }
            })
            .collect_view()
    };
    let shown_label = move || shown.with(label_of);
    let readout_lines = move || readout_lines_of(shown.get(), forecast_view.get());
    let format_tick: TickFormat = format_usd;
    let plot_label = format!("{title}. Use the arrow keys to read each month.");
    let caption = title.clone();
    let actions = move || {
        view! {
            <Segments
                value=view_value
                segments=views()
                on_value_change=change_view_by_hand
                label="How to draw the forecast"
            />
        }
    };
    view! {
        <ChartCard title=title note="Illustrative" summary=summary actions=actions class="w-full">
            <div class="flex flex-col gap-2">
                <QuestionForm
                    value=question
                    on_value_change=on_question_change
                    on_submit=ask_by_hand
                    label="A what-if to try, in plain words"
                    placeholder="What if we raise $1M in June?"
                    submit_label="Try"
                    is_submit_disabled=is_try_disabled
                    is_submit_pressed=is_try_pressed
                    hint=hint
                />
                <div role="group" aria-label="What-ifs to try" class="flex flex-wrap gap-1.5">
                    {chips}
                </div>
            </div>
            <div class="flex flex-col">
                <WhatIfLine what_if=what_if on_clear=clear_by_hand />
                <p class="text-2xl leading-8 font-semibold">
                    <WordRoll words=roll_words value=lead />
                </p>
                <p class="text-muted-foreground text-xs">
                    <WrappingRoll text=comparison />
                </p>
            </div>
            <PlotFrame
                label=plot_label
                scale=scale
                height=PLOT_HEIGHT
                format_tick=format_tick
                axis_labels=axis_labels
                plot_width=plot_width
                reading=reading
            >
                <PathLayer height=PLOT_HEIGHT>
                    {future_lines}
                    <MorphPath d=plan_path class=LINE_STROKE style=plan_style />
                    <MorphPath d=forecast_path class=forecast_class />
                    <MorphPath d=actual_path class=actual_class />
                </PathLayer>
                <TodayMark ratio=today_share top=today_top />
                <OutMarks out_span=out_span zero_top=zero_top />
                <Readout
                    ratio=readout_ratio
                    top=bubble_top
                    is_visible=is_readout_shown
                    is_gliding=is_gliding
                    marks=move || dots
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    {readout_lines}
                </Readout>
            </PlotFrame>
            <Legend entries=legend() label="What the lines are" />
            <LiveRegion message=spoken />
            <LiveRegion message=spoken_reading />
            <DataTable caption=caption columns=table_columns() rows=rows />
        </ChartCard>
    }
    .into_any()
}

/// A cash runway that a what-if in plain words reshapes: a hire, a customer lost or won, a price
/// change, a spending cut or a raise. The demonstration shows the range, loses the biggest
/// customer, then hires two engineers again.
#[component]
pub fn Chart16() -> impl IntoView {
    let forecast_view = RwSignal::new(ForecastView::Line);
    let what_if = RwSignal::new(what_if_of(RESTING_TEXT));
    let question = RwSignal::new(String::new());
    let hint = RwSignal::new(None::<String>);
    let (pressed, press) = use_press::<&'static str>();
    let forecast = Signal::derive(move || what_if.with(|what_if| forecast_of(what_if.as_ref())));
    let what_if_label = Signal::derive(move || {
        what_if.with(|what_if| what_if.as_ref().map(|what_if| what_if.label.clone()))
    });
    let try_what_if = move |text: &str| {
        let next = what_if_of(text);
        let Some(next) = next else {
            hint.set(Some(NOT_UNDERSTOOD.to_string()));
            return;
        };
        hint.set(None);
        question.set(String::new());
        what_if.set(Some(next));
    };
    let change_question = move |text: String| {
        hint.set(None);
        question.set(text);
    };
    let back_to_plan = move |()| {
        hint.set(None);
        what_if.set(None);
    };
    let reset_demo = move || {
        forecast_view.set(ForecastView::Line);
        what_if.set(what_if_of(RESTING_TEXT));
        question.set(String::new());
        hint.set(None);
    };
    let write_question = Callback::new(move |text: String| question.set(text));
    let typing = TypingOptions {
        start_after: 1200.0,
        ..TypingOptions::default()
    };
    let press_lead = PRESS_LEAD_MS as f64;
    let mut steps = vec![
        AutoplayStep::new(1600.0, move || forecast_view.set(ForecastView::Range)),
        AutoplayStep::new(3000.0, move || forecast_view.set(ForecastView::Line)),
    ];
    steps.extend(typing_steps(DEMO_TEXT, write_question, typing));
    steps.push(AutoplayStep::new(420.0, move || press.run(TRY)));
    steps.push(AutoplayStep::new(press_lead, move || {
        try_what_if(DEMO_TEXT)
    }));
    steps.push(AutoplayStep::new(2600.0, move || {
        forecast_view.set(ForecastView::Range);
    }));
    steps.push(AutoplayStep::new(3000.0, move || {
        forecast_view.set(ForecastView::Line);
    }));
    steps.extend(typing_steps(RESTING_TEXT, write_question, typing));
    steps.push(AutoplayStep::new(420.0, move || press.run(TRY)));
    steps.push(AutoplayStep::new(press_lead, move || {
        try_what_if(RESTING_TEXT)
    }));
    steps.push(AutoplayStep::new(2000.0, hold));
    let options = AutoplayOptions::new()
        .loop_after(1200.0)
        .on_reset(reset_demo);
    let demo = use_chart_demo(steps, options);
    let is_try_pressed = Signal::derive(move || pressed.get() == Some(TRY));
    let on_view_change = Callback::new(move |next: ForecastView| forecast_view.set(next));
    let on_clear = Callback::new(back_to_plan);
    let on_question_change = Callback::new(change_question);
    let on_ask = Callback::new(move |text: String| try_what_if(&text));
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[31rem] w-full max-w-[36rem]">
            <ForecastWhatIf
                title="Cash runway"
                labels=month_labels()
                actuals=ACTUALS.to_vec()
                plan=plan_of(CASH_TODAY)
                forecast=forecast
                monthly_spread=MONTHLY_SPREAD
                forecast_view=forecast_view
                on_view_change=on_view_change
                what_if=what_if_label
                on_clear=on_clear
                question=question
                on_question_change=on_question_change
                on_ask=on_ask
                suggestions=SUGGESTIONS.to_vec()
                hint=hint
                is_try_pressed=is_try_pressed
            />
        </div>
    }
}
