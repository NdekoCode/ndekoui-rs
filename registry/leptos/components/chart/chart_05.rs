use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::axis::{TickFormat, position_labels_of};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    COUNT_FORMAT, day_labels_of, format_compact, format_count, js_number, js_round,
};
use super::parts::morph_path::{LINE_STROKE, MorphPath};
use super::parts::path::{Point, VIEW_WIDTH, band_path_of, line_path_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{Scale, column_center_of, extent_of, nice_scale_of};
use super::parts::today_mark::TodayMark;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};
use super::parts::use_svg_id::use_svg_id;
use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

/// A week that happened.
#[derive(Clone, Debug, PartialEq)]
struct OutlookActual {
    label: String,
    value: f64,
}

/// A week that might happen: its most likely value and one standard deviation of the forecast,
/// which grows with the distance from today.
#[derive(Clone, Debug, PartialEq)]
struct OutlookForecast {
    label: String,
    median: f64,
    spread: f64,
}

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 360.0;

/// The band is three bands of the same faint tint, one inside the other, so its heart looks solid and its edges thin.
const BAND_LAYERS: [f64; 3] = [0.34, 0.67, 1.0];

const LAYER_OPACITY: f64 = 0.11;

/// The tint keeps this much of itself at the far end of the forecast.
const FAR_OPACITY: f64 = 0.35;

const BAND_TINT: &str = "stop-color:var(--primary)";

const FIGURE: &str = "text-foreground font-medium";

const TITLE: &str = "Signups a week";

const VALUE_NOUN: &str = "signups a week";

const POSITION_NOUN: &str = "week";

const WEEK_COUNT: usize = 20;

const PAST_SIGNUPS: [f64; 12] = [
    820.0, 860.0, 845.0, 910.0, 940.0, 925.0, 990.0, 1040.0, 1010.0, 1080.0, 1130.0, 1160.0,
];

/// The median and the spread of each week to come.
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

/// From the last weeks that happened into the weeks that might.
const WALK: [usize; 8] = [9, 10, 11, 12, 13, 14, 15, 16];

const GUIDE_WALK: WalkOptions = WalkOptions {
    start_after: 1100,
    step_ms: 300,
};

/// How many standard deviations each side of the median hold that share of the outcomes.
fn deviations_of(confidence: u32) -> f64 {
    match confidence {
        50 => 0.674,
        95 => 1.96,
        _ => 1.282,
    }
}

/// The axis is fitted to the widest band, so it stays still when the confidence changes.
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

/// Every position, the actuals then the forecast, and the scale they are drawn on.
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

/// A line through the forecast, from today outwards, `reach` standard deviations away from the
/// median. It leaves from the last actual value, where nothing is uncertain yet.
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

/// The value drawn at a position: what happened, or what is most likely, with its range.
#[derive(Clone, Debug, PartialEq)]
struct Reading {
    label: String,
    value: f64,
    /// `None` for a position that already happened.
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

/// What happened up to today, and what might happen after it as a band that widens with the
/// distance. The band holds the share of likely outcomes the confidence names.
#[component]
fn OutlookChart(
    #[prop(into)] confidence: Signal<u32>,
    #[prop(into)] guide_index: Signal<Option<usize>>,
    #[prop(into)] actions: ViewFn,
) -> impl IntoView {
    let (actuals, forecast) = weeks_of();
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let fade_id = use_svg_id("outlook-fade");
    let count = actuals.len() + forecast.len();
    let today_index = actuals.len().saturating_sub(1);
    let last_index = count.saturating_sub(1);
    let scale = scale_of(&actuals, &forecast);
    let plot = Plot {
        count: count.max(1),
        scale: &scale,
    };
    let actual_points = actual_points_of(&actuals, &plot);
    let fallback_today = Point {
        x: 0.0,
        y: PLOT_HEIGHT,
    };
    let today = actual_points.last().copied().unwrap_or(fallback_today);
    let median = edge_of(today, &forecast, 0.0, &plot);
    let band_paths: Vec<[String; 3]> = [50, 80, 95]
        .iter()
        .map(|confidence| {
            let deviations = deviations_of(*confidence);
            BAND_LAYERS.map(|layer| band_of(today, &forecast, deviations * layer, &plot))
        })
        .collect();
    let band_paths = StoredValue::new(band_paths);
    let today_share = today.x / VIEW_WIDTH;
    let labels: Vec<String> = actuals
        .iter()
        .map(|point| point.label.clone())
        .chain(forecast.iter().map(|point| point.label.clone()))
        .collect();
    let actuals = StoredValue::new(actuals);
    let forecast = StoredValue::new(forecast);
    let labels = StoredValue::new(labels);
    let reading_at_index = move |index: usize, confidence: u32| {
        let deviations = deviations_of(confidence);
        actuals.with_value(|actuals| {
            forecast.with_value(|forecast| reading_at(index, actuals, forecast, deviations))
        })
    };
    let reading = use_reading(Signal::stored(count), last_index, guide_index, None);
    let shown = Memo::new(move |_| reading_at_index(reading.shown_index(), confidence.get()));
    let domain = scale.domain();
    let shown_top = Signal::derive(move || y_of(shown.get().value, domain, PLOT_HEIGHT));
    let bubble_top = Signal::derive(move || {
        let shown = shown.get();
        let high = shown.range.map_or(shown.value, |range| range.high);
        y_of(high, domain, PLOT_HEIGHT)
    });
    let is_readout_shown = Signal::derive(move || {
        let has_values = count > 0;
        reading.is_active() && has_values
    });
    let horizon = Memo::new(move |_| reading_at_index(last_index, confidence.get()));
    let horizon_low = Signal::derive(move || horizon_end_of(&horizon.get(), low_of));
    let horizon_high = Signal::derive(move || horizon_end_of(&horizon.get(), high_of));
    let horizon_label = move || horizon.get().label;
    let confidence_value = Signal::derive(move || f64::from(confidence.get()));
    let summary = Signal::derive(move || {
        let actual_count = actuals.with_value(|actuals| actuals.len());
        let forecast_count = forecast.with_value(|forecast| forecast.len());
        let confidence = confidence.get();
        format!(
            "{VALUE_NOUN}: {actual_count} positions of history and {forecast_count} of forecast, one per {POSITION_NOUN}, with the range that holds {confidence}% of likely outcomes."
        )
    });
    let rows = Signal::derive(move || {
        let confidence = confidence.get();
        labels.with_value(|labels| {
            labels
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    let row = reading_at_index(index, confidence);
                    DataRow {
                        id: format!("{index}-{label}"),
                        label: label.clone(),
                        cells: cells_of(&row),
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    let caption = Signal::derive(move || {
        let confidence = confidence.get();
        format!("{TITLE}, with the range at {confidence}% confidence")
    });
    let columns = vec![
        POSITION_NOUN.to_string(),
        VALUE_NOUN.to_string(),
        "Likely low".to_string(),
        "Likely high".to_string(),
    ];
    let spoken = Signal::derive(move || {
        let spoken = spoken_of(&shown.get(), confidence.get());
        reading_aloud(reading.is_reading_by_keys(), spoken)
    });
    let axis_labels = Signal::derive(move || {
        let width = plot_width.width();
        labels.with_value(|labels| position_labels_of(labels, width, Some(today_index)))
    });
    let ratio = Signal::derive(move || column_center_of(reading.shown_index(), count.max(1)));
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let shown_label = move || shown.get().label;
    let shown_value = Signal::derive(move || format_count(shown.get().value));
    let shown_range = move || shown.get().range;
    let readout_rows = move || {
        let Some(range) = shown_range() else {
            return view! {
                <ReadoutRow value=shown_value name=VALUE_NOUN color="var(--primary)" />
            }
            .into_any();
        };
        let low = format_count(range.low);
        let high = format_count(range.high);
        view! {
            <ReadoutRow value=shown_value name="most likely" color="var(--primary)" />
            <span class="text-muted-foreground">
                "Likely between "
                <span class="text-foreground font-medium tabular-nums">{low}</span>
                " and "
                <span class="text-foreground font-medium tabular-nums">{high}</span>
            </span>
        }
        .into_any()
    };
    let bands = move || {
        let index = match confidence.get() {
            50 => 0,
            95 => 2,
            _ => 1,
        };
        band_paths.with_value(|band_paths| band_paths[index].clone())
    };
    let band_style = format!("fill:url(#{fade_id});fill-opacity:{LAYER_OPACITY}");
    let band_layers = (0..BAND_LAYERS.len())
        .map(|layer_index| {
            let d = Signal::derive(move || bands()[layer_index].clone());
            let style = band_style.clone();
            view! { <MorphPath d=d style=style /> }
        })
        .collect_view();
    let median_d = line_path_of(&median);
    let actual_d = line_path_of(&actual_points);
    let median_class = cn(&[LINE_STROKE, "stroke-primary/70 [stroke-dasharray:5_5]"]);
    let actual_class = cn(&[LINE_STROKE, "stroke-primary"]);
    let today_x = js_number(today.x);
    let view_width = js_number(VIEW_WIDTH);
    let far_opacity = js_number(FAR_OPACITY);
    let format_tick: TickFormat = format_compact;
    let plot_label = format!("{TITLE}. Use the arrow keys to read each {POSITION_NOUN}.");
    view! {
        <ChartCard
            title=TITLE
            note="Illustrative"
            summary=summary
            actions=actions
            class="w-full"
        >
            <p class="text-muted-foreground text-sm leading-6 text-pretty">
                "Likely " <MotionNumber value=horizon_low format=COUNT_FORMAT class=FIGURE /> " to "
                <MotionNumber value=horizon_high format=COUNT_FORMAT class=FIGURE /> " "
                {VALUE_NOUN} " by " <span class=FIGURE>{horizon_label}</span> ", at "
                <MotionNumber value=confidence_value suffix="%" class=FIGURE /> " confidence"
            </p>
            <PlotFrame
                label=plot_label
                scale=scale.clone()
                height=PLOT_HEIGHT
                format_tick=format_tick
                axis_labels=axis_labels
                plot_width=plot_width
                reading=reading
            >
                <PathLayer height=PLOT_HEIGHT>
                    <defs>
                        <linearGradient
                            id=fade_id
                            gradientUnits="userSpaceOnUse"
                            x1=today_x
                            x2=view_width
                            y1="0"
                            y2="0"
                        >
                            <stop offset="0" style=BAND_TINT></stop>
                            <stop offset="1" stop-opacity=far_opacity style=BAND_TINT></stop>
                        </linearGradient>
                    </defs>
                    {band_layers}
                    <MorphPath d=median_d class=median_class />
                    <MorphPath d=actual_d class=actual_class />
                </PathLayer>
                <TodayMark ratio=today_share top=today.y />
                <Readout
                    ratio=ratio
                    top=bubble_top
                    is_visible=is_readout_shown
                    is_gliding=is_gliding
                    marks=move || view! { <ReadoutDot top=shown_top color="var(--primary)" /> }
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    {readout_rows}
                </Readout>
            </PlotFrame>
            <LiveRegion message=spoken />
            <DataTable caption=caption columns=columns rows=rows />
        </ChartCard>
    }
    .into_any()
}

fn confidence_of(id: &str) -> u32 {
    match id {
        "50" => 50,
        "95" => 95,
        _ => 80,
    }
}

/// Signups a week, with a forecast band that widens past today. The confidence switch narrows or
/// widens the band, and the sentence above rolls to the range at the horizon.
#[component]
pub fn Chart05() -> impl IntoView {
    let confidence_id = RwSignal::new(String::from("80"));
    let guide = RwSignal::new(None::<usize>);
    let set_guide = move |position: usize| guide.set(Some(position));
    let mut steps = walk_steps(&WALK, set_guide, GUIDE_WALK);
    steps.push(AutoplayStep::new(1300.0, move || {
        confidence_id.set(String::from("95"));
    }));
    steps.push(AutoplayStep::new(1900.0, move || {
        confidence_id.set(String::from("50"));
    }));
    steps.push(AutoplayStep::new(1900.0, move || {
        confidence_id.set(String::from("80"));
    }));
    steps.push(AutoplayStep::new(1500.0, move || guide.set(None)));
    steps.push(AutoplayStep::new(800.0, hold));
    let options = AutoplayOptions::new().loop_after(1800.0).on_reset(move || {
        confidence_id.set(String::from("80"));
        guide.set(None);
    });
    let demo = use_chart_demo(steps, options);
    let guide_index = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        while_demonstrating(is_demonstrating, guide.get())
    });
    let confidence = Signal::derive(move || confidence_of(&confidence_id.get()));
    let segments = vec![
        Segment::new("50", "50%"),
        Segment::new("80", "80%"),
        Segment::new("95", "95%"),
    ];
    let segments = StoredValue::new(segments);
    let change_confidence = Callback::new(move |id: String| confidence_id.set(id));
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[22.5rem] w-full max-w-[34rem]">
            <OutlookChart
                confidence=confidence
                guide_index=guide_index
                actions=move || {
                    view! {
                        <Segments
                            value=confidence_id
                            segments=segments.get_value()
                            on_value_change=change_confidence
                            label="Confidence of the range"
                        />
                    }
                }
            />
        </div>
    }
}
