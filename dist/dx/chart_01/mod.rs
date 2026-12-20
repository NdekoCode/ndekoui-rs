use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::axis::position_labels_of;
use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::demo::{WALK, WalkOptions, walk_steps, while_demonstrating};
use self::parts::format::{
    COUNT_FORMAT, change_words_of, day_labels_of, format_compact, format_count, js_round,
    percent_change_of,
};
use self::parts::legend::{Legend, LegendEntry};
use self::parts::morph_path::{LINE_STROKE, MorphPath};
use self::parts::path::{densify_of, line_path_of, plot_points_of, y_of};
use self::parts::plot::{PathLayer, PlotFrame};
use self::parts::random::seeded_random;
use self::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use self::parts::scale::{Scale, column_center_of, extent_of, nice_scale_of, sum_of, with_zero};
use self::parts::series_color::mark_color_of;
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::use_plot_width::use_plot_width;
use self::parts::use_reading::{reading_aloud, use_reading};
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::agent_run::SeriesSlot;
use crate::components::demonstration::{PRESS_LEAD_MS, hold, use_press};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

/// One line of the chart.
#[derive(Clone, Debug, PartialEq)]
struct LineSeries {
    id: &'static str,
    name: &'static str,
    /// Fixed per series, so a colour always names the same thing whatever else is shown.
    series: SeriesSlot,
    /// One value per label.
    values: Vec<f64>,
}

/// A source of visits and how its sample history is drawn: visits on the first day, the visits
/// gained each day, and how far a day strays from the trend.
struct Source {
    id: &'static str,
    name: &'static str,
    series: SeriesSlot,
    seed: u32,
    base: f64,
    growth: f64,
    swing: f64,
}

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

/// Every line is drawn through this many points, so a week can glide into a quarter.
const MORPH_POINTS: usize = 90;

const FALLBACK_WIDTH: f64 = 360.0;

const TITLE: &str = "Visits by source";

const POSITION_NOUN: &str = "day";

/// Twice the longest period, so every period has the same span before it to compare with.
const HISTORY_DAYS: usize = 180;

const WEEKEND_FACTOR: f64 = 0.72;

const REFERRAL: &str = "referral";

const SOURCES: [Source; 3] = [
    Source {
        id: "search",
        name: "Search",
        series: SeriesSlot::One,
        seed: 11,
        base: 96.0,
        growth: 0.42,
        swing: 14.0,
    },
    Source {
        id: "direct",
        name: "Direct",
        series: SeriesSlot::Two,
        seed: 23,
        base: 82.0,
        growth: 0.1,
        swing: 11.0,
    },
    Source {
        id: "referral",
        name: "Referral",
        series: SeriesSlot::Three,
        seed: 37,
        base: 34.0,
        growth: 0.16,
        swing: 8.0,
    },
];

const WALK_MONTH: [usize; 8] = [20, 21, 22, 23, 24, 25, 26, 27];

const WALK_QUARTER: [usize; 6] = [62, 66, 70, 74, 78, 82];

const WALK_WEEK: [usize; 4] = [2, 3, 4, 5];

fn visible_of(series: &[LineSeries], hidden_ids: &[String]) -> Vec<LineSeries> {
    series
        .iter()
        .filter(|entry| !is_hidden_in(hidden_ids, entry.id))
        .cloned()
        .collect()
}

fn is_hidden_in(hidden_ids: &[String], id: &str) -> bool {
    hidden_ids.iter().any(|hidden_id| hidden_id == id)
}

/// With every series off the plot keeps the scale of all of them, so its lines do not jump.
fn scale_of(series: &[LineSeries], visible: &[LineSeries]) -> Scale {
    let scaled = scaled_series_of(series, visible);
    let values: Vec<f64> = scaled
        .iter()
        .flat_map(|entry| entry.values.iter().copied())
        .collect();
    let extent = extent_of(&values);
    let domain = with_zero(extent);
    nice_scale_of(domain, MAX_LINES)
}

fn scaled_series_of<'a>(series: &'a [LineSeries], visible: &'a [LineSeries]) -> &'a [LineSeries] {
    if visible.is_empty() {
        return series;
    }
    visible
}

fn value_at(entry: &LineSeries, index: usize) -> f64 {
    entry.values.get(index).copied().unwrap_or(0.0)
}

fn top_at(entry: &LineSeries, index: usize, scale: &Scale) -> f64 {
    let value = value_at(entry, index);
    y_of(value, scale.domain(), PLOT_HEIGHT)
}

fn formatted_at(entry: &LineSeries, index: usize) -> String {
    let value = value_at(entry, index);
    format_count(value)
}

fn line_path_for(entry: &LineSeries, scale: &Scale) -> String {
    let points = plot_points_of(&entry.values, scale.domain(), PLOT_HEIGHT);
    let dense = densify_of(&points, MORPH_POINTS);
    line_path_of(&dense)
}

fn hidden_line_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "opacity-0";
    }
    ""
}

/// The bubble sits above the highest line at that position.
fn readout_top_of(visible: &[LineSeries], index: usize, scale: &Scale) -> f64 {
    visible
        .iter()
        .map(|entry| top_at(entry, index, scale))
        .reduce(f64::min)
        .unwrap_or(0.0)
}

fn toggled_ids_of(hidden_ids: &[String], id: &str) -> Vec<String> {
    if is_hidden_in(hidden_ids, id) {
        return hidden_ids
            .iter()
            .filter(|hidden_id| *hidden_id != id)
            .cloned()
            .collect();
    }
    let mut toggled = hidden_ids.to_vec();
    toggled.push(id.to_string());
    toggled
}

fn names_of(series: &[LineSeries]) -> String {
    let names: Vec<&str> = series.iter().map(|entry| entry.name).collect();
    names.join(", ")
}

fn summary_of(visible: &[LineSeries], labels: &[String]) -> String {
    let (Some(first), Some(last)) = (labels.first(), labels.last()) else {
        return "Nothing to draw yet.".to_string();
    };
    if visible.is_empty() {
        return "Every series is off.".to_string();
    }
    let names = names_of(visible);
    format!("{names}: one value per {POSITION_NOUN}, from {first} to {last}.")
}

fn legend_of(series: &[LineSeries], hidden_ids: &[String]) -> Vec<LegendEntry> {
    let count = series.len();
    series
        .iter()
        .map(|entry| LegendEntry {
            id: entry.id.to_string(),
            label: entry.name.to_string(),
            color: mark_color_of(entry.series, count).to_string(),
            is_off: is_hidden_in(hidden_ids, entry.id),
        })
        .collect()
}

fn rows_of(labels: &[String], visible: &[LineSeries]) -> Vec<DataRow> {
    labels
        .iter()
        .enumerate()
        .map(|(index, label)| DataRow {
            id: format!("{index}-{label}"),
            label: label.clone(),
            cells: visible
                .iter()
                .map(|entry| formatted_at(entry, index))
                .collect(),
        })
        .collect()
}

fn spoken_reading_of(visible: &[LineSeries], index: usize, label: &str) -> String {
    let readings: Vec<String> = visible
        .iter()
        .map(|entry| {
            let value = formatted_at(entry, index);
            format!("{} {value}", entry.name)
        })
        .collect();
    let reading_list = readings.join(", ");
    format!("{label}: {reading_list}")
}

fn rhythm_of(day: usize) -> f64 {
    let weekday = day % 7;
    if weekday >= 5 {
        return WEEKEND_FACTOR;
    }
    1.0
}

fn history_of(source: &Source) -> Vec<f64> {
    let mut random = seeded_random(source.seed);
    (0..HISTORY_DAYS)
        .map(|day| {
            let trend = source.base + source.growth * day as f64;
            let expected = trend * rhythm_of(day);
            let drift = random.draw() - 0.5;
            let visits = expected + drift * 2.0 * source.swing;
            let whole = js_round(visits);
            whole.max(0.0)
        })
        .collect()
}

fn histories_of() -> Vec<Vec<f64>> {
    SOURCES.iter().map(history_of).collect()
}

fn last_of<Item>(items: &[Item], count: usize) -> &[Item] {
    let start = items.len().saturating_sub(count);
    &items[start..]
}

fn series_of(histories: &[Vec<f64>], days: usize) -> Vec<LineSeries> {
    SOURCES
        .iter()
        .zip(histories)
        .map(|(source, history)| LineSeries {
            id: source.id,
            name: source.name,
            series: source.series,
            values: last_of(history, days).to_vec(),
        })
        .collect()
}

/// The visits of the sources still on the plot, over the period and over the same span before it.
fn totals_of(histories: &[Vec<f64>], days: usize, hidden_ids: &[String]) -> (f64, f64) {
    let mut current = 0.0;
    let mut previous = 0.0;
    for (source, history) in SOURCES.iter().zip(histories) {
        if is_hidden_in(hidden_ids, source.id) {
            continue;
        }
        let two_spans = last_of(history, days * 2);
        let split = days.min(two_spans.len());
        let (before, during) = two_spans.split_at(split);
        previous += sum_of(before);
        current += sum_of(during);
    }
    (current, previous)
}

fn days_of(period_id: &str) -> usize {
    match period_id {
        "7" => 7,
        "90" => 90,
        _ => 30,
    }
}

fn periods() -> Vec<Segment> {
    vec![
        Segment::new("7", "7 days"),
        Segment::new("30", "30 days"),
        Segment::new("90", "90 days"),
    ]
}

/// Lines for one to three series over the same positions, with a legend that takes a series off
/// the plot and puts it back, and a readout that follows the pointer or the arrow keys.
#[component]
fn LineChart(
    labels: Vec<String>,
    series: Vec<LineSeries>,
    hidden_ids: Vec<String>,
    on_hidden_ids_change: Callback<Vec<String>>,
    headline: Element,
    actions: Element,
    guide_index: Option<usize>,
    pressed_series_id: Option<String>,
) -> Element {
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let count = labels.len();
    let last_index = count.saturating_sub(1);
    let visible = visible_of(&series, &hidden_ids);
    let has_visible = !visible.is_empty();
    let has_series = !series.is_empty();
    let is_every_series_off = has_series && !has_visible;
    let scale = scale_of(&series, &visible);
    let series_count = series.len();
    let reading = use_reading(count, last_index, guide_index, None);
    let shown_index = reading.shown_index();
    let shown_label = labels.get(shown_index).cloned().unwrap_or_default();
    let readout_ratio = column_center_of(shown_index, count.max(1));
    let readout_top = readout_top_of(&visible, shown_index, &scale);
    let is_readout_shown = reading.is_active() && has_visible;
    let axis_labels = position_labels_of(&labels, plot_width.width(), None);
    let summary = summary_of(&visible, &labels);
    let legend = legend_of(&series, &hidden_ids);
    let rows = rows_of(&labels, &visible);
    let mut columns = vec![POSITION_NOUN.to_string()];
    columns.extend(visible.iter().map(|entry| entry.name.to_string()));
    let spoken_reading = spoken_reading_of(&visible, shown_index, &shown_label);
    let spoken = reading_aloud(reading.is_reading_by_keys(), spoken_reading);
    let hidden_now = hidden_ids.clone();
    let toggle_series = use_callback(move |id: String| {
        let next = toggled_ids_of(&hidden_now, &id);
        on_hidden_ids_change.call(next);
    });
    let tick_format = use_callback(format_compact);
    rsx! {
        ChartCard {
            title: TITLE,
            note: "Illustrative",
            summary,
            actions,
            class: "w-full",
            {headline}
            PlotFrame {
                label: "{TITLE}. Use the arrow keys to read each {POSITION_NOUN}.",
                scale: scale.clone(),
                height: PLOT_HEIGHT,
                format_tick: tick_format,
                axis_labels,
                plot_width,
                reading,
                PathLayer { height: PLOT_HEIGHT,
                    for entry in series.iter() {
                        MorphPath {
                            key: "{entry.id}",
                            d: line_path_for(entry, &scale),
                            class: cn(
                                &[
                                    LINE_STROKE,
                                    "transition-opacity duration-200",
                                    hidden_line_of(is_hidden_in(&hidden_ids, entry.id)),
                                ],
                            ),
                            style: format!("stroke:{}", mark_color_of(entry.series, series_count)),
                        }
                    }
                }
                if !has_series {
                    p { class: "text-muted-foreground absolute inset-0 flex items-center justify-center text-[13px]",
                        "Nothing to draw yet"
                    }
                }
                if is_every_series_off {
                    div { class: "absolute inset-0 flex flex-col items-center justify-center gap-2.5 text-center transition-opacity duration-200 starting:opacity-0",
                        p { class: "text-muted-foreground text-[13px]", "Every series is off" }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_hidden_ids_change.call(Vec::new()),
                            "Show all series"
                        }
                    }
                }
                Readout {
                    ratio: readout_ratio,
                    top: readout_top,
                    is_visible: is_readout_shown,
                    is_gliding: reading.is_gliding(),
                    marks: rsx! {
                        for entry in visible.iter() {
                            ReadoutDot {
                                key: "{entry.id}",
                                top: top_at(entry, shown_index, &scale),
                                color: mark_color_of(entry.series, series_count),
                            }
                        }
                    },
                    ReadoutTitle { "{shown_label}" }
                    for entry in visible.iter() {
                        ReadoutRow {
                            key: "{entry.id}",
                            value: formatted_at(entry, shown_index),
                            name: entry.name,
                            color: mark_color_of(entry.series, series_count),
                        }
                    }
                }
            }
            Legend {
                entries: legend,
                label: "Series, press one to take it off the plot",
                on_toggle: toggle_series,
                pressed_id: pressed_series_id,
            }
            LiveRegion { message: spoken }
            DataTable { caption: TITLE, columns, rows }
        }
    }
}

/// The visits of the period in one figure, and how they changed on the span before it.
#[component]
fn Headline(total: f64, change: String) -> Element {
    // Alone on its line, the phrase takes its new width at once: its words still roll, and no
    // width is animated frame by frame.
    let change_widths = vec![change.clone()];
    rsx! {
        div { class: "flex flex-col gap-0.5",
            p { class: "flex items-baseline gap-1.5",
                MotionNumber {
                    value: total,
                    format: COUNT_FORMAT,
                    class: "text-2xl leading-8 font-semibold",
                }
                span { class: "text-muted-foreground text-[13px]", "visits" }
            }
            p { class: "text-muted-foreground text-xs",
                WordRoll { text: change, labels: change_widths }
            }
        }
    }
}

/// Visits by source over 7, 30 or 90 days. The demonstration reads the month, switches to the
/// quarter, takes Referral off the plot and back, then reads a week.
#[component]
pub fn Chart01() -> Element {
    let histories = use_hook(histories_of);
    let day_labels = use_hook(|| day_labels_of("2026-01-01", HISTORY_DAYS, 1));
    let mut period_id = use_signal(|| String::from("30"));
    let mut hidden_ids = use_signal(Vec::<String>::new);
    let mut guide = use_signal(|| None::<usize>);
    let (pressed, press) = use_press::<&'static str>();
    let days = days_of(&period_id.read());
    let (current, previous) = totals_of(&histories, days, &hidden_ids.read());
    let percent = percent_change_of(current, previous);
    let reference = format!("the {days} days before");
    let change = change_words_of(percent, &reference);
    let mut change_period = move |next: String| {
        guide.set(None);
        period_id.set(next);
    };
    let toggle_referral = move || {
        let is_hidden = is_hidden_in(&hidden_ids.read(), REFERRAL);
        if is_hidden {
            hidden_ids.set(Vec::new());
            return;
        }
        hidden_ids.set(vec![REFERRAL.to_string()]);
    };
    let set_guide = move |position: usize| guide.set(Some(position));
    let month_walk = WalkOptions {
        start_after: 1100,
        step_ms: WALK.step_ms,
    };
    let quarter_walk = WalkOptions {
        start_after: 1000,
        step_ms: WALK.step_ms,
    };
    let week_walk = WalkOptions {
        start_after: 1000,
        step_ms: 420,
    };
    let press_lead = PRESS_LEAD_MS as f64;
    let mut steps = walk_steps(&WALK_MONTH, set_guide, month_walk);
    steps.push(AutoplayStep::new(900.0, move || {
        change_period(String::from("90"))
    }));
    steps.extend(walk_steps(&WALK_QUARTER, set_guide, quarter_walk));
    steps.push(AutoplayStep::new(900.0, move || guide.set(None)));
    steps.push(AutoplayStep::new(500.0, move || press.call(REFERRAL)));
    steps.push(AutoplayStep::new(press_lead, toggle_referral));
    steps.push(AutoplayStep::new(1700.0, move || press.call(REFERRAL)));
    steps.push(AutoplayStep::new(press_lead, toggle_referral));
    steps.push(AutoplayStep::new(1100.0, move || {
        change_period(String::from("7"))
    }));
    steps.extend(walk_steps(&WALK_WEEK, set_guide, week_walk));
    steps.push(AutoplayStep::new(900.0, move || {
        change_period(String::from("30"))
    }));
    steps.push(AutoplayStep::new(1200.0, hold));
    let options = AutoplayOptions::new().loop_after(2000.0).on_reset(move || {
        period_id.set(String::from("30"));
        hidden_ids.set(Vec::new());
        guide.set(None);
    });
    let (demo, kept) = use_chart_demo(steps, options);
    let is_demonstrating = demo.is_autoplaying();
    let guide_index = while_demonstrating(is_demonstrating, guide());
    let pressed_key = while_demonstrating(is_demonstrating, pressed());
    let pressed_series_id = pressed_key.map(str::to_string);
    let labels = last_of(&day_labels, days).to_vec();
    let series = series_of(&histories, days);
    let change_hidden_ids = use_callback(move |next: Vec<String>| hidden_ids.set(next));
    rsx! {
        div {
            class: "flex min-h-[24.5rem] w-full max-w-[34rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            LineChart {
                labels,
                series,
                hidden_ids: hidden_ids(),
                on_hidden_ids_change: change_hidden_ids,
                headline: rsx! {
                    Headline { total: current, change }
                },
                actions: rsx! {
                    Segments {
                        value: period_id(),
                        segments: periods(),
                        on_value_change: move |next: String| change_period(next),
                        label: "Period",
                    }
                },
                guide_index,
                pressed_series_id,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
