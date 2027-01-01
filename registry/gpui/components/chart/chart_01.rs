use gpui::Empty;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::axis::position_labels_of;
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WALK, WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    COUNT_FORMAT, change_words_of, day_labels_of, format_compact, format_count, js_round,
    percent_change_of,
};
use super::parts::legend::{Legend, LegendEntry};
use super::parts::morph_path::{MorphPath, line_stroke_look};
use super::parts::path::{densify_of, line_path_of, plot_points_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::random::seeded_random;
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{Scale, column_center_of, extent_of, nice_scale_of, sum_of, with_zero};
use super::parts::series_color::mark_color_of;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};

#[derive(Clone, Debug, PartialEq)]
struct LineSeries {
    id: &'static str,
    name: &'static str,
    series: SeriesSlot,
    values: Vec<f64>,
}

#[derive(Clone)]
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

const MORPH_POINTS: usize = 90;

const FALLBACK_WIDTH: f64 = 360.0;

const TITLE: &str = "Visits by source";

const POSITION_NOUN: &str = "day";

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

fn hidden_line_of(is_hidden: bool) -> Look {
    if is_hidden {
        return Look::new().opacity(0.0);
    }
    Look::new()
}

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
            color: mark_color_of(entry.series, count),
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

struct LineChart {
    key: Key,
    labels: Vec<String>,
    series: Vec<LineSeries>,
    hidden_ids: Vec<String>,
    on_hidden_ids_change: Callback<Vec<String>>,
    headline: AnyElement,
    actions: AnyElement,
    guide_index: Option<usize>,
    pressed_series_id: Option<String>,
}

component!(LineChart);

impl LineChart {
    #[track_caller]
    pub fn new(labels: Vec<String>, series: Vec<LineSeries>, hidden_ids: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            labels,
            series,
            hidden_ids,
            on_hidden_ids_change: Callback::new(|_| {}),
            headline: Empty.into_any_element(),
            actions: Empty.into_any_element(),
            guide_index: None,
            pressed_series_id: None,
        }
    }

    pub fn on_hidden_ids_change(
        mut self,
        on_hidden_ids_change: impl Fn(Vec<String>) + 'static,
    ) -> Self {
        self.on_hidden_ids_change = Callback::new(on_hidden_ids_change);
        self
    }

    pub fn headline(mut self, headline: impl IntoElement) -> Self {
        self.headline = headline.into_any_element();
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = actions.into_any_element();
        self
    }

    pub fn guide_index(mut self, guide_index: usize) -> Self {
        self.guide_index = Some(guide_index);
        self
    }

    pub fn pressed_series_id(mut self, pressed_series_id: impl Into<String>) -> Self {
        self.pressed_series_id = Some(pressed_series_id.into());
        self
    }
}

impl RenderOnce for LineChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            labels,
            series,
            hidden_ids,
            on_hidden_ids_change,
            headline,
            actions,
            guide_index,
            pressed_series_id,
            ..
        } = self;

        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let count = labels.len();
        let last_index = count.saturating_sub(1);
        let visible = visible_of(&series, &hidden_ids);
        let has_visible = !visible.is_empty();
        let has_series = !series.is_empty();
        let is_every_series_off = has_series && !has_visible;
        let scale = scale_of(&series, &visible);
        let series_count = series.len();
        let reading = use_reading(window, cx, count, last_index, guide_index, None);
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
        let toggle_series = use_callback(window, cx, {
            let on_hidden_ids_change = on_hidden_ids_change.clone();
            move |id: String| {
                let next = toggled_ids_of(&hidden_now, &id);
                on_hidden_ids_change.call(next);
            }
        });
        let tick_format = use_callback(window, cx, format_compact);
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note("Illustrative")
            .summary(summary)
            .actions(actions)
            .child(headline)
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
                        .children(series.iter().map(|entry| {
                            MorphPath::new()
                                .key(entry.id)
                                .look(cn([
                                    cn([
                                        line_stroke_look(),
                                        Look::new().transition(Moves::OPACITY, 200, Curve::Default),
                                        hidden_line_of(is_hidden_in(&hidden_ids, entry.id)),
                                    ]),
                                    Look::new().stroke(mark_color_of(entry.series, series_count)),
                                ]))
                                .d(line_path_for(entry, &scale))
                        })),
                )
                .when(!has_series, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(13.0)),
                            )
                            .child("Nothing to draw yet"),
                    )
                })
                .when(is_every_series_off, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap_2p5()
                                    .text_center()
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Every series is off"),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_hidden_ids_change.call(Vec::new()))
                                    .child("Show all series"),
                            ),
                    )
                })
                .child(
                    Readout::new()
                        .ratio(readout_ratio)
                        .top(readout_top)
                        .is_visible(is_readout_shown)
                        .is_gliding(reading.is_gliding())
                        .marks(
                            Roots::new()
                                .children(visible.iter().map(|entry| {
                                    ReadoutDot::new()
                                        .color(mark_color_of(entry.series, series_count))
                                        .key(entry.id)
                                        .top(top_at(entry, shown_index, &scale))
                                }))
                                .into_any_element(),
                        )
                        .child(ReadoutTitle::new().child(shown_label))
                        .children(visible.iter().map(|entry| {
                            ReadoutRow::new()
                                .key(entry.id)
                                .value(formatted_at(entry, shown_index))
                                .name(entry.name)
                                .color(mark_color_of(entry.series, series_count))
                        })),
                ),
            )
            .child(
                Legend::new(legend)
                    .label("Series, press one to take it off the plot")
                    .on_toggle(move |event| toggle_series.call(event))
                    .when_some(pressed_series_id, |parent, pressed_id| {
                        parent.pressed_id(pressed_id)
                    }),
            )
            .child(LiveRegion::new().message(spoken))
            .child(DataTable::new(columns, rows).caption(TITLE))
    }
}

struct Headline {
    key: Key,
    total: f64,
    change: String,
}

component!(Headline);

impl Headline {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            total: 0.0,
            change: String::new(),
        }
    }

    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }

    pub fn change(mut self, change: impl Into<String>) -> Self {
        self.change = change.into();
        self
    }
}

impl RenderOnce for Headline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { total, change, .. } = self;

        let change_widths = vec![change.clone()];
        div()
            .look(Look::new().flex().flex_col().gap_0p5())
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_1p5())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(total)
                            .format(COUNT_FORMAT),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("visits"),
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
                    .child(WordRoll::new().text(change).labels(change_widths)),
            )
    }
}

pub struct Chart01 {
    key: Key,
}

component!(Chart01);
ndekoui_gpui::default_new!(Chart01);

#[allow(dead_code)]
impl Chart01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let histories = use_hook(window, cx, histories_of);
        let day_labels = use_hook(window, cx, || day_labels_of("2026-01-01", HISTORY_DAYS, 1));
        let period_id = use_signal(window, cx, || String::from("30"));
        let hidden_ids = use_signal(window, cx, Vec::<String>::new);
        let guide = use_signal(window, cx, || None::<usize>);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let days = days_of(&period_id.read());
        let (current, previous) = totals_of(&histories, days, &hidden_ids.read());
        let percent = percent_change_of(current, previous);
        let reference = format!("the {days} days before");
        let change = change_words_of(percent, &reference);
        let change_period = {
            let guide = guide.clone();
            let period_id = period_id.clone();
            move |next: String| {
                guide.set(None);
                period_id.set(next);
            }
        };
        let toggle_referral = {
            let hidden_ids = hidden_ids.clone();
            move || {
                let is_hidden = is_hidden_in(&hidden_ids.read(), REFERRAL);
                if is_hidden {
                    hidden_ids.set(Vec::new());
                    return;
                }
                hidden_ids.set(vec![REFERRAL.to_string()]);
            }
        };
        let set_guide = {
            let guide = guide.clone();
            move |position: usize| guide.set(Some(position))
        };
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
        steps.push(AutoplayStep::new(900.0, {
            let change_period = change_period.clone();
            move || change_period(String::from("90"))
        }));
        steps.extend(walk_steps(&WALK_QUARTER, set_guide, quarter_walk));
        steps.push(AutoplayStep::new(900.0, {
            let guide = guide.clone();
            move || guide.set(None)
        }));
        steps.push(AutoplayStep::new(500.0, {
            let press = press.clone();
            move || press.call(REFERRAL)
        }));
        steps.push(AutoplayStep::new(press_lead, toggle_referral));
        steps.push(AutoplayStep::new(1700.0, move || press.call(REFERRAL)));
        steps.push(AutoplayStep::new(press_lead, toggle_referral));
        steps.push(AutoplayStep::new(1100.0, {
            let change_period = change_period.clone();
            move || change_period(String::from("7"))
        }));
        steps.extend(walk_steps(&WALK_WEEK, set_guide, week_walk));
        steps.push(AutoplayStep::new(900.0, {
            let change_period = change_period.clone();
            move || change_period(String::from("30"))
        }));
        steps.push(AutoplayStep::new(1200.0, hold));
        let options = AutoplayOptions::new().loop_after(2000.0).on_reset({
            let guide = guide.clone();
            let hidden_ids = hidden_ids.clone();
            let period_id = period_id.clone();
            move || {
                period_id.set(String::from("30"));
                hidden_ids.set(Vec::new());
                guide.set(None);
            }
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let is_demonstrating = demo.is_autoplaying();
        let guide_index = while_demonstrating(is_demonstrating, guide());
        let pressed_key = while_demonstrating(is_demonstrating, pressed());
        let pressed_series_id = pressed_key.map(str::to_string);
        let labels = last_of(&day_labels, days).to_vec();
        let series = series_of(&histories, days);
        let change_hidden_ids = use_callback(window, cx, {
            let hidden_ids = hidden_ids.clone();
            move |next: Vec<String>| hidden_ids.set(next)
        });
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(24.5))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                LineChart::new(labels, series, hidden_ids())
                    .on_hidden_ids_change(move |event| change_hidden_ids.call(event))
                    .headline(
                        Headline::new()
                            .total(current)
                            .change(change)
                            .into_any_element(),
                    )
                    .actions(
                        Segments::new()
                            .value(period_id())
                            .segments(periods())
                            .on_value_change(move |next: String| change_period(next))
                            .label("Period")
                            .into_any_element(),
                    )
                    .when_some(guide_index, |parent, guide_index| {
                        parent.guide_index(guide_index)
                    })
                    .when_some(pressed_series_id, |parent, pressed_series_id| {
                        parent.pressed_series_id(pressed_series_id)
                    }),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
