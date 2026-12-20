use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

use super::data::{
    Aggregate, Change, METRICS, MetricDefinition, MetricId, PERIODS, Period, PeriodId, series_of,
};
use super::trend_chart::TrendPoint;

/// One figure of the band: its total over the period and the line that explains it.
#[derive(Clone, PartialEq)]
pub struct MetricFigure {
    pub metric: &'static MetricDefinition,
    pub total: f64,
    pub hint: String,
}

pub fn period_of(period_id: PeriodId) -> &'static Period {
    let period = PERIODS.iter().find(|candidate| candidate.id == period_id);
    let Some(period) = period else {
        return &PERIODS[0];
    };
    period
}

pub fn metric_of(metric_id: MetricId) -> &'static MetricDefinition {
    let metric = METRICS.iter().find(|candidate| candidate.id == metric_id);
    let Some(metric) = metric else {
        return &METRICS[0];
    };
    metric
}

/// `Math.round`: a half goes up, toward positive infinity.
fn js_round(value: f64) -> f64 {
    let shifted = value + 0.5;
    shifted.floor()
}

fn sum_of(values: &[f64]) -> f64 {
    values.iter().sum()
}

fn total_of(metric: &MetricDefinition, values: &[f64]) -> f64 {
    let sum = sum_of(values);
    if metric.aggregate == Aggregate::Sum {
        return sum;
    }
    let count = values.len() as f64;
    let average = sum / count;
    js_round(average)
}

/// A number as `Intl.NumberFormat('en')` writes it, such as `5,120`.
fn digits_of(value: f64) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub fn format_metric(metric: &MetricDefinition, value: f64) -> String {
    let digits = digits_of(value);
    format!("{digits}{}", metric.suffix)
}

fn aggregate_line_of(metric: &MetricDefinition, period: &Period) -> String {
    let count = period.points.len();
    if metric.aggregate == Aggregate::Sum {
        return format!("Sum of {count} {}", period.unit_plural);
    }
    format!("Average of {count} {}", period.unit_plural)
}

fn percent_change_of(total: f64, previous_total: f64) -> f64 {
    let difference = total - previous_total;
    let ratio = difference / previous_total;
    let percent = ratio * 100.0;
    js_round(percent)
}

fn percent_line_of(percent: f64, previous: &str) -> String {
    if percent == 0.0 {
        return format!("same as {previous}");
    }
    if percent > 0.0 {
        return format!("up {percent}% on {previous}");
    }
    let drop = percent.abs();
    format!("down {drop}% on {previous}")
}

fn points_word_of(points: f64) -> &'static str {
    if points == 1.0 {
        return "point";
    }
    "points"
}

fn points_line_of(difference: f64, previous: &str) -> String {
    if difference == 0.0 {
        return format!("same as {previous}");
    }
    let points = difference.abs();
    let word = points_word_of(points);
    if difference > 0.0 {
        return format!("up {points} {word} on {previous}");
    }
    format!("down {points} {word} on {previous}")
}

fn review_line_of(difference: f64, previous: &str) -> String {
    if difference == 0.0 {
        return format!("as fast as {previous}");
    }
    let hours = difference.abs();
    if difference < 0.0 {
        return format!("{hours}h faster than {previous}");
    }
    format!("{hours}h slower than {previous}")
}

fn change_line_of(
    metric: &MetricDefinition,
    total: f64,
    previous_total: f64,
    period: &Period,
) -> String {
    let count = period.points.len();
    let previous = format!("the previous {count}");
    if metric.change == Change::Percent {
        let percent = percent_change_of(total, previous_total);
        return percent_line_of(percent, &previous);
    }
    let difference = total - previous_total;
    if metric.change == Change::Points {
        return points_line_of(difference, &previous);
    }
    review_line_of(difference, &previous)
}

fn figure_of(metric: &'static MetricDefinition, period_id: PeriodId) -> MetricFigure {
    let period = period_of(period_id);
    let series = series_of(period_id, metric.id);
    let total = total_of(metric, series.values);
    let aggregate_line = aggregate_line_of(metric, period);
    let change_line = change_line_of(metric, total, series.previous_total, period);
    let hint = format!("{aggregate_line}, {change_line}");
    MetricFigure {
        metric,
        total,
        hint,
    }
}

pub fn figures_of(period_id: PeriodId) -> Vec<MetricFigure> {
    let figures = METRICS.iter().map(|metric| figure_of(metric, period_id));
    figures.collect()
}

fn value_at(values: &[f64], index: usize) -> f64 {
    let found = values.get(index);
    let Some(value) = found else {
        return 0.0;
    };
    *value
}

pub fn chart_points_of(period_id: PeriodId, metric_id: MetricId) -> Vec<TrendPoint> {
    let period = period_of(period_id);
    let series = series_of(period_id, metric_id);
    let mut points = Vec::new();
    for (index, point) in period.points.iter().enumerate() {
        let value = value_at(series.values, index);
        points.push(TrendPoint {
            axis_label: point.axis_label,
            label: point.label,
            value,
        });
    }
    points
}

fn csv_row_of(label: &str, period_id: PeriodId, index: usize) -> Vec<String> {
    let mut row = vec![label.to_string()];
    for metric in METRICS.iter() {
        let series = series_of(period_id, metric.id);
        let value = value_at(series.values, index);
        row.push(value.to_string());
    }
    row
}

pub fn csv_rows_of(period_id: PeriodId) -> Vec<Vec<String>> {
    let period = period_of(period_id);
    let mut header = vec!["Period".to_string()];
    for metric in METRICS.iter() {
        header.push(metric.csv_heading.to_string());
    }
    let mut rows = vec![header];
    for (index, point) in period.points.iter().enumerate() {
        let row = csv_row_of(point.label, period_id, index);
        rows.push(row);
    }
    rows
}
