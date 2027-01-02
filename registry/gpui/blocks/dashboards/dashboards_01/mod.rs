pub mod chart_kit;
pub mod data;
pub mod figures;
pub mod metric_strip;
pub mod report_frame;
pub mod trend_chart;

use std::sync::LazyLock;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::skeleton::Skeleton;

use self::data::{MetricId, PERIODS, Period, PeriodId, WORKSPACE};
use self::figures::{
    chart_points_of, csv_rows_of, figures_of, format_metric, metric_of, period_of,
};
use self::metric_strip::MetricStrip;
use self::report_frame::{
    ExportButton, PeriodOption, PeriodSwitch, ReportToolbar, download_csv, report_surface_look,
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

struct OverviewSkeleton {
    key: Key,
}

component!(OverviewSkeleton);

impl OverviewSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OverviewSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_6().p_2().pb_5(),
        ]);
        div()
            .look(look)
            .data("aria-hidden", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_1()
                            .lg(|look| look.grid_cols(4)),
                    )
                    .children(SKELETON_CELLS.into_iter().map(|cell| {
                        div()
                            .id(cell)
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .px_3()
                                    .pt_2p5()
                                    .pb_3p5()
                                    .sm(|look| look.px_4()),
                            )
                            .child(Skeleton::new().look(Look::new().h_3().w_20()))
                            .child(Skeleton::new().look(Look::new().h_5().w_16()))
                            .child(Skeleton::new().look(Look::new().h_3().w_32()))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .px_3()
                            .sm(|look| look.px_4()),
                    )
                    .child(Skeleton::new().look(Look::new().h_3p5().w_40()))
                    .child(
                        Skeleton::new()
                            .look(Look::new().h(px(224.0)).w_full().rounded(theme().radius_lg)),
                    ),
            )
    }
}

pub struct Dashboards01 {
    key: Key,
}

component!(Dashboards01);
ndekoui_gpui::default_new!(Dashboards01);

#[allow(dead_code)]
impl Dashboards01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dashboards01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let load = use_simulated_load(window, cx, PeriodId::Weeks);
        let metric_id = use_signal(window, cx, || MetricId::Tracked);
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
            let requested = requested;
            requested.set(period_id);
        };
        let export_overview = move |_| {
            let rows = csv_rows_of(shown_period_id);
            let file_name = format!("tidewell-overview-{}.csv", shown_period.file_slug);
            download_csv(&file_name, &rows);
        };
        let section_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_5().p_2().pb_5(),
        ]);
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                ReportToolbar::new().title(WORKSPACE.name).meta(meta).child(
                    ExportButton::new()
                        .disabled(is_first_load)
                        .on_export(export_overview),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(64.0))
                            .flex_col()
                            .gap_4()
                            .px_4()
                            .py_5()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        PeriodSwitch::new(PERIOD_OPTIONS.as_slice())
                            .label("Period")
                            .value(requested_value)
                            .is_updating(is_updating)
                            .on_value_change(request),
                    )
                    .map(|parent| {
                        if is_first_load {
                            return parent.child(OverviewSkeleton::new());
                        }
                        parent.child(
                            html::tag()
                                .look(section_look)
                                .role(Role::Region)
                                .aria_label("Overview")
                                .aria_busy(is_updating)
                                .child(
                                    MetricStrip::new(figures, current_metric_id)
                                        .on_value_change(move |next| metric_id.set(next)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_col()
                                                .gap_4()
                                                .px_3()
                                                .sm(|look| look.px_4()),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_wrap()
                                                        .items_baseline()
                                                        .justify_between()
                                                        .gap_x_3()
                                                        .gap_y_1(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(chart_title.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child("Illustrative figures"),
                                                ),
                                        )
                                        .child(
                                            TrendChart::new(points, {
                                                let metric = metric.clone();
                                                move |value: f64| format_metric(&metric, value)
                                            })
                                            .title(chart_title.clone())
                                            .value_heading(metric.label),
                                        ),
                                ),
                        )
                    }),
            )
    }
}
