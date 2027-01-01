use gpui::{Empty, Role};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::live_region::LiveRegion;

use super::parts::axis::position_labels_of;
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    change_words_of, day_labels_of, format_compact, format_count, format_usd, percent_change_of,
};
use super::parts::morph_path::{MorphPath, line_stroke_look};
use super::parts::path::{
    Point, VIEW_WIDTH, area_path_of, densify_of, line_path_of, plot_points_of, y_of,
};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{column_center_of, extent_of, nice_scale_of, sum_of, with_zero};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};

type ValueFormat = fn(f64) -> String;

const SPARK_HEIGHT: f64 = 28.0;

const SPARK_INSET: f64 = 4.0;

const SPARK_INSETS: f64 = 2.0 * SPARK_INSET;

const SPARK_DRAWN_HEIGHT: f64 = SPARK_HEIGHT - SPARK_INSETS;

const PLOT_HEIGHT: f64 = 160.0;

const MAX_LINES: f64 = 4.0;

const MORPH_POINTS: usize = 60;

const FALLBACK_WIDTH: f64 = 360.0;

const WEEK: usize = 7;

const TITLE: &str = "This week against last week";

const POSITION_NOUN: &str = "day";

fn tab_look() -> Look {
    Look::new()
        .group("tile")
        .flex()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .items_start()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_2()
        .pt_2()
        .pb_3()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn indicator_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .h_0p5()
        .using(|look, vars| {
            look.w(vars.px("active-tab-width") + px(-16.0)).translate(
                vars.px("active-tab-left") + px(8.0),
                vars.px("active-tab-top") + vars.px("active-tab-height") + px(-2.0),
            )
        })
        .rounded_full()
        .transition(Moves::MOVE | Moves::SIZE, 300, Curve::OutStrong)
}

const WALK: [usize; 5] = [8, 9, 10, 11, 12];

const GUIDE_WALK: WalkOptions = WalkOptions {
    start_after: 1100,
    step_ms: 320,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MetricId {
    Signups,
    Trials,
    Conversions,
    Revenue,
}

struct Metric {
    id: MetricId,
    label: &'static str,
    values: [f64; 14],
    format: ValueFormat,
    format_tick: ValueFormat,
}

static METRICS: [Metric; 4] = [
    Metric {
        id: MetricId::Signups,
        label: "Signups",
        values: [
            48.0, 52.0, 55.0, 49.0, 51.0, 38.0, 35.0, 56.0, 61.0, 63.0, 58.0, 64.0, 44.0, 41.0,
        ],
        format: format_count,
        format_tick: format_compact,
    },
    Metric {
        id: MetricId::Trials,
        label: "Trials started",
        values: [
            19.0, 22.0, 21.0, 24.0, 20.0, 14.0, 12.0, 22.0, 25.0, 24.0, 27.0, 23.0, 15.0, 13.0,
        ],
        format: format_count,
        format_tick: format_compact,
    },
    Metric {
        id: MetricId::Conversions,
        label: "New customers",
        values: [
            6.0, 7.0, 5.0, 8.0, 6.0, 4.0, 3.0, 5.0, 6.0, 6.0, 7.0, 5.0, 3.0, 3.0,
        ],
        format: format_count,
        format_tick: format_compact,
    },
    Metric {
        id: MetricId::Revenue,
        label: "Revenue",
        values: [
            1180.0, 1240.0, 1090.0, 1320.0, 1210.0, 860.0, 790.0, 1260.0, 1310.0, 1380.0, 1290.0,
            1420.0, 940.0, 880.0,
        ],
        format: format_usd,
        format_tick: format_usd,
    },
];

fn metric_of(id: MetricId) -> &'static Metric {
    let metric = METRICS.iter().find(|candidate| candidate.id == id);
    metric.unwrap_or(&METRICS[0])
}

fn id_text_of(id: MetricId) -> &'static str {
    match id {
        MetricId::Signups => "signups",
        MetricId::Trials => "trials",
        MetricId::Conversions => "conversions",
        MetricId::Revenue => "revenue",
    }
}

fn id_from_text(text: &str) -> Option<MetricId> {
    let metric = METRICS
        .iter()
        .find(|candidate| id_text_of(candidate.id) == text);
    metric.map(|metric| metric.id)
}

#[derive(Clone)]
struct WeekTotals {
    current: f64,
    previous: f64,
}

fn week_totals_of(metric: &Metric) -> WeekTotals {
    let last_week = &metric.values[..WEEK];
    let this_week = &metric.values[WEEK..];
    WeekTotals {
        current: sum_of(this_week),
        previous: sum_of(last_week),
    }
}

fn change_of(metric: &Metric) -> String {
    let totals = week_totals_of(metric);
    let percent = percent_change_of(totals.current, totals.previous);
    change_words_of(percent, "last week")
}

fn total_of(metric: &Metric) -> String {
    let totals = week_totals_of(metric);
    (metric.format)(totals.current)
}

fn lowered(point: &Point) -> Point {
    Point {
        x: point.x,
        y: point.y + SPARK_INSET,
    }
}

fn end_style_of(end: &Point) -> Look {
    let share = end.x / VIEW_WIDTH;
    let left = relative(share as f32);
    let top = px(end.y as f32);
    Look::new().left(left).top(top)
}

struct Sparkline {
    key: Key,
    values: &'static [f64],
    label: String,
}

component!(Sparkline);

impl Sparkline {
    #[track_caller]
    pub fn new(values: &'static [f64]) -> Self {
        Self {
            key: Key::here(),
            values,
            label: String::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { values, label, .. } = self;

        let domain = extent_of(values);
        let points = plot_points_of(values, domain, SPARK_DRAWN_HEIGHT);
        let curve: Vec<Point> = points.iter().map(lowered).collect();
        let d = line_path_of(&curve);
        let height = px(SPARK_HEIGHT as f32);
        let stroke = cn([line_stroke_look(), Look::new().stroke(theme().primary)]);
        let end = curve.last().copied();
        div()
            .look(cn([
                Look::new().relative().block().w_full(),
                Look::new().h(height),
            ]))
            .role(Role::Image)
            .aria_label(label)
            .child(
                paint::vector(VIEW_WIDTH as f32, SPARK_HEIGHT as f32)
                    .look(
                        Look::new()
                            .absolute()
                            .inset_0()
                            .size_full()
                            .overflow_visible(),
                    )
                    .data("aria-hidden", true)
                    .stretched()
                    .shape(
                        paint::path(&d)
                            .look(stroke)
                            .attribute("vector-effect", "non-scaling-stroke"),
                    ),
            )
            .when_some(end, |parent, end| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .bg(theme().primary)
                                .ring(px(2.0), theme().card)
                                .absolute()
                                .size_2()
                                .translate(relative(-0.5), relative(-0.5))
                                .rounded_full(),
                            end_style_of(&end),
                        ]))
                        .data("aria-hidden", true),
                )
            })
    }
}

struct StatTiles {
    key: Key,
    value: MetricId,
    on_value_change: EventHandler<MetricId>,
}

component!(StatTiles);

impl StatTiles {
    #[track_caller]
    pub fn new(value: MetricId) -> Self {
        Self {
            key: Key::here(),
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(MetricId) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for StatTiles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            ..
        } = self;

        let value_text = id_text_of(value);
        let change_value = move |next_value: String| {
            let Some(id) = id_from_text(&next_value) else {
                return;
            };
            on_value_change.call(id);
        };
        TabsPrimitive::new()
            .value(value_text)
            .on_value_change(change_value)
            .child(
                TabsListPrimitive::new()
                    .look(
                        Look::new()
                            .relative()
                            .mx_neg_2()
                            .grid()
                            .grid_cols(2)
                            .gap_x_1()
                            .gap_y_2()
                            .at_container(px(448.0), |look| look.grid_cols(4)),
                    )
                    .aria_label("Figure drawn in the chart")
                    .children(METRICS.iter().map(|metric| {
                        TabsTabPrimitive::new()
                            .key(id_text_of(metric.id))
                            .look(tab_look())
                            .value(id_text_of(metric.id))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .transition(Moves::COLORS, 150, Curve::Default)
                                            .group_data("tile", "active", |look| {
                                                look.text_color(theme().foreground)
                                            }),
                                    )
                                    .child(metric.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(total_of(metric)),
                            )
                            .child(
                                Sparkline::new(&metric.values[..])
                                    .label(format!("{} over the last 14 days", metric.label)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(change_of(metric)),
                            )
                    }))
                    .child(TabsIndicatorPrimitive::new().look(indicator_look())),
            )
    }
}

struct AreaChart {
    key: Key,
    metric_id: MetricId,
    guide_index: Option<usize>,
    headline: AnyElement,
}

component!(AreaChart);

impl AreaChart {
    #[track_caller]
    pub fn new(metric_id: MetricId) -> Self {
        Self {
            key: Key::here(),
            metric_id,
            guide_index: None,
            headline: Empty.into_any_element(),
        }
    }

    pub fn guide_index(mut self, guide_index: usize) -> Self {
        self.guide_index = Some(guide_index);
        self
    }

    pub fn headline(mut self, headline: impl IntoElement) -> Self {
        self.headline = headline.into_any_element();
        self
    }
}

impl RenderOnce for AreaChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            metric_id,
            guide_index,
            headline,
            ..
        } = self;

        let metric = metric_of(metric_id);
        let labels = use_hook(window, cx, || day_labels_of("2026-05-04", WEEK * 2, 1));
        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let values = &metric.values;
        let count = values.len();
        let last_index = count.saturating_sub(1);
        let extent = extent_of(values);
        let domain = with_zero(extent);
        let scale = nice_scale_of(domain, MAX_LINES);
        let points = plot_points_of(values, scale.domain(), PLOT_HEIGHT);
        let dense = densify_of(&points, MORPH_POINTS);
        let baseline = y_of(0.0, scale.domain(), PLOT_HEIGHT);
        let reading = use_reading(window, cx, count, last_index, guide_index, None);
        let shown_index = reading.shown_index();
        let shown_label = labels.get(shown_index).cloned().unwrap_or_default();
        let shown_number = values.get(shown_index).copied().unwrap_or(0.0);
        let shown_value = (metric.format)(shown_number);
        let shown_top = y_of(shown_number, scale.domain(), PLOT_HEIGHT);
        let has_values = count > 0;
        let is_readout_shown = reading.is_active() && has_values;
        let first_label = labels.first().cloned().unwrap_or_default();
        let last_label = labels.get(last_index).cloned().unwrap_or_default();
        let value_name = metric.label;
        let summary = format!(
            "{value_name}: one value per {POSITION_NOUN}, from {first_label} to {last_label}."
        );
        let spoken_reading = format!("{shown_label}: {shown_value}");
        let spoken = reading_aloud(reading.is_reading_by_keys(), spoken_reading);
        let rows: Vec<DataRow> = labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let value = values.get(index).copied().unwrap_or(0.0);
                DataRow {
                    id: format!("{index}-{label}"),
                    label: label.clone(),
                    cells: vec![(metric.format)(value)],
                }
            })
            .collect();
        let format_tick = metric.format_tick;
        let tick_format = use_callback(window, cx, move |value: f64| format_tick(value));
        let axis_labels = position_labels_of(&labels, plot_width.width(), None);
        let columns = vec![POSITION_NOUN.to_string(), value_name.to_string()];
        let ratio = column_center_of(shown_index, count.max(1));
        let area_d = area_path_of(&dense, baseline);
        let line_d = line_path_of(&dense);
        let line_look = cn([line_stroke_look(), Look::new().stroke(theme().primary)]);
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note("Illustrative")
            .summary(summary)
            .child(headline)
            .child(
                PlotFrame::new(
                    scale,
                    move |event| tick_format.call(event),
                    axis_labels,
                    plot_width,
                    reading.clone(),
                )
                .label(format!(
                    "{value_name}. Use the arrow keys to read each {POSITION_NOUN}."
                ))
                .height(PLOT_HEIGHT)
                .child(
                    PathLayer::new()
                        .height(PLOT_HEIGHT)
                        .child(
                            MorphPath::new()
                                .look(Look::new().fill(theme().primary.opacity(0.1)))
                                .d(area_d),
                        )
                        .child(MorphPath::new().look(line_look).d(line_d)),
                )
                .child(
                    Readout::new()
                        .ratio(ratio)
                        .top(shown_top)
                        .is_visible(is_readout_shown)
                        .is_gliding(reading.is_gliding())
                        .marks(
                            ReadoutDot::new()
                                .color(theme().primary)
                                .top(shown_top)
                                .into_any_element(),
                        )
                        .child(ReadoutTitle::new().child(shown_label))
                        .child(
                            ReadoutRow::new()
                                .value(shown_value)
                                .name(value_name)
                                .color(theme().primary),
                        ),
                ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(
                DataTable::new(columns, rows).caption(format!("{value_name} per {POSITION_NOUN}")),
            )
    }
}

pub struct Chart03 {
    key: Key,
}

component!(Chart03);
ndekoui_gpui::default_new!(Chart03);

#[allow(dead_code)]
impl Chart03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let metric_id = use_signal(window, cx, || MetricId::Signups);
        let guide = use_signal(window, cx, || None::<usize>);
        let pick_metric = {
            let guide = guide.clone();
            let metric_id = metric_id.clone();
            move |next: MetricId| {
                guide.set(None);
                metric_id.set(next);
            }
        };
        let set_guide = {
            let guide = guide.clone();
            move |position: usize| guide.set(Some(position))
        };
        let mut steps = walk_steps(&WALK, set_guide, GUIDE_WALK);
        steps.push(AutoplayStep::new(900.0, {
            let pick_metric = pick_metric.clone();
            move || pick_metric(MetricId::Trials)
        }));
        steps.push(AutoplayStep::new(1700.0, {
            let pick_metric = pick_metric.clone();
            move || {
                pick_metric(MetricId::Conversions);
            }
        }));
        steps.extend(walk_steps(&WALK, set_guide, GUIDE_WALK));
        steps.push(AutoplayStep::new(900.0, {
            let pick_metric = pick_metric.clone();
            move || pick_metric(MetricId::Revenue)
        }));
        steps.push(AutoplayStep::new(1900.0, {
            let pick_metric = pick_metric.clone();
            move || pick_metric(MetricId::Signups)
        }));
        steps.push(AutoplayStep::new(1200.0, hold));
        let options = AutoplayOptions::new().loop_after(1800.0).on_reset({
            let guide = guide.clone();
            let metric_id = metric_id.clone();
            move || {
                metric_id.set(MetricId::Signups);
                guide.set(None);
            }
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let guide_index = while_demonstrating(demo.is_autoplaying(), guide());
        let shown_id = metric_id();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(26.0))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                AreaChart::new(shown_id)
                    .when_some(guide_index, |parent, guide_index| {
                        parent.guide_index(guide_index)
                    })
                    .headline(
                        StatTiles::new(shown_id)
                            .on_value_change(pick_metric)
                            .into_any_element(),
                    ),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
