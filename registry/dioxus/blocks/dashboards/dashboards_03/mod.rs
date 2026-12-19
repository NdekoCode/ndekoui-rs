pub mod data;
pub mod figures;
pub mod goal_card;
pub mod report_frame;
pub mod workstream_table;

use std::sync::LazyLock;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CircleCheckIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::data::{PROJECT, SPRINTS, Sprint, SprintId};
use self::figures::{
    WorkstreamRow, csv_rows_of, goal_of, needs_attention, rows_of, sprint_of, totals_of,
};
use self::goal_card::GoalCard;
use self::report_frame::{
    ExportButton, PeriodOption, PeriodSwitch, REPORT_SURFACE, ReportToolbar, download_csv,
    use_simulated_load,
};
use self::workstream_table::WorkstreamTable;

/// Which workstreams the table shows.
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

/// The first load: the goal card and the table as placeholders.
#[component]
fn HealthSkeleton() -> Element {
    let goal_class = cn(&[REPORT_SURFACE, "flex flex-col gap-4 p-5"]);
    let table_class = cn(&[REPORT_SURFACE, "flex flex-col gap-3 p-5"]);
    rsx! {
        div { "aria-hidden": "true", class: "flex flex-col gap-4",
            div { class: goal_class,
                Skeleton { class: "h-3 w-24" }
                Skeleton { class: "h-4 w-64 max-w-full" }
                Skeleton { class: "h-7 w-40" }
                Skeleton { class: "h-2 w-full rounded-full" }
                Skeleton { class: "h-3 w-56 max-w-full" }
            }
            div { class: table_class,
                Skeleton { class: "h-3.5 w-28" }
                for row in SKELETON_ROWS {
                    Skeleton { key: "{row}", class: "h-8 w-full" }
                }
            }
        }
    }
}

/// A sprint's health: the goal against the pace, and each workstream with its lead, figures and
/// health, filtered to the ones that need attention, with a sprint switch that keeps the last
/// result on screen while the next loads.
#[component]
pub fn Dashboards03() -> Element {
    let load = use_simulated_load(CURRENT_SPRINT);
    let mut filter = use_signal(|| RowFilter::All);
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
        let mut requested = requested;
        requested.set(sprint_id);
    };
    let change_filter = move |value: String| {
        let Some(next) = row_filter_of(&value) else {
            return;
        };
        filter.set(next);
    };
    let export_health = move |_: ()| download_csv(&file_name, &csv_rows);
    let table_class = cn(&[REPORT_SURFACE, "flex flex-col gap-3 pt-4 pb-1"]);
    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            ReportToolbar { title: PROJECT.name, meta,
                ExportButton { disabled: is_first_load, on_export: export_health }
            }
            div { class: "mx-auto flex w-full max-w-4xl flex-col gap-4 px-4 py-5 md:px-6",
                PeriodSwitch {
                    label: "Sprint",
                    options: SPRINT_OPTIONS.as_slice(),
                    value: requested_value,
                    is_updating,
                    on_value_change: request,
                }
                if is_first_load {
                    HealthSkeleton {}
                } else {
                    div {
                        "aria-busy": "{is_updating}",
                        class: "flex flex-col gap-4",
                        GoalCard { sprint, goal }
                        section { "aria-label": "Workstreams", class: table_class,
                            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-4",
                                div { class: "flex flex-col gap-0.5",
                                    h2 { class: "text-sm font-medium", "Workstreams" }
                                    p { class: "text-muted-foreground text-xs tabular-nums",
                                        "{workstream_label}, {blocked_label}"
                                    }
                                }
                                Tabs {
                                    value: filter_value,
                                    on_value_change: change_filter,
                                    TabsList {
                                        variant: TabsListVariant::Segmented,
                                        aria_label: "Workstreams to show",
                                        TabsTab { value: "all", "All" }
                                        TabsTab { value: "attention",
                                            "Needs attention"
                                            span { class: "text-muted-foreground text-xs tabular-nums",
                                                "{attention_count}"
                                            }
                                        }
                                    }
                                }
                            }
                            WorkstreamTable {
                                rows: visible_rows,
                                totals: shown_totals,
                                is_empty: shows_calm_state,
                                div { class: "flex flex-col items-center gap-3 px-4 py-10 text-center",
                                    span { class: "keycap-3d text-success-foreground flex size-9 items-center justify-center rounded-lg",
                                        CircleCheckIcon {}
                                    }
                                    p { class: "text-[13px] font-medium text-balance",
                                        "{calm_line}"
                                    }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| filter.set(RowFilter::All),
                                        "Show all workstreams"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
