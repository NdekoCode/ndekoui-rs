pub mod chart_kit;
pub mod data;
pub mod figures;
pub mod metric_strip;
pub mod report_frame;
pub mod trend_chart;

use std::sync::LazyLock;

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::skeleton::Skeleton;

use self::data::{MetricId, PERIODS, Period, PeriodId, WORKSPACE};
use self::figures::{
    chart_points_of, csv_rows_of, figures_of, format_metric, metric_of, period_of,
};
use self::metric_strip::MetricStrip;
use self::report_frame::{
    ExportButton, PeriodOption, PeriodSwitch, REPORT_SURFACE, ReportToolbar, download_csv,
    use_simulated_load,
};
use self::trend_chart::TrendChart;

const SKELETON_CELLS: [&str; 4] = ["tracked", "closed", "billable", "review"];

static PERIOD_OPTIONS: LazyLock<Vec<PeriodOption>> = LazyLock::new(period_options_of);

fn option_of(period: &Period) -> PeriodOption {
    PeriodOption {
        id: period.id.value(),
        label: period.switch_label,
    }
}

fn period_options_of() -> Vec<PeriodOption> {
    let options = PERIODS.iter().map(option_of);
    options.collect()
}

fn period_id_of(value: &str) -> Option<PeriodId> {
    let period = PERIODS
        .iter()
        .find(|candidate| candidate.id.value() == value)?;
    Some(period.id)
}

fn people_label_of(count: usize) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

/// The first load: the band and the chart as placeholders.
#[component]
fn OverviewSkeleton() -> impl IntoView {
    let class = cn(&[REPORT_SURFACE, "flex flex-col gap-6 p-2 pb-5"]);
    let cells = SKELETON_CELLS.iter().map(|_| {
        view! {
            <div class="flex flex-col gap-2 px-3 pt-2.5 pb-3.5 sm:px-4">
                <Skeleton class="h-3 w-20" />
                <Skeleton class="h-5 w-16" />
                <Skeleton class="h-3 w-32" />
            </div>
        }
    });
    let cells = cells.collect_view();
    view! {
        <div aria-hidden="true" class=class>
            <div class="grid grid-cols-2 gap-1 lg:grid-cols-4">{cells}</div>
            <div class="flex flex-col gap-3 px-3 sm:px-4">
                <Skeleton class="h-3.5 w-40" />
                <Skeleton class="h-[224px] w-full rounded-lg" />
            </div>
        </div>
    }
}

/// A team overview: four figures over a period, each a tab that picks the series the trend
/// chart draws, with a period switch that keeps the last result on screen while the next loads.
#[component]
pub fn Dashboards01() -> impl IntoView {
    let load = use_simulated_load(PeriodId::Weeks);
    let metric_id = RwSignal::new(MetricId::Tracked);
    let shown_period_id = Signal::derive(move || {
        let requested = load.requested.get();
        let loaded = load.loaded.get();
        loaded.unwrap_or(requested)
    });
    let metric = Signal::derive(move || metric_of(metric_id.get()));
    let figures = Signal::derive(move || figures_of(shown_period_id.get()));
    let points = Signal::derive(move || {
        let period_id = shown_period_id.get();
        let current_metric_id = metric_id.get();
        chart_points_of(period_id, current_metric_id)
    });
    let format_value = Callback::new(move |value: f64| format_metric(metric.get(), value));
    let chart_title = Signal::derive(move || {
        let current_metric = metric.get();
        let period = period_of(shown_period_id.get());
        format!("{} {}", current_metric.chart_title, period.per_unit)
    });
    let value_heading = Signal::derive(move || {
        let current_metric = metric.get();
        current_metric.label
    });
    let people_label = people_label_of(WORKSPACE.people_count);
    let meta = Signal::derive(move || {
        let period = period_of(shown_period_id.get());
        format!("{} · {people_label}", period.label)
    });
    let is_first_load = Memo::new(move |_| load.is_first_load());
    let is_updating = Signal::derive(move || load.is_updating());
    let requested_value = Signal::derive(move || {
        let requested = load.requested.get();
        requested.value()
    });
    let request = Callback::new(move |value: &'static str| {
        let Some(period_id) = period_id_of(value) else {
            return;
        };
        load.requested.set(period_id);
    });
    let pick_metric = Callback::new(move |next: MetricId| metric_id.set(next));
    let export_overview = Callback::new(move |_: ()| {
        let period_id = shown_period_id.get_untracked();
        let period = period_of(period_id);
        let rows = csv_rows_of(period_id);
        let file_name = format!("tidewell-overview-{}.csv", period.file_slug);
        download_csv(&file_name, &rows);
    });
    let overview = move || {
        let class = cn(&[REPORT_SURFACE, "flex flex-col gap-5 p-2 pb-5"]);
        let busy = move || {
            let updating = is_updating.get();
            updating.to_string()
        };
        view! {
            <section aria-label="Overview" aria-busy=busy class=class>
                <MetricStrip figures=figures value=metric_id on_value_change=pick_metric />
                <div class="flex flex-col gap-4 px-3 sm:px-4">
                    <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
                        <h2 class="text-sm font-medium">{move || chart_title.get()}</h2>
                        <span class="text-muted-foreground text-xs">"Illustrative figures"</span>
                    </div>
                    <TrendChart
                        title=chart_title
                        value_heading=value_heading
                        points=points
                        format_value=format_value
                    />
                </div>
            </section>
        }
    };
    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <ReportToolbar title=WORKSPACE.name meta=meta>
                <ExportButton disabled=is_first_load on_export=export_overview />
            </ReportToolbar>
            <div class="mx-auto flex w-full max-w-5xl flex-col gap-4 px-4 py-5 md:px-6">
                <PeriodSwitch
                    label="Period"
                    options=PERIOD_OPTIONS.as_slice()
                    value=requested_value
                    is_updating=is_updating
                    on_value_change=request
                />
                <Show when=move || is_first_load.get() fallback=overview>
                    <OverviewSkeleton />
                </Show>
            </div>
        </div>
    }
}
