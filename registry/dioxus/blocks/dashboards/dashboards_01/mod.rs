pub mod chart_kit;
pub mod data;
pub mod figures;
pub mod metric_strip;
pub mod report_frame;
pub mod trend_chart;

use std::sync::LazyLock;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
fn OverviewSkeleton() -> Element {
    let class = cn(&[REPORT_SURFACE, "flex flex-col gap-6 p-2 pb-5"]);
    rsx! {
        div { "aria-hidden": "true", class,
            div { class: "grid grid-cols-2 gap-1 lg:grid-cols-4",
                for cell in SKELETON_CELLS {
                    div {
                        key: "{cell}",
                        class: "flex flex-col gap-2 px-3 pt-2.5 pb-3.5 sm:px-4",
                        Skeleton { class: "h-3 w-20" }
                        Skeleton { class: "h-5 w-16" }
                        Skeleton { class: "h-3 w-32" }
                    }
                }
            }
            div { class: "flex flex-col gap-3 px-3 sm:px-4",
                Skeleton { class: "h-3.5 w-40" }
                Skeleton { class: "h-[224px] w-full rounded-lg" }
            }
        }
    }
}

/// A team overview: four figures over a period, each a tab that picks the series the trend
/// chart draws, with a period switch that keeps the last result on screen while the next loads.
#[component]
pub fn Dashboards01() -> Element {
    let load = use_simulated_load(PeriodId::Weeks);
    let mut metric_id = use_signal(|| MetricId::Tracked);
    let requested = load.requested;
    let loaded = load.loaded;
    let requested_id = requested();
    let loaded_id = loaded();
    let shown_period_id = loaded_id.unwrap_or(requested_id);
    let shown_period = period_of(shown_period_id);
    let current_metric_id = metric_id();
    let metric = metric_of(current_metric_id);
    let figures = figures_of(shown_period_id);
    let points = chart_points_of(shown_period_id, current_metric_id);
    let chart_title = format!("{} {}", metric.chart_title, shown_period.per_unit);
    let people_label = people_label_of(WORKSPACE.people_count);
    let meta = format!("{} · {people_label}", shown_period.label);
    let is_first_load = load.is_first_load();
    let is_updating = load.is_updating();
    let requested_value = requested_id.value();
    let request = move |value: &'static str| {
        let Some(period_id) = period_id_of(value) else {
            return;
        };
        let mut requested = requested;
        requested.set(period_id);
    };
    let export_overview = move |_| {
        let rows = csv_rows_of(shown_period_id);
        let file_name = format!("tidewell-overview-{}.csv", shown_period.file_slug);
        download_csv(&file_name, &rows);
    };
    let section_class = cn(&[REPORT_SURFACE, "flex flex-col gap-5 p-2 pb-5"]);
    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            ReportToolbar { title: WORKSPACE.name, meta,
                ExportButton { disabled: is_first_load, on_export: export_overview }
            }
            div { class: "mx-auto flex w-full max-w-5xl flex-col gap-4 px-4 py-5 md:px-6",
                PeriodSwitch {
                    label: "Period",
                    options: PERIOD_OPTIONS.as_slice(),
                    value: requested_value,
                    is_updating,
                    on_value_change: request,
                }
                if is_first_load {
                    OverviewSkeleton {}
                } else {
                    section {
                        "aria-label": "Overview",
                        "aria-busy": "{is_updating}",
                        class: section_class,
                        MetricStrip {
                            figures,
                            value: current_metric_id,
                            on_value_change: move |next| metric_id.set(next),
                        }
                        div { class: "flex flex-col gap-4 px-3 sm:px-4",
                            div { class: "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1",
                                h2 { class: "text-sm font-medium", "{chart_title}" }
                                span { class: "text-muted-foreground text-xs", "Illustrative figures" }
                            }
                            TrendChart {
                                title: chart_title.clone(),
                                value_heading: metric.label,
                                points,
                                format_value: move |value: f64| format_metric(metric, value),
                            }
                        }
                    }
                }
            }
        }
    }
}
