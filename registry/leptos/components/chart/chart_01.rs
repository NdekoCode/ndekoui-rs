use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::axis::{TickFormat, position_labels_of};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WALK, WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    COUNT_FORMAT, change_words_of, day_labels_of, format_compact, format_count, js_round,
    percent_change_of,
};
use super::parts::legend::{Legend, LegendEntry};
use super::parts::morph_path::{LINE_STROKE, MorphPath};
use super::parts::path::{densify_of, line_path_of, plot_points_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::random::seeded_random;
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{Scale, column_center_of, extent_of, nice_scale_of, sum_of, with_zero};
use super::parts::series_color::mark_color_of;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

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
    #[prop(into)] labels: Signal<Vec<String>>,
    #[prop(into)] series: Signal<Vec<LineSeries>>,
    #[prop(into)] hidden_ids: Signal<Vec<String>>,
    on_hidden_ids_change: Callback<Vec<String>>,
    #[prop(into)] headline: ViewFn,
    #[prop(into)] actions: ViewFn,
    #[prop(into)] guide_index: Signal<Option<usize>>,
    #[prop(into)] pressed_series_id: Signal<Option<String>>,
) -> impl IntoView {
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let count = Signal::derive(move || labels.with(Vec::len));
    let default_index = count.get_untracked().saturating_sub(1);
    let visible = Memo::new(move |_| {
        series.with(|series| hidden_ids.with(|hidden_ids| visible_of(series, hidden_ids)))
    });
    let scale =
        Memo::new(move |_| series.with(|series| visible.with(|visible| scale_of(series, visible))));
    let has_visible = move || visible.with(|visible| !visible.is_empty());
    let has_series = move || series.with(|series| !series.is_empty());
    let is_every_series_off = move || {
        let has_series = has_series();
        let has_visible = has_visible();
        has_series && !has_visible
    };
    let reading = use_reading(count, default_index, guide_index, None);
    let shown_label = Signal::derive(move || {
        let index = reading.shown_index();
        labels.with(|labels| labels.get(index).cloned().unwrap_or_default())
    });
    let readout_ratio = Signal::derive(move || {
        let count = count.get().max(1);
        column_center_of(reading.shown_index(), count)
    });
    let readout_top = Signal::derive(move || {
        let index = reading.shown_index();
        let scale = scale.get();
        visible.with(|visible| readout_top_of(visible, index, &scale))
    });
    let is_readout_shown = Signal::derive(move || {
        let has_visible = has_visible();
        reading.is_active() && has_visible
    });
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let axis_labels = Signal::derive(move || {
        let width = plot_width.width();
        labels.with(|labels| position_labels_of(labels, width, None))
    });
    let summary = Signal::derive(move || {
        visible.with(|visible| labels.with(|labels| summary_of(visible, labels)))
    });
    let legend = Signal::derive(move || {
        series.with(|series| hidden_ids.with(|hidden_ids| legend_of(series, hidden_ids)))
    });
    let rows = Signal::derive(move || {
        labels.with(|labels| visible.with(|visible| rows_of(labels, visible)))
    });
    let columns = Signal::derive(move || {
        let mut columns = vec![POSITION_NOUN.to_string()];
        visible.with(|visible| columns.extend(visible.iter().map(|entry| entry.name.to_string())));
        columns
    });
    let spoken = Signal::derive(move || {
        let index = reading.shown_index();
        let label = shown_label.get();
        let spoken_reading = visible.with(|visible| spoken_reading_of(visible, index, &label));
        reading_aloud(reading.is_reading_by_keys(), spoken_reading)
    });
    let toggle_series = Callback::new(move |id: String| {
        let next = hidden_ids.with_untracked(|hidden_ids| toggled_ids_of(hidden_ids, &id));
        on_hidden_ids_change.run(next);
    });
    let show_all = Callback::new(move |_| on_hidden_ids_change.run(Vec::new()));
    let paths = series.with_untracked(|list| {
        list.iter()
            .enumerate()
            .map(|(index, entry)| {
                let id = entry.id;
                let d = Signal::derive(move || {
                    let scale = scale.get();
                    series.with(|list| {
                        list.get(index)
                            .map(|entry| line_path_for(entry, &scale))
                            .unwrap_or_default()
                    })
                });
                let class = Signal::derive(move || {
                    let is_hidden = hidden_ids.with(|hidden_ids| is_hidden_in(hidden_ids, id));
                    cn(&[
                        LINE_STROKE,
                        "transition-opacity duration-200",
                        hidden_line_of(is_hidden),
                    ])
                });
                let style = Signal::derive(move || {
                    let color = series.with(|list| {
                        let count = list.len();
                        list.get(index)
                            .map_or("", |entry| mark_color_of(entry.series, count))
                    });
                    format!("stroke:{color}")
                });
                view! { <MorphPath d=d class=class style=style /> }
            })
            .collect_view()
    });
    let dots = move || {
        let index = reading.shown_index();
        let scale = scale.get();
        let series_count = series.with(Vec::len);
        visible
            .get()
            .into_iter()
            .map(|entry| {
                let top = top_at(&entry, index, &scale);
                let color = mark_color_of(entry.series, series_count).to_string();
                view! { <ReadoutDot top=top color=color /> }
            })
            .collect_view()
    };
    let readout_rows = move || {
        let index = reading.shown_index();
        let series_count = series.with(Vec::len);
        visible
            .get()
            .into_iter()
            .map(|entry| {
                let value = formatted_at(&entry, index);
                let color = mark_color_of(entry.series, series_count).to_string();
                view! { <ReadoutRow value=value name=entry.name color=color /> }
            })
            .collect_view()
    };
    let nothing_to_draw = move || {
        let is_empty = !has_series();
        is_empty.then(|| {
            view! {
                <p class="text-muted-foreground absolute inset-0 flex items-center justify-center text-[13px]">
                    "Nothing to draw yet"
                </p>
            }
        })
    };
    let every_series_off = move || {
        is_every_series_off().then(|| {
            view! {
                <div class="absolute inset-0 flex flex-col items-center justify-center gap-2.5 text-center transition-opacity duration-200 starting:opacity-0">
                    <p class="text-muted-foreground text-[13px]">"Every series is off"</p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=show_all
                    >
                        "Show all series"
                    </Button>
                </div>
            }
        })
    };
    let format_tick: TickFormat = format_compact;
    let plot_label = format!("{TITLE}. Use the arrow keys to read each {POSITION_NOUN}.");
    view! {
        <ChartCard title=TITLE note="Illustrative" summary=summary actions=actions class="w-full">
            {headline.run()}
            <PlotFrame
                label=plot_label
                scale=scale
                height=PLOT_HEIGHT
                format_tick=format_tick
                axis_labels=axis_labels
                plot_width=plot_width
                reading=reading
            >
                <PathLayer height=PLOT_HEIGHT>{paths}</PathLayer>
                {nothing_to_draw}
                {every_series_off}
                <Readout
                    ratio=readout_ratio
                    top=readout_top
                    is_visible=is_readout_shown
                    is_gliding=is_gliding
                    marks=move || dots
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    {readout_rows}
                </Readout>
            </PlotFrame>
            <Legend
                entries=legend
                label="Series, press one to take it off the plot"
                on_toggle=toggle_series
                pressed_id=pressed_series_id
            />
            <LiveRegion message=spoken />
            <DataTable caption=TITLE columns=columns rows=rows />
        </ChartCard>
    }
    .into_any()
}

/// The visits of the period in one figure, and how they changed on the span before it.
#[component]
fn Headline(
    #[prop(into)] total: Signal<f64>,
    #[prop(into)] change: Signal<String>,
) -> impl IntoView {
    // Alone on its line, the phrase takes its new width at once: its words still roll, and no
    // width is animated frame by frame.
    let change_widths = Signal::derive(move || vec![change.get()]);
    view! {
        <div class="flex flex-col gap-0.5">
            <p class="flex items-baseline gap-1.5">
                <MotionNumber
                    value=total
                    format=COUNT_FORMAT
                    class="text-2xl leading-8 font-semibold"
                />
                <span class="text-muted-foreground text-[13px]">"visits"</span>
            </p>
            <p class="text-muted-foreground text-xs">
                <WordRoll text=change labels=change_widths />
            </p>
        </div>
    }
}

/// Visits by source over 7, 30 or 90 days. The demonstration reads the month, switches to the
/// quarter, takes Referral off the plot and back, then reads a week.
#[component]
pub fn Chart01() -> impl IntoView {
    let histories = StoredValue::new(histories_of());
    let day_labels = StoredValue::new(day_labels_of("2026-01-01", HISTORY_DAYS, 1));
    let period_id = RwSignal::new(String::from("30"));
    let hidden_ids = RwSignal::new(Vec::<String>::new());
    let guide = RwSignal::new(None::<usize>);
    let (pressed, press) = use_press::<&'static str>();
    let days = Memo::new(move |_| days_of(&period_id.get()));
    let totals = Memo::new(move |_| {
        let days = days.get();
        hidden_ids.with(|hidden_ids| {
            histories.with_value(|histories| totals_of(histories, days, hidden_ids))
        })
    });
    let total = Signal::derive(move || totals.get().0);
    let change = Signal::derive(move || {
        let (current, previous) = totals.get();
        let percent = percent_change_of(current, previous);
        let days = days.get();
        let reference = format!("the {days} days before");
        change_words_of(percent, &reference)
    });
    let change_period = move |next: String| {
        guide.set(None);
        period_id.set(next);
    };
    let toggle_referral = move || {
        hidden_ids.update(|current| {
            if is_hidden_in(current, REFERRAL) {
                current.clear();
                return;
            }
            *current = vec![REFERRAL.to_string()];
        });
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
    steps.push(AutoplayStep::new(500.0, move || press.run(REFERRAL)));
    steps.push(AutoplayStep::new(press_lead, toggle_referral));
    steps.push(AutoplayStep::new(1700.0, move || press.run(REFERRAL)));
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
    let demo = use_chart_demo(steps, options);
    let guide_index = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        while_demonstrating(is_demonstrating, guide.get())
    });
    let pressed_series_id = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        let pressed = while_demonstrating(is_demonstrating, pressed.get());
        pressed.map(str::to_string)
    });
    let labels = Signal::derive(move || {
        let days = days.get();
        day_labels.with_value(|labels| last_of(labels, days).to_vec())
    });
    let series = Signal::derive(move || {
        let days = days.get();
        histories.with_value(|histories| series_of(histories, days))
    });
    let change_hidden_ids = Callback::new(move |next: Vec<String>| hidden_ids.set(next));
    let pick_period = Callback::new(change_period);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[24.5rem] w-full max-w-[34rem]">
            <LineChart
                labels=labels
                series=series
                hidden_ids=hidden_ids
                on_hidden_ids_change=change_hidden_ids
                headline=move || view! { <Headline total=total change=change /> }
                actions=move || {
                    view! {
                        <Segments
                            value=period_id
                            segments=periods()
                            on_value_change=pick_period
                            label="Period"
                        />
                    }
                }
                guide_index=guide_index
                pressed_series_id=pressed_series_id
            />
        </div>
    }
}
