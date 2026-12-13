use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};

use super::parts::axis::{TickFormat, position_labels_of};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    change_words_of, day_labels_of, format_compact, format_count, format_usd, percent_change_of,
    px_of,
};
use super::parts::morph_path::{LINE_STROKE, MorphPath};
use super::parts::path::{
    Point, VIEW_WIDTH, area_path_of, densify_of, line_path_of, plot_points_of, y_of,
};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{
    column_center_of, extent_of, nice_scale_of, percent_of, sum_of, with_zero,
};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::live_region::LiveRegion;

const SPARK_HEIGHT: f64 = 28.0;

/// Room above and below the curve, so its 2px stroke and its end dot are never cut.
const SPARK_INSET: f64 = 4.0;

const SPARK_INSETS: f64 = 2.0 * SPARK_INSET;

const SPARK_DRAWN_HEIGHT: f64 = SPARK_HEIGHT - SPARK_INSETS;

const PLOT_HEIGHT: f64 = 160.0;

const MAX_LINES: f64 = 4.0;

/// The curve is drawn through this many points, so two series of different lengths can glide into each other.
const MORPH_POINTS: usize = 60;

const FALLBACK_WIDTH: f64 = 360.0;

const WEEK: usize = 7;

const TITLE: &str = "This week against last week";

const POSITION_NOUN: &str = "day";

const TAB_CLASS: &str = "group/tile hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col items-start gap-1 rounded-lg px-2 pt-2 pb-3 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const INDICATOR_CLASS: &str = "bg-primary pointer-events-none absolute top-0 left-0 h-0.5 w-[calc(var(--active-tab-width)-1rem)] translate-x-[calc(var(--active-tab-left)+0.5rem)] translate-y-[calc(var(--active-tab-top)+var(--active-tab-height)-2px)] rounded-full transition-[translate,width] duration-300 ease-(--ease-out-strong)";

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
    /// Fourteen days: last week, then this week.
    values: [f64; 14],
    format: TickFormat,
    format_tick: TickFormat,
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

fn lowered(point: &Point) -> Point {
    Point {
        x: point.x,
        y: point.y + SPARK_INSET,
    }
}

fn end_style_of(end: &Point) -> String {
    let share = end.x / VIEW_WIDTH;
    let left = percent_of(share);
    let top = px_of(end.y);
    format!("left:{left};top:{top}")
}

/// A curve with no axis: its shape and where it ends. The end wears a dot ringed in the colour of
/// the surface.
#[component]
fn Sparkline(values: &'static [f64], #[prop(into)] label: String) -> impl IntoView {
    let domain = extent_of(values);
    let points = plot_points_of(values, domain, SPARK_DRAWN_HEIGHT);
    let curve: Vec<Point> = points.iter().map(lowered).collect();
    let d = line_path_of(&curve);
    let end = curve.last().map(|end| {
        view! {
            <span
                aria-hidden="true"
                class="bg-primary ring-card absolute size-2 -translate-1/2 rounded-full ring-2"
                style=end_style_of(end)
            ></span>
        }
    });
    let height = px_of(SPARK_HEIGHT);
    let view_box = format!("0 0 {VIEW_WIDTH} {SPARK_HEIGHT}");
    let stroke = cn(&[LINE_STROKE, "stroke-primary"]);
    view! {
        <span
            role="img"
            aria-label=label
            class="relative block w-full"
            style=format!("height:{height}")
        >
            <svg
                aria-hidden="true"
                viewBox=view_box
                preserveAspectRatio="none"
                class="absolute inset-0 size-full overflow-visible"
            >
                <path d=d vector-effect="non-scaling-stroke" class=stroke />
            </svg>
            {end}
        </span>
    }
}

/// Each tile is a tab that picks the curve the plot draws, and shows that same curve in small.
#[component]
fn StatTiles(
    #[prop(into)] value: Signal<MetricId>,
    on_value_change: Callback<MetricId>,
) -> impl IntoView {
    let value_text = Signal::derive(move || id_text_of(value.get()).to_string());
    let change_value = move |next_value: String| {
        let Some(id) = id_from_text(&next_value) else {
            return;
        };
        on_value_change.run(id);
    };
    let tiles = move || {
        METRICS
        .iter()
        .map(|metric| {
            let totals = week_totals_of(metric);
            let change = change_of(metric);
            let total = (metric.format)(totals.current);
            let spark_label = format!("{} over the last 14 days", metric.label);
            view! {
                <TabsTabPrimitive value=id_text_of(metric.id) class=TAB_CLASS>
                    <span class="text-muted-foreground group-data-active/tile:text-foreground text-xs font-medium transition-colors duration-150">
                        {metric.label}
                    </span>
                    <span class="text-lg leading-7 font-semibold tabular-nums">{total}</span>
                    <Sparkline values=&metric.values label=spark_label />
                    <span class="text-muted-foreground text-xs text-pretty">{change}</span>
                </TabsTabPrimitive>
            }
        })
        .collect_view()
    };
    view! {
        <TabsPrimitive value=value_text on_value_change=change_value>
            <TabsListPrimitive
                attr:aria-label="Figure drawn in the chart"
                class="relative -mx-2 grid grid-cols-2 gap-x-1 gap-y-2 @md:grid-cols-4"
            >
                {tiles}
                <TabsIndicatorPrimitive class=INDICATOR_CLASS />
            </TabsListPrimitive>
        </TabsPrimitive>
    }
}

/// An area under a curve, read one day at a time, under the tiles that pick what it draws.
#[component]
fn AreaChart(
    #[prop(into)] metric: Signal<&'static Metric>,
    #[prop(into)] guide_index: Signal<Option<usize>>,
    #[prop(into)] headline: ViewFn,
) -> impl IntoView {
    let labels = day_labels_of("2026-05-04", WEEK * 2, 1);
    let labels = StoredValue::new(labels);
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let values = move || metric.get().values;
    let count = Signal::derive(move || values().len());
    let last_index = count.get_untracked().saturating_sub(1);
    let scale = Memo::new(move |_| {
        let values = values();
        let extent = extent_of(&values);
        let domain = with_zero(extent);
        nice_scale_of(domain, MAX_LINES)
    });
    let dense = Memo::new(move |_| {
        let values = values();
        let domain = scale.get().domain();
        let points = plot_points_of(&values, domain, PLOT_HEIGHT);
        densify_of(&points, MORPH_POINTS)
    });
    let area_d = Signal::derive(move || {
        let domain = scale.get().domain();
        let baseline = y_of(0.0, domain, PLOT_HEIGHT);
        dense.with(|dense| area_path_of(dense, baseline))
    });
    let line_d = Signal::derive(move || dense.with(|dense| line_path_of(dense)));
    let reading = use_reading(count, last_index, guide_index, None);
    let shown_label = move || {
        let index = reading.shown_index();
        labels.with_value(|labels| labels.get(index).cloned().unwrap_or_default())
    };
    let shown_number = move || {
        let index = reading.shown_index();
        let values = values();
        values.get(index).copied().unwrap_or(0.0)
    };
    let shown_value = Signal::derive(move || (metric.get().format)(shown_number()));
    let shown_top = Signal::derive(move || {
        let domain = scale.get().domain();
        y_of(shown_number(), domain, PLOT_HEIGHT)
    });
    let is_readout_shown = Signal::derive(move || {
        let has_values = count.get() > 0;
        reading.is_active() && has_values
    });
    let ratio = Signal::derive(move || {
        let columns = count.get().max(1);
        column_center_of(reading.shown_index(), columns)
    });
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let value_name = Signal::derive(move || metric.get().label.to_string());
    let summary = Signal::derive(move || {
        let name = value_name.get();
        let first = labels.with_value(|labels| labels.first().cloned().unwrap_or_default());
        let last = labels.with_value(|labels| labels.last().cloned().unwrap_or_default());
        format!("{name}: one value per {POSITION_NOUN}, from {first} to {last}.")
    });
    let plot_label = Signal::derive(move || {
        let name = value_name.get();
        format!("{name}. Use the arrow keys to read each {POSITION_NOUN}.")
    });
    let axis_labels = Signal::derive(move || {
        let width = plot_width.width();
        labels.with_value(|labels| position_labels_of(labels, width, None))
    });
    let format_tick = Signal::derive(move || metric.get().format_tick);
    let spoken = Signal::derive(move || {
        let label = shown_label();
        let value = shown_value.get();
        let reading_text = format!("{label}: {value}");
        reading_aloud(reading.is_reading_by_keys(), reading_text)
    });
    let caption = Signal::derive(move || {
        let name = value_name.get();
        format!("{name} per {POSITION_NOUN}")
    });
    let columns = Signal::derive(move || vec![POSITION_NOUN.to_string(), value_name.get()]);
    let rows = Signal::derive(move || {
        let metric = metric.get();
        labels.with_value(|labels| {
            labels
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    let value = metric.values.get(index).copied().unwrap_or(0.0);
                    DataRow {
                        id: format!("{index}-{label}"),
                        label: label.clone(),
                        cells: vec![(metric.format)(value)],
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    let line_class = cn(&[LINE_STROKE, "stroke-primary"]);
    view! {
        <ChartCard title=TITLE note="Illustrative" summary=summary class="w-full">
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
                <PathLayer height=PLOT_HEIGHT>
                    <MorphPath d=area_d class="fill-primary/10" />
                    <MorphPath d=line_d class=line_class />
                </PathLayer>
                <Readout
                    ratio=ratio
                    top=shown_top
                    is_visible=is_readout_shown
                    is_gliding=is_gliding
                    marks=move || view! { <ReadoutDot top=shown_top color="var(--primary)" /> }
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    <ReadoutRow value=shown_value name=value_name color="var(--primary)" />
                </Readout>
            </PlotFrame>
            <LiveRegion message=spoken />
            <DataTable caption=caption columns=columns rows=rows />
        </ChartCard>
    }
    .into_any()
}

/// Four figures of the week as tiles, each with its own small curve. Picking a tile draws its
/// fourteen days in the plot under them, which reads one day at a time.
#[component]
pub fn Chart03() -> impl IntoView {
    let metric_id = RwSignal::new(MetricId::Signups);
    let guide = RwSignal::new(None::<usize>);
    let pick_metric = move |next: MetricId| {
        guide.set(None);
        metric_id.set(next);
    };
    let set_guide = move |position: usize| guide.set(Some(position));
    let mut steps = walk_steps(&WALK, set_guide, GUIDE_WALK);
    steps.push(AutoplayStep::new(900.0, move || {
        pick_metric(MetricId::Trials)
    }));
    steps.push(AutoplayStep::new(1700.0, move || {
        pick_metric(MetricId::Conversions);
    }));
    steps.extend(walk_steps(&WALK, set_guide, GUIDE_WALK));
    steps.push(AutoplayStep::new(900.0, move || {
        pick_metric(MetricId::Revenue)
    }));
    steps.push(AutoplayStep::new(1900.0, move || {
        pick_metric(MetricId::Signups)
    }));
    steps.push(AutoplayStep::new(1200.0, hold));
    let options = AutoplayOptions::new().loop_after(1800.0).on_reset(move || {
        metric_id.set(MetricId::Signups);
        guide.set(None);
    });
    let demo = use_chart_demo(steps, options);
    let metric = Signal::derive(move || metric_of(metric_id.get()));
    let guide_index = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        while_demonstrating(is_demonstrating, guide.get())
    });
    let pick = Callback::new(pick_metric);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[26rem] w-full max-w-[34rem]">
            <AreaChart
                metric=metric
                guide_index=guide_index
                headline=move || view! { <StatTiles value=metric_id on_value_change=pick /> }
            />
        </div>
    }
}
