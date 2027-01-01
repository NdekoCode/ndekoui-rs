use gpui::Empty;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::paint::{self, Picture};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::axis::position_labels_of;
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{COUNT_FORMAT, day_labels_of, format_compact, format_count, js_round};
use super::parts::morph_path::{MorphPath, line_stroke_look};
use super::parts::path::{Point, VIEW_WIDTH, band_path_of, line_path_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{Scale, column_center_of, extent_of, nice_scale_of};
use super::parts::today_mark::TodayMark;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};

#[derive(Clone, Debug, PartialEq)]
struct OutlookActual {
    label: String,
    value: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct OutlookForecast {
    label: String,
    median: f64,
    spread: f64,
}

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 360.0;

const BAND_LAYERS: [f64; 3] = [0.34, 0.67, 1.0];

const LAYER_OPACITY: f64 = 0.11;

/// What is left of the band at the end of the forecast.
const FAR_OPACITY: f64 = 0.35;

const SPREAD: Transition = Transition::tween(0.3, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

fn figure_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .font_weight(FontWeight::MEDIUM)
}

const TITLE: &str = "Signups a week";

const VALUE_NOUN: &str = "signups a week";

const POSITION_NOUN: &str = "week";

const WEEK_COUNT: usize = 20;

const PAST_SIGNUPS: [f64; 12] = [
    820.0, 860.0, 845.0, 910.0, 940.0, 925.0, 990.0, 1040.0, 1010.0, 1080.0, 1130.0, 1160.0,
];

const NEXT_SIGNUPS: [(f64, f64); 8] = [
    (1195.0, 28.0),
    (1230.0, 42.0),
    (1262.0, 54.0),
    (1295.0, 65.0),
    (1328.0, 74.0),
    (1360.0, 83.0),
    (1390.0, 91.0),
    (1420.0, 98.0),
];

const WALK: [usize; 8] = [9, 10, 11, 12, 13, 14, 15, 16];

const GUIDE_WALK: WalkOptions = WalkOptions {
    start_after: 1100,
    step_ms: 300,
};

fn deviations_of(confidence: u32) -> f64 {
    match confidence {
        50 => 0.674,
        95 => 1.96,
        _ => 1.282,
    }
}

const WIDEST: f64 = 1.96;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Range {
    low: f64,
    high: f64,
}

fn range_of(point: &OutlookForecast, deviations: f64) -> Range {
    let reach = point.spread * deviations;
    let low = point.median - reach;
    let high = point.median + reach;
    Range { low, high }
}

fn scale_of(actuals: &[OutlookActual], forecast: &[OutlookForecast]) -> Scale {
    let mut values: Vec<f64> = actuals.iter().map(|point| point.value).collect();
    for point in forecast {
        let widest = range_of(point, WIDEST);
        values.push(widest.low);
        values.push(widest.high);
    }
    let extent = extent_of(&values);
    nice_scale_of(extent, MAX_LINES)
}

struct Plot<'a> {
    count: usize,
    scale: &'a Scale,
}

fn point_of(index: usize, value: f64, plot: &Plot) -> Point {
    let share = column_center_of(index, plot.count);
    let x = share * VIEW_WIDTH;
    let y = y_of(value, plot.scale.domain(), PLOT_HEIGHT);
    Point { x, y }
}

fn actual_points_of(actuals: &[OutlookActual], plot: &Plot) -> Vec<Point> {
    actuals
        .iter()
        .enumerate()
        .map(|(index, point)| point_of(index, point.value, plot))
        .collect()
}

fn edge_of(today: Point, forecast: &[OutlookForecast], reach: f64, plot: &Plot) -> Vec<Point> {
    let first_index = plot.count - forecast.len();
    let mut edge = vec![today];
    for (index, point) in forecast.iter().enumerate() {
        let offset = point.spread * reach;
        let value = point.median + offset;
        let drawn = point_of(first_index + index, value, plot);
        edge.push(drawn);
    }
    edge
}

fn band_of(today: Point, forecast: &[OutlookForecast], reach: f64, plot: &Plot) -> String {
    let upper = edge_of(today, forecast, reach, plot);
    let lower = edge_of(today, forecast, -reach, plot);
    band_path_of(&upper, &lower)
}

/// The band widens and narrows with the confidence. Reduced motion does it at once.
#[track_caller]
fn use_spread(window: &mut Window, cx: &mut App, deviations: f64) -> f64 {
    let is_still = prefers_reduced_motion(cx);
    let motion = if is_still {
        Transition::Instant
    } else {
        SPREAD
    };
    use_moving_value(window, cx, deviations, &motion, 0.0)
}

/// Layers over one another, paler as the forecast goes further from `today_x`.
fn band_picture(layers: &[String], today_x: f64) -> Picture {
    let mut paths = String::new();
    for d in layers {
        paths += &format!(r##"<path d="{d}" fill="url(#fade)" fill-opacity="{LAYER_OPACITY}"/>"##);
    }
    paint::picture(move |size, _| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let color = paint::hex(theme().primary);
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {VIEW_WIDTH} {PLOT_HEIGHT}" preserveAspectRatio="none"><defs><linearGradient id="fade" gradientUnits="userSpaceOnUse" x1="{today_x}" x2="{VIEW_WIDTH}" y1="0" y2="0"><stop offset="0" stop-color="{color}"/><stop offset="1" stop-color="{color}" stop-opacity="{FAR_OPACITY}"/></linearGradient></defs>{paths}</svg>"##
        )
    })
    .absolute()
    .inset_0()
}

#[derive(Clone, Debug, PartialEq)]
struct Reading {
    label: String,
    value: f64,
    range: Option<Range>,
}

fn reading_at(
    index: usize,
    actuals: &[OutlookActual],
    forecast: &[OutlookForecast],
    deviations: f64,
) -> Reading {
    if let Some(actual) = actuals.get(index) {
        return Reading {
            label: actual.label.clone(),
            value: actual.value,
            range: None,
        };
    }
    let forecast_index = index.checked_sub(actuals.len());
    let point = forecast_index.and_then(|forecast_index| forecast.get(forecast_index));
    let Some(point) = point else {
        return Reading {
            label: String::new(),
            value: 0.0,
            range: None,
        };
    };
    let range = range_of(point, deviations);
    Reading {
        label: point.label.clone(),
        value: point.median,
        range: Some(range),
    }
}

fn spoken_of(reading: &Reading, confidence: u32) -> String {
    let value = format_count(reading.value);
    let label = &reading.label;
    let Some(range) = reading.range else {
        return format!("{label}: {value} {VALUE_NOUN}");
    };
    let low = format_count(range.low);
    let high = format_count(range.high);
    format!(
        "{label}: most likely {value} {VALUE_NOUN}, {low} to {high} at {confidence}% confidence"
    )
}

fn cells_of(reading: &Reading) -> Vec<String> {
    let value = format_count(reading.value);
    let Some(range) = reading.range else {
        return vec![value, String::new(), String::new()];
    };
    vec![value, format_count(range.low), format_count(range.high)]
}

fn horizon_end_of(reading: &Reading, pick: fn(&Range) -> f64) -> f64 {
    let end = reading.range.as_ref().map_or(reading.value, pick);
    js_round(end)
}

fn low_of(range: &Range) -> f64 {
    range.low
}

fn high_of(range: &Range) -> f64 {
    range.high
}

fn weeks_of() -> (Vec<OutlookActual>, Vec<OutlookForecast>) {
    let weeks = day_labels_of("2026-03-02", WEEK_COUNT, 7);
    let actuals = PAST_SIGNUPS
        .iter()
        .enumerate()
        .map(|(index, value)| OutlookActual {
            label: weeks[index].clone(),
            value: *value,
        })
        .collect();
    let forecast = NEXT_SIGNUPS
        .iter()
        .enumerate()
        .map(|(index, (median, spread))| OutlookForecast {
            label: weeks[PAST_SIGNUPS.len() + index].clone(),
            median: *median,
            spread: *spread,
        })
        .collect();
    (actuals, forecast)
}

fn confidence_of(id: &str) -> u32 {
    match id {
        "50" => 50,
        "95" => 95,
        _ => 80,
    }
}

struct OutlookChart {
    key: Key,
    confidence: u32,
    guide_index: Option<usize>,
    actions: AnyElement,
}

component!(OutlookChart);

impl OutlookChart {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            confidence: 0,
            guide_index: None,
            actions: Empty.into_any_element(),
        }
    }

    pub fn confidence(mut self, confidence: u32) -> Self {
        self.confidence = confidence;
        self
    }

    pub fn guide_index(mut self, guide_index: usize) -> Self {
        self.guide_index = Some(guide_index);
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = actions.into_any_element();
        self
    }
}

impl RenderOnce for OutlookChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            confidence,
            guide_index,
            actions,
            ..
        } = self;

        let weeks = use_hook(window, cx, weeks_of);
        let (actuals, forecast) = &weeks;
        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let count = actuals.len() + forecast.len();
        let today_index = actuals.len().saturating_sub(1);
        let last_index = count.saturating_sub(1);
        let deviations = deviations_of(confidence);
        let scale = scale_of(actuals, forecast);
        let plot = Plot {
            count: count.max(1),
            scale: &scale,
        };
        let actual_points = actual_points_of(actuals, &plot);
        let fallback_today = Point {
            x: 0.0,
            y: PLOT_HEIGHT,
        };
        let today = actual_points.last().copied().unwrap_or(fallback_today);
        let median = edge_of(today, forecast, 0.0, &plot);
        let today_share = today.x / VIEW_WIDTH;
        let reading = use_reading(window, cx, count, last_index, guide_index, None);
        let shown_index = reading.shown_index();
        let shown = reading_at(shown_index, actuals, forecast, deviations);
        let domain = scale.domain();
        let shown_top = y_of(shown.value, domain, PLOT_HEIGHT);
        let bubble_value = shown.range.map_or(shown.value, |range| range.high);
        let bubble_top = y_of(bubble_value, domain, PLOT_HEIGHT);
        let has_values = count > 0;
        let is_readout_shown = reading.is_active() && has_values;
        let horizon = reading_at(last_index, actuals, forecast, deviations);
        let horizon_low = horizon_end_of(&horizon, low_of);
        let horizon_high = horizon_end_of(&horizon, high_of);
        let labels: Vec<String> = actuals
            .iter()
            .map(|point| point.label.clone())
            .chain(forecast.iter().map(|point| point.label.clone()))
            .collect();
        let actual_count = actuals.len();
        let forecast_count = forecast.len();
        let summary = format!(
            "{VALUE_NOUN}: {actual_count} positions of history and {forecast_count} of forecast, one per {POSITION_NOUN}, with the range that holds {confidence}% of likely outcomes."
        );
        let rows: Vec<DataRow> = labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let row = reading_at(index, actuals, forecast, deviations);
                DataRow {
                    id: format!("{index}-{label}"),
                    label: label.clone(),
                    cells: cells_of(&row),
                }
            })
            .collect();
        let columns = vec![
            POSITION_NOUN.to_string(),
            VALUE_NOUN.to_string(),
            "Likely low".to_string(),
            "Likely high".to_string(),
        ];
        let spoken_reading = spoken_of(&shown, confidence);
        let spoken = reading_aloud(reading.is_reading_by_keys(), spoken_reading);
        let axis_labels = position_labels_of(&labels, plot_width.width(), Some(today_index));
        let ratio = column_center_of(shown_index, count.max(1));
        let shown_value = format_count(shown.value);
        let spread = use_spread(window, cx, deviations);
        let band_layers: Vec<String> = BAND_LAYERS
            .iter()
            .map(|layer| band_of(today, forecast, spread * layer, &plot))
            .collect();
        let median_d = line_path_of(&median);
        let actual_d = line_path_of(&actual_points);
        let median_look = cn([
            line_stroke_look(),
            Look::new()
                .stroke(theme().primary.opacity(0.7))
                .stroke_dash(&[5.0, 5.0]),
        ]);
        let actual_look = cn([line_stroke_look(), Look::new().stroke(theme().primary)]);
        let tick_format = use_callback(window, cx, format_compact);
        let confidence_value = f64::from(confidence);
        let caption = format!("{TITLE}, with the range at {confidence}% confidence");
        let shown_label = shown.label.clone();
        let horizon_label = horizon.label.clone();
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note("Illustrative")
            .summary(summary)
            .actions(actions)
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_sm()
                            .line_height(rems(1.5)),
                    )
                    .child("Likely ")
                    .child(
                        MotionNumber::new()
                            .look(figure_look())
                            .value(horizon_low)
                            .format(COUNT_FORMAT),
                    )
                    .child(" to ")
                    .child(
                        MotionNumber::new()
                            .look(figure_look())
                            .value(horizon_high)
                            .format(COUNT_FORMAT),
                    )
                    .child(format!(" {VALUE_NOUN} by "))
                    .child(div().look(figure_look()).child(horizon_label))
                    .child(", at ")
                    .child(
                        MotionNumber::new()
                            .look(figure_look())
                            .value(confidence_value)
                            .suffix("%"),
                    )
                    .child(" confidence"),
            )
            .child(
                PlotFrame::new(
                    scale.clone(),
                    move |event| tick_format.call(event),
                    axis_labels,
                    plot_width,
                    reading.clone(),
                )
                .label(format!(
                    "{TITLE}. Use the arrow keys to read each {POSITION_NOUN}."
                ))
                .height(PLOT_HEIGHT)
                .child(
                    PathLayer::new()
                        .height(PLOT_HEIGHT)
                        .child(band_picture(&band_layers, today.x))
                        .child(MorphPath::new().look(median_look).d(median_d))
                        .child(MorphPath::new().look(actual_look).d(actual_d)),
                )
                .child(TodayMark::new().ratio(today_share).top(today.y))
                .child(
                    Readout::new()
                        .ratio(ratio)
                        .top(bubble_top)
                        .is_visible(is_readout_shown)
                        .is_gliding(reading.is_gliding())
                        .marks(
                            ReadoutDot::new()
                                .top(shown_top)
                                .color(theme().primary)
                                .into_any_element(),
                        )
                        .child(ReadoutTitle::new().child(shown_label))
                        .map(|parent| {
                            if let Some(range) = shown.range {
                                return parent
                                    .child(
                                        ReadoutRow::new()
                                            .value(shown_value.clone())
                                            .name("most likely")
                                            .color(theme().primary),
                                    )
                                    .child(
                                        html::inline()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Likely between ")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .tabular(),
                                                    )
                                                    .child(format_count(range.low)),
                                            )
                                            .child(" and ")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .tabular(),
                                                    )
                                                    .child(format_count(range.high)),
                                            ),
                                    );
                            }
                            parent.child(
                                ReadoutRow::new()
                                    .value(shown_value.clone())
                                    .name(VALUE_NOUN)
                                    .color(theme().primary),
                            )
                        }),
                ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(DataTable::new(columns, rows).caption(caption))
    }
}

pub struct Chart05 {
    key: Key,
}

component!(Chart05);
ndekoui_gpui::default_new!(Chart05);

#[allow(dead_code)]
impl Chart05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let confidence_id = use_signal(window, cx, || String::from("80"));
        let guide = use_signal(window, cx, || None::<usize>);
        let set_guide = {
            let guide = guide.clone();
            move |position: usize| guide.set(Some(position))
        };
        let mut steps = walk_steps(&WALK, set_guide, GUIDE_WALK);
        steps.push(AutoplayStep::new(1300.0, {
            let confidence_id = confidence_id.clone();
            move || {
                confidence_id.set(String::from("95"));
            }
        }));
        steps.push(AutoplayStep::new(1900.0, {
            let confidence_id = confidence_id.clone();
            move || {
                confidence_id.set(String::from("50"));
            }
        }));
        steps.push(AutoplayStep::new(1900.0, {
            let confidence_id = confidence_id.clone();
            move || {
                confidence_id.set(String::from("80"));
            }
        }));
        steps.push(AutoplayStep::new(1500.0, {
            let guide = guide.clone();
            move || guide.set(None)
        }));
        steps.push(AutoplayStep::new(800.0, hold));
        let options = AutoplayOptions::new().loop_after(1800.0).on_reset({
            let confidence_id = confidence_id.clone();
            let guide = guide.clone();
            move || {
                confidence_id.set(String::from("80"));
                guide.set(None);
            }
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let guide_index = while_demonstrating(demo.is_autoplaying(), guide());
        let confidence = confidence_of(&confidence_id.read());
        let segments = vec![
            Segment::new("50", "50%"),
            Segment::new("80", "80%"),
            Segment::new("95", "95%"),
        ];
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(22.5))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                OutlookChart::new()
                    .confidence(confidence)
                    .when_some(guide_index, |parent, guide_index| {
                        parent.guide_index(guide_index)
                    })
                    .actions(
                        Segments::new()
                            .value(confidence_id())
                            .segments(segments)
                            .on_value_change(move |id: String| confidence_id.set(id))
                            .label("Confidence of the range")
                            .into_any_element(),
                    ),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
