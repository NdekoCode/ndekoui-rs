pub mod data;
pub mod figures;
pub mod goal_card;
pub mod report_frame;
pub mod workstream_table;

use std::sync::LazyLock;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CircleCheckIcon;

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
fn HealthSkeleton() -> impl IntoView {
    let goal_class = cn(&[REPORT_SURFACE, "flex flex-col gap-4 p-5"]);
    let table_class = cn(&[REPORT_SURFACE, "flex flex-col gap-3 p-5"]);
    let rows = SKELETON_ROWS
        .iter()
        .map(|_| view! { <Skeleton class="h-8 w-full" /> });
    let rows = rows.collect_view();
    view! {
        <div aria-hidden="true" class="flex flex-col gap-4">
            <div class=goal_class>
                <Skeleton class="h-3 w-24" />
                <Skeleton class="h-4 w-64 max-w-full" />
                <Skeleton class="h-7 w-40" />
                <Skeleton class="h-2 w-full rounded-full" />
                <Skeleton class="h-3 w-56 max-w-full" />
            </div>
            <div class=table_class>
                <Skeleton class="h-3.5 w-28" />
                {rows}
            </div>
        </div>
    }
}

/// A sprint's health: the goal against the pace, and each workstream with its lead, figures and
/// health, filtered to the ones that need attention, with a sprint switch that keeps the last
/// result on screen while the next loads.
#[component]
pub fn Dashboards03() -> impl IntoView {
    let load = use_simulated_load(CURRENT_SPRINT);
    let filter = RwSignal::new(RowFilter::All);
    let sprint = Signal::derive(move || {
        let requested = load.requested.get();
        let loaded = load.loaded.get();
        let shown_sprint_id = loaded.unwrap_or(requested);
        sprint_of(shown_sprint_id)
    });
    let rows = Memo::new(move |_| rows_of(sprint.get()));
    let totals = Memo::new(move |_| rows.with(|current| totals_of(current)));
    let goal = Memo::new(move |_| {
        let current_sprint = sprint.get();
        totals.with(|current| goal_of(current_sprint, current))
    });
    let attention_rows = Memo::new(move |_| rows.with(|current| attention_rows_of(current)));
    let is_attention_view = Signal::derive(move || filter.get() == RowFilter::Attention);
    let visible_rows = Signal::derive(move || {
        let is_attention = is_attention_view.get();
        let all = rows.get();
        let attention = attention_rows.get();
        visible_rows_of(is_attention, all, attention)
    });
    let is_calm = Signal::derive(move || attention_rows.with(Vec::is_empty));
    let shows_calm_state = Signal::derive(move || {
        let is_attention = is_attention_view.get();
        let calm = is_calm.get();
        is_attention && calm
    });
    let shown_totals = Signal::derive(move || {
        let shows_totals = !is_attention_view.get();
        let current = totals.get();
        totals_when(shows_totals, current)
    });
    let people_label = people_label_of(PROJECT.people_count);
    let meta = Signal::derive(move || {
        let current_sprint = sprint.get();
        format!(
            "{} · {} · {people_label}",
            PROJECT.release, current_sprint.range_label
        )
    });
    let summary = move || {
        let count = rows.with(Vec::len);
        let workstream_label = workstream_count_of(count);
        let blocked = totals.with(|current| current.blocked);
        let blocked_label = blocked_label_of(blocked);
        format!("{workstream_label}, {blocked_label}")
    };
    let attention_count = move || attention_rows.with(Vec::len);
    let calm_line = move || calm_line_of(sprint.get());
    let is_first_load = Memo::new(move |_| load.is_first_load());
    let is_updating = Signal::derive(move || load.is_updating());
    let requested_value = Signal::derive(move || {
        let requested = load.requested.get();
        requested.value()
    });
    let filter_value = Signal::derive(move || {
        let current = filter.get();
        current.value().to_string()
    });
    let request = Callback::new(move |value: &'static str| {
        let Some(sprint_id) = sprint_id_of(value) else {
            return;
        };
        load.requested.set(sprint_id);
    });
    let change_filter = move |value: String| {
        let Some(next) = row_filter_of(&value) else {
            return;
        };
        filter.set(next);
    };
    let export_health = Callback::new(move |_: ()| {
        let current_sprint = sprint.get_untracked();
        let csv_rows = rows.with_untracked(|current| csv_rows_of(current));
        let file_name = format!("{}-sprint-{}.csv", PROJECT.file_slug, current_sprint.number);
        download_csv(&file_name, &csv_rows);
    });
    let health = move || {
        let busy = move || {
            let updating = is_updating.get();
            updating.to_string()
        };
        let table_class = cn(&[REPORT_SURFACE, "flex flex-col gap-3 pt-4 pb-1"]);
        view! {
            <div aria-busy=busy class="flex flex-col gap-4">
                <GoalCard sprint=sprint goal=goal />
                <section aria-label="Workstreams" class=table_class>
                    <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-4">
                        <div class="flex flex-col gap-0.5">
                            <h2 class="text-sm font-medium">"Workstreams"</h2>
                            <p class="text-muted-foreground text-xs tabular-nums">{summary}</p>
                        </div>
                        <Tabs value=filter_value on_value_change=change_filter>
                            <TabsList
                                variant=TabsListVariant::Segmented
                                attr:aria-label="Workstreams to show"
                            >
                                <TabsTab value="all">"All"</TabsTab>
                                <TabsTab value="attention">
                                    "Needs attention"
                                    <span class="text-muted-foreground text-xs tabular-nums">
                                        {attention_count}
                                    </span>
                                </TabsTab>
                            </TabsList>
                        </Tabs>
                    </div>
                    <WorkstreamTable
                        rows=visible_rows
                        totals=shown_totals
                        is_empty=shows_calm_state
                    >
                        <div class="flex flex-col items-center gap-3 px-4 py-10 text-center">
                            <span class="keycap-3d text-success-foreground flex size-9 items-center justify-center rounded-lg">
                                <CircleCheckIcon />
                            </span>
                            <p class="text-[13px] font-medium text-balance">{calm_line}</p>
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=move |_| filter.set(RowFilter::All)
                            >
                                "Show all workstreams"
                            </Button>
                        </div>
                    </WorkstreamTable>
                </section>
            </div>
        }
    };
    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <ReportToolbar title=PROJECT.name meta=meta>
                <ExportButton disabled=is_first_load on_export=export_health />
            </ReportToolbar>
            <div class="mx-auto flex w-full max-w-4xl flex-col gap-4 px-4 py-5 md:px-6">
                <PeriodSwitch
                    label="Sprint"
                    options=SPRINT_OPTIONS.as_slice()
                    value=requested_value
                    is_updating=is_updating
                    on_value_change=request
                />
                <Show when=move || is_first_load.get() fallback=health>
                    <HealthSkeleton />
                </Show>
            </div>
        </div>
    }
}
