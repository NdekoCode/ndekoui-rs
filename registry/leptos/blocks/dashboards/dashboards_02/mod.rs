pub mod chart_kit;
pub mod data;
pub mod day_bars;
pub mod duration_figure;
pub mod figures;
pub mod project_ranking;
pub mod report_frame;

use std::sync::LazyLock;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::position::Align;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::skeleton::Skeleton;

use self::data::{MEMBERS, Member, TEAM_NAME, WEEKS, Week, WeekId};
use self::day_bars::DayBars;
use self::duration_figure::DurationFigure;
use self::figures::{
    Scope, WeekQuery, average_workday_minutes_of, csv_rows_of, day_bars_of, member_of, ranking_of,
    total_minutes_of, week_of, working_days_so_far_of,
};
use self::project_ranking::ProjectRanking;
use self::report_frame::{
    ExportButton, PeriodOption, PeriodSwitch, REPORT_SURFACE, ReportToolbar, download_csv,
    use_simulated_load,
};

/// One choice of the scope select: its value, its label, and the member it stands for.
struct ScopeOption {
    value: Scope,
    label: &'static str,
    member: Option<&'static Member>,
}

const INITIAL_QUERY: WeekQuery = WeekQuery {
    week_id: WeekId::W45,
    scope: Scope::Everyone,
};

const SKELETON_ROWS: [&str; 4] = ["first", "second", "third", "fourth"];

static WEEK_OPTIONS: LazyLock<Vec<PeriodOption>> = LazyLock::new(week_options_of);

static SCOPE_OPTIONS: LazyLock<Vec<ScopeOption>> = LazyLock::new(scope_options_of);

fn week_option_of(week: &Week) -> PeriodOption {
    PeriodOption {
        id: week.id.value(),
        label: format!("Week {}", week.number),
    }
}

fn week_options_of() -> Vec<PeriodOption> {
    let options = WEEKS.iter().map(week_option_of);
    options.collect()
}

fn member_option_of(member: &'static Member) -> ScopeOption {
    ScopeOption {
        value: Scope::Member(member.id),
        label: member.name,
        member: Some(member),
    }
}

fn scope_options_of() -> Vec<ScopeOption> {
    let everyone = ScopeOption {
        value: Scope::Everyone,
        label: "Everyone",
        member: None,
    };
    let mut options = vec![everyone];
    let members = MEMBERS.iter().map(member_option_of);
    options.extend(members);
    options
}

fn scope_item_label_of(option: &ScopeOption) -> ItemLabel {
    ItemLabel::new(option.value.value(), option.label)
}

/// The labels the trigger shows for the values of `SCOPE_OPTIONS`.
fn scope_item_labels() -> Vec<ItemLabel> {
    let labels = SCOPE_OPTIONS.iter().map(scope_item_label_of);
    labels.collect()
}

fn week_id_of(value: &str) -> Option<WeekId> {
    let week = WEEKS
        .iter()
        .find(|candidate| candidate.id.value() == value)?;
    Some(week.id)
}

fn scope_of(value: &str) -> Option<Scope> {
    let option = SCOPE_OPTIONS
        .iter()
        .find(|candidate| candidate.value.value() == value)?;
    Some(option.value)
}

fn day_count_label_of(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn day_note_of(week: &Week) -> String {
    let Some(today_index) = week.today_index else {
        return "Monday to Sunday".to_string();
    };
    let today = &week.days[today_index];
    let last_index = week.days.len() - 1;
    let ahead_count = last_index - today_index;
    let ahead_label = day_count_label_of(ahead_count, "day", "days");
    format!("{} so far, {ahead_label} ahead", today.name)
}

fn scope_label_of(member: Option<&'static Member>) -> &'static str {
    let Some(member) = member else {
        return TEAM_NAME;
    };
    member.name
}

fn first_name_of(member: Option<&'static Member>) -> &'static str {
    let Some(member) = member else {
        return "the team";
    };
    let mut words = member.name.split(' ');
    let first_name = words.next();
    first_name.unwrap_or(member.name)
}

#[component]
fn MemberFace(member: &'static Member) -> impl IntoView {
    view! { <Avatar class="size-5" seed=member.name /> }
}

fn scope_item_of(option: &'static ScopeOption) -> impl IntoView + use<> {
    let value = option.value.value();
    let face = option
        .member
        .map(|member| view! { <MemberFace member=member /> });
    view! {
        <SelectItem value=value>
            {face}
            {option.label}
        </SelectItem>
    }
}

/// The first load: the chart card and the ranking card as placeholders.
#[component]
fn WeekSkeleton() -> impl IntoView {
    let chart_class = cn(&[REPORT_SURFACE, "flex flex-col gap-5 p-5"]);
    let ranking_class = cn(&[REPORT_SURFACE, "flex flex-col gap-4 p-5"]);
    let rows = SKELETON_ROWS.iter().map(|_| {
        view! {
            <div class="flex flex-col gap-2">
                <Skeleton class="h-3 w-full" />
                <Skeleton class="h-1 w-3/4" />
            </div>
        }
    });
    let rows = rows.collect_view();
    view! {
        <div aria-hidden="true" class="grid gap-4 lg:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
            <div class=chart_class>
                <Skeleton class="h-3.5 w-28" />
                <div class="flex gap-8">
                    <Skeleton class="h-9 w-24" />
                    <Skeleton class="h-9 w-24" />
                </div>
                <Skeleton class="h-[204px] w-full rounded-lg" />
            </div>
            <div class=ranking_class>
                <Skeleton class="h-3.5 w-36" />
                {rows}
            </div>
        </div>
    }
}

/// A team's week: hours by day as bars and where the time went as a ranking, for the team or
/// one member, with a week switch that keeps the last result on screen while the next loads.
#[component]
pub fn Dashboards02() -> impl IntoView {
    let load = use_simulated_load(INITIAL_QUERY);
    let shown_query = Signal::derive(move || {
        let requested = load.requested.get();
        let loaded = load.loaded.get();
        loaded.unwrap_or(requested)
    });
    let week = Signal::derive(move || {
        let query = shown_query.get();
        week_of(query.week_id)
    });
    let member = Signal::derive(move || {
        let query = shown_query.get();
        member_of(query.scope)
    });
    let bars = Memo::new(move |_| day_bars_of(shown_query.get()));
    let total_minutes = Signal::derive(move || bars.with(|current| total_minutes_of(current)));
    let average_minutes = Signal::derive(move || {
        let current_week = week.get();
        bars.with(|current| average_workday_minutes_of(current, current_week))
    });
    let ranking = Memo::new(move |_| ranking_of(shown_query.get()));
    let ranking_rows = Signal::derive(move || ranking.with(|current| current.rows.clone()));
    let ranking_other = Signal::derive(move || ranking.with(|current| current.other));
    let is_empty_week = Signal::derive(move || total_minutes.get() == 0);
    let scope_label = Signal::derive(move || scope_label_of(member.get()));
    let title = Signal::derive(move || {
        let current_week = week.get();
        format!("Week {}", current_week.number)
    });
    let meta = Signal::derive(move || {
        let current_week = week.get();
        let label = scope_label.get();
        format!("{} · {label}", current_week.range_label)
    });
    let day_note = move || day_note_of(week.get());
    let working_days_label = move || {
        let working_days = working_days_so_far_of(week.get());
        let label = day_count_label_of(working_days, "working day", "working days");
        format!("Over {label}")
    };
    let project_count_label = move || {
        let count = ranking.with(|current| current.project_count);
        day_count_label_of(count, "project", "projects")
    };
    let chart_title = Signal::derive(move || {
        let current_week = week.get();
        let label = scope_label.get();
        format!("Hours by day in week {}, {label}", current_week.number)
    });
    let empty_line = Signal::derive(move || {
        let current_week = week.get();
        let first_name = first_name_of(member.get());
        format!(
            "Nothing to rank for {first_name} in week {}",
            current_week.number
        )
    });
    let no_time_line = move || {
        let current_week = week.get();
        let label = scope_label.get();
        format!("{label} has no time in week {}", current_week.number)
    };
    let is_first_load = Memo::new(move |_| load.is_first_load());
    let is_updating = Signal::derive(move || load.is_updating());
    let requested_week = Signal::derive(move || {
        let requested = load.requested.get();
        requested.week_id.value()
    });
    let requested_scope = Signal::derive(move || {
        let requested = load.requested.get();
        let value = requested.scope.value();
        Some(value.to_string())
    });
    let change_week = Callback::new(move |value: &'static str| {
        let Some(week_id) = week_id_of(value) else {
            return;
        };
        load.requested.update(|query| query.week_id = week_id);
    });
    let change_scope = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Some(scope) = scope_of(&value) else {
            return;
        };
        load.requested.update(|query| query.scope = scope);
    };
    let export_week = Callback::new(move |_: ()| {
        let query = shown_query.get_untracked();
        let current_week = week_of(query.week_id);
        let rows = bars.with_untracked(|current| csv_rows_of(current));
        let scope = query.scope.value();
        let file_name = format!("tidewell-week-{}-{scope}.csv", current_week.number);
        download_csv(&file_name, &rows);
    });
    let scope_items = scope_item_labels();
    let scope_options = move || {
        let options = SCOPE_OPTIONS.iter().map(scope_item_of);
        options.collect_view()
    };
    let report = move || {
        let busy = move || {
            let updating = is_updating.get();
            updating.to_string()
        };
        let chart_class = cn(&[REPORT_SURFACE, "flex flex-col gap-5 p-5"]);
        let ranking_class = cn(&[REPORT_SURFACE, "flex flex-col gap-3 p-5"]);
        view! {
            <div
                aria-busy=busy
                class="grid items-start gap-4 lg:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]"
            >
                <section aria-label="Hours by day" class=chart_class>
                    <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
                        <div class="flex flex-col gap-0.5">
                            <h2 class="text-sm font-medium">"Hours by day"</h2>
                            <p class="text-muted-foreground text-xs">{day_note}</p>
                        </div>
                        <span class="text-muted-foreground text-xs">"Illustrative figures"</span>
                    </div>
                    <div class="flex flex-wrap gap-x-10 gap-y-3">
                        <div class="flex flex-col gap-0.5">
                            <span class="text-muted-foreground text-xs">"Tracked"</span>
                            <DurationFigure
                                minutes=total_minutes
                                class="text-lg leading-7 font-semibold"
                            />
                        </div>
                        <div class="flex flex-col gap-0.5">
                            <span class="text-muted-foreground text-xs">"Average a working day"</span>
                            <DurationFigure
                                minutes=average_minutes
                                class="text-lg leading-7 font-semibold"
                            />
                            <span class="text-muted-foreground text-xs">{working_days_label}</span>
                        </div>
                    </div>
                    <DayBars title=chart_title bars=bars is_empty=is_empty_week>
                        <div class="bg-card flex flex-col items-center gap-3 rounded-lg px-3 py-2">
                            <p class="text-[13px] font-medium text-balance">{no_time_line}</p>
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=move |_| {
                                    load.requested.update(|query| query.scope = Scope::Everyone);
                                }
                            >
                                "Show everyone"
                            </Button>
                        </div>
                    </DayBars>
                </section>
                <section aria-label="Where the time went" class=ranking_class>
                    <div class="flex items-baseline justify-between gap-3">
                        <h2 class="text-sm font-medium">"Where the time went"</h2>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {project_count_label}
                        </span>
                    </div>
                    <ProjectRanking rows=ranking_rows other=ranking_other empty_line=empty_line />
                </section>
            </div>
        }
    };
    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <ReportToolbar title=title meta=meta>
                <Select items=scope_items value=requested_scope on_value_change=change_scope>
                    <SelectTrigger attr:aria-label="Whose time" class="w-40 sm:w-44">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent align=Align::End>{scope_options}</SelectContent>
                </Select>
                <ExportButton disabled=is_first_load on_export=export_week />
            </ReportToolbar>
            <div class="mx-auto flex w-full max-w-5xl flex-col gap-4 px-4 py-5 md:px-6">
                <PeriodSwitch
                    label="Week"
                    options=WEEK_OPTIONS.as_slice()
                    value=requested_week
                    is_updating=is_updating
                    on_value_change=change_week
                />
                <Show when=move || is_first_load.get() fallback=report>
                    <WeekSkeleton />
                </Show>
            </div>
        </div>
    }
}
