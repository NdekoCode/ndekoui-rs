pub mod data;
pub mod figures;
pub mod goal_card;
pub mod report_frame;
pub mod workstream_table;

use std::sync::LazyLock;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CircleCheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::data::{PROJECT, SPRINTS, Sprint, SprintId};
use self::figures::{
    WorkstreamRow, csv_rows_of, goal_of, needs_attention, rows_of, sprint_of, totals_of,
};
use self::goal_card::GoalCard;
use self::report_frame::{
    ExportButton, PeriodOption, PeriodSwitch, ReportToolbar, download_csv, report_surface_look,
    use_simulated_load,
};
use self::workstream_table::WorkstreamTable;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowFilter {
    All,
    Attention,
}

impl RowFilter {
    const fn value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Attention => "attention",
        }
    }
}

const CURRENT_SPRINT: SprintId = SprintId::S23;

const SKELETON_ROWS: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];

static SPRINT_OPTIONS: LazyLock<Vec<PeriodOption>> = LazyLock::new(sprint_options_of);

fn sprint_option_of(sprint: &Sprint) -> PeriodOption {
    PeriodOption {
        id: sprint.id.value(),
        label: format!("Sprint {}", sprint.number),
    }
}

fn sprint_options_of() -> Vec<PeriodOption> {
    let options = SPRINTS.iter().map(sprint_option_of);
    options.collect()
}

fn sprint_id_of(value: &str) -> Option<SprintId> {
    let sprint = SPRINTS
        .iter()
        .find(|candidate| candidate.id.value() == value)?;
    Some(sprint.id)
}

fn row_filter_of(value: &str) -> Option<RowFilter> {
    match value {
        "all" => Some(RowFilter::All),
        "attention" => Some(RowFilter::Attention),
        _ => None,
    }
}

fn people_label_of(count: usize) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

fn blocked_label_of(count: u32) -> String {
    if count == 0 {
        return "nothing blocked".to_string();
    }
    if count == 1 {
        return "1 task blocked".to_string();
    }
    format!("{count} tasks blocked")
}

fn workstream_count_of(count: usize) -> String {
    if count == 1 {
        return "1 workstream".to_string();
    }
    format!("{count} workstreams")
}

fn calm_line_of(sprint: &Sprint) -> String {
    let is_running = sprint.days_elapsed < sprint.working_days;
    if is_running {
        return format!("Every workstream is on track in sprint {}", sprint.number);
    }
    format!("Every workstream was on track in sprint {}", sprint.number)
}

fn attention_rows_of(rows: &[WorkstreamRow]) -> Vec<WorkstreamRow> {
    let attention = rows.iter().filter(|row| needs_attention(row));
    attention.copied().collect()
}

fn visible_rows_of(
    is_attention_view: bool,
    rows: Vec<WorkstreamRow>,
    attention_rows: Vec<WorkstreamRow>,
) -> Vec<WorkstreamRow> {
    if is_attention_view {
        return attention_rows;
    }
    rows
}

fn totals_when<Value>(is_shown: bool, value: Value) -> Option<Value> {
    if is_shown {
        return Some(value);
    }
    None
}

struct HealthSkeleton {
    key: Key,
}

component!(HealthSkeleton);

impl HealthSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HealthSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let goal_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_4().p_5(),
        ]);
        let table_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_3().p_5(),
        ]);
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .data("aria-hidden", true)
            .child(
                div()
                    .look(goal_look)
                    .child(Skeleton::new().look(Look::new().h_3().w_24()))
                    .child(Skeleton::new().look(Look::new().h_4().w_64().max_w_full()))
                    .child(Skeleton::new().look(Look::new().h_7().w_40()))
                    .child(Skeleton::new().look(Look::new().h_2().w_full().rounded_full()))
                    .child(Skeleton::new().look(Look::new().h_3().w_56().max_w_full())),
            )
            .child(
                div()
                    .look(table_look)
                    .child(Skeleton::new().look(Look::new().h_3p5().w(rems(7.0))))
                    .children(
                        SKELETON_ROWS
                            .into_iter()
                            .map(|row| Skeleton::new().key(row).look(Look::new().h_8().w_full())),
                    ),
            )
    }
}

pub struct Dashboards03 {
    key: Key,
}

component!(Dashboards03);
ndekoui_gpui::default_new!(Dashboards03);

#[allow(dead_code)]
impl Dashboards03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dashboards03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let load = use_simulated_load(window, cx, CURRENT_SPRINT);
        let filter = use_signal(window, cx, || RowFilter::All);
        let requested = load.requested;
        let loaded = load.loaded;
        let requested_id = requested();
        let loaded_id = loaded();
        let shown_sprint_id = loaded_id.unwrap_or(requested_id);
        let sprint = sprint_of(shown_sprint_id);
        let rows = rows_of(sprint);
        let totals = totals_of(&rows);
        let goal = goal_of(sprint, &totals);
        let attention_rows = attention_rows_of(&rows);
        let attention_count = attention_rows.len();
        let current_filter = filter();
        let is_attention_view = current_filter == RowFilter::Attention;
        let is_calm = attention_rows.is_empty();
        let shows_calm_state = is_attention_view && is_calm;
        let shows_totals = !is_attention_view;
        let shown_totals = totals_when(shows_totals, totals);
        let people_label = people_label_of(PROJECT.people_count);
        let meta = format!(
            "{} · {} · {people_label}",
            PROJECT.release, sprint.range_label
        );
        let workstream_count = rows.len();
        let workstream_label = workstream_count_of(workstream_count);
        let blocked_label = blocked_label_of(totals.blocked);
        let calm_line = calm_line_of(sprint);
        let is_first_load = load.is_first_load();
        let is_updating = load.is_updating();
        let requested_value = requested_id.value();
        let filter_value = current_filter.value();
        let csv_rows = csv_rows_of(&rows);
        let file_name = format!("{}-sprint-{}.csv", PROJECT.file_slug, sprint.number);
        let visible_rows = visible_rows_of(is_attention_view, rows, attention_rows);
        let request = move |value: &'static str| {
            let Some(sprint_id) = sprint_id_of(value) else {
                return;
            };
            let requested = requested;
            requested.set(sprint_id);
        };
        let change_filter = {
            let filter = filter.clone();
            move |value: String| {
                let Some(next) = row_filter_of(&value) else {
                    return;
                };
                filter.set(next);
            }
        };
        let export_health = move |_: ()| download_csv(&file_name, &csv_rows);
        let table_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_3().pt_4().pb_1(),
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
                ReportToolbar::new()
                    .title(PROJECT.name)
                    .meta(meta)
                    .child(
                        ExportButton::new()
                            .disabled(is_first_load)
                            .on_export(export_health),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(56.0))
                            .flex_col()
                            .gap_4()
                            .px_4()
                            .py_5()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        PeriodSwitch::new(SPRINT_OPTIONS.as_slice())
                            .label("Sprint")
                            .value(requested_value)
                            .is_updating(is_updating)
                            .on_value_change(request),
                    )
                    .map(|parent| {
                        if is_first_load {
                            return parent.child(HealthSkeleton::new());
                        }
                        parent
                            .child(
                                html::tag()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .aria_busy(is_updating)
                                    .child(GoalCard::new(sprint, goal))
                                    .child(
                                        div()
                                            .look(table_look)
                                            .role(Role::Region)
                                            .aria_label("Workstreams")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap_x_3()
                                                            .gap_y_2()
                                                            .px_4(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col().gap_0p5())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_sm()
                                                                            .line_height(rems(1.25))
                                                                            .font_weight(FontWeight::MEDIUM),
                                                                    )
                                                                    .child("Workstreams"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .tabular(),
                                                                    )
                                                                    .child(format!("{workstream_label}, {blocked_label}")),
                                                            ),
                                                    )
                                                    .child(
                                                        Tabs::new()
                                                            .value(filter_value)
                                                            .on_value_change(change_filter)
                                                            .child(
                                                                TabsList::new()
                                                                    .variant(TabsListVariant::Segmented)
                                                                    .aria_label("Workstreams to show")
                                                                    .child(TabsTab::new().value("all").child("All"))
                                                                    .child(
                                                                        TabsTab::new()
                                                                            .value("attention")
                                                                            .child("Needs attention")
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .text_xs()
                                                                                            .line_height(rems(1.0))
                                                                                            .tabular(),
                                                                                    )
                                                                                    .child(attention_count.to_string()),
                                                                            ),
                                                                    ),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                WorkstreamTable::new(visible_rows)
                                                    .totals(shown_totals)
                                                    .is_empty(shows_calm_state)
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .items_center()
                                                                    .gap_3()
                                                                    .px_4()
                                                                    .py_10()
                                                                    .text_center(),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .keycap_3d()
                                                                            .text_color(theme().success_foreground)
                                                                            .flex()
                                                                            .size_9()
                                                                            .items_center()
                                                                            .justify_center()
                                                                            .rounded(theme().radius_lg),
                                                                    )
                                                                    .child(CircleCheckIcon::new()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_size(px(13.0))
                                                                            .font_weight(FontWeight::MEDIUM)
                                                                            .balance(),
                                                                    )
                                                                    .child(calm_line),
                                                            )
                                                            .child(
                                                                Button::new()
                                                                    .variant(ButtonVariant::Outline)
                                                                    .size(ButtonSize::Sm)
                                                                    .on_click(move |_| filter.set(RowFilter::All))
                                                                    .child("Show all workstreams"),
                                                            ),
                                                    ),
                                            ),
                                    ),
                            )
                    }),
            )
    }
}
