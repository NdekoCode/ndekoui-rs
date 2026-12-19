pub mod chart_kit;
pub mod data;
pub mod day_bars;
pub mod duration_figure;
pub mod figures;
pub mod project_ranking;
pub mod report_frame;

use std::sync::LazyLock;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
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
fn MemberFace(name: &'static str) -> Element {
    rsx! {
        Avatar { class: "size-5", seed: "{name}" }
    }
}

/// The first load: the chart card and the ranking card as placeholders.
#[component]
fn WeekSkeleton() -> Element {
    let chart_class = cn(&[REPORT_SURFACE, "flex flex-col gap-5 p-5"]);
    let ranking_class = cn(&[REPORT_SURFACE, "flex flex-col gap-4 p-5"]);
    rsx! {
        div {
            "aria-hidden": "true",
            class: "grid gap-4 lg:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]",
            div { class: chart_class,
                Skeleton { class: "h-3.5 w-28" }
                div { class: "flex gap-8",
                    Skeleton { class: "h-9 w-24" }
                    Skeleton { class: "h-9 w-24" }
                }
                Skeleton { class: "h-[204px] w-full rounded-lg" }
            }
            div { class: ranking_class,
                Skeleton { class: "h-3.5 w-36" }
                for row in SKELETON_ROWS {
                    div { key: "{row}", class: "flex flex-col gap-2",
                        Skeleton { class: "h-3 w-full" }
                        Skeleton { class: "h-1 w-3/4" }
                    }
                }
            }
        }
    }
}

/// A team's week: hours by day as bars and where the time went as a ranking, for the team or
/// one member, with a week switch that keeps the last result on screen while the next loads.
#[component]
pub fn Dashboards02() -> Element {
    let load = use_simulated_load(INITIAL_QUERY);
    let requested = load.requested;
    let loaded = load.loaded;
    let requested_query = requested();
    let loaded_query = loaded();
    let shown_query = loaded_query.unwrap_or(requested_query);
    let week = week_of(shown_query.week_id);
    let member = member_of(shown_query.scope);
    let bars = day_bars_of(shown_query);
    let total_minutes = total_minutes_of(&bars);
    let average_minutes = average_workday_minutes_of(&bars, week);
    let working_days = working_days_so_far_of(week);
    let ranking = ranking_of(shown_query);
    let is_empty_week = total_minutes == 0;
    let scope_label = scope_label_of(member);
    let title = format!("Week {}", week.number);
    let meta = format!("{} · {scope_label}", week.range_label);
    let day_note = day_note_of(week);
    let working_days_label = day_count_label_of(working_days, "working day", "working days");
    let project_count_label = day_count_label_of(ranking.project_count, "project", "projects");
    let chart_title = format!("Hours by day in week {}, {scope_label}", week.number);
    let first_name = first_name_of(member);
    let empty_line = format!("Nothing to rank for {first_name} in week {}", week.number);
    let no_time_line = format!("{scope_label} has no time in week {}", week.number);
    let is_first_load = load.is_first_load();
    let is_updating = load.is_updating();
    let requested_week = requested_query.week_id.value();
    let requested_scope_value = requested_query.scope.value();
    let requested_scope = Some(requested_scope_value.to_string());
    let scope_items = scope_item_labels();
    let export_rows = csv_rows_of(&bars);
    let shown_scope_value = shown_query.scope.value();
    let file_name = format!("tidewell-week-{}-{shown_scope_value}.csv", week.number);
    let change_week = move |value: &'static str| {
        let Some(week_id) = week_id_of(value) else {
            return;
        };
        let mut requested = requested;
        requested.write().week_id = week_id;
    };
    let change_scope = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let Some(scope) = scope_of(&value) else {
            return;
        };
        let mut requested = requested;
        requested.write().scope = scope;
    };
    let show_everyone = move |_: MouseEvent| {
        let mut requested = requested;
        requested.write().scope = Scope::Everyone;
    };
    let export_week = move |_: ()| download_csv(&file_name, &export_rows);
    let chart_class = cn(&[REPORT_SURFACE, "flex flex-col gap-5 p-5"]);
    let ranking_class = cn(&[REPORT_SURFACE, "flex flex-col gap-3 p-5"]);
    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            ReportToolbar { title, meta,
                Select {
                    items: scope_items,
                    value: requested_scope,
                    on_value_change: change_scope,
                    SelectTrigger { aria_label: "Whose time", class: "w-40 sm:w-44", SelectValue {} }
                    SelectContent { align: Align::End,
                        for option in SCOPE_OPTIONS.iter() {
                            SelectItem {
                                key: "{option.label}",
                                value: option.value.value(),
                                if let Some(member) = option.member {
                                    MemberFace { name: member.name }
                                }
                                "{option.label}"
                            }
                        }
                    }
                }
                ExportButton { disabled: is_first_load, on_export: export_week }
            }
            div { class: "mx-auto flex w-full max-w-5xl flex-col gap-4 px-4 py-5 md:px-6",
                PeriodSwitch {
                    label: "Week",
                    options: WEEK_OPTIONS.as_slice(),
                    value: requested_week,
                    is_updating,
                    on_value_change: change_week,
                }
                if is_first_load {
                    WeekSkeleton {}
                } else {
                    div {
                        "aria-busy": "{is_updating}",
                        class: "grid items-start gap-4 lg:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]",
                        section { "aria-label": "Hours by day", class: chart_class,
                            div { class: "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1",
                                div { class: "flex flex-col gap-0.5",
                                    h2 { class: "text-sm font-medium", "Hours by day" }
                                    p { class: "text-muted-foreground text-xs", "{day_note}" }
                                }
                                span { class: "text-muted-foreground text-xs", "Illustrative figures" }
                            }
                            div { class: "flex flex-wrap gap-x-10 gap-y-3",
                                div { class: "flex flex-col gap-0.5",
                                    span { class: "text-muted-foreground text-xs", "Tracked" }
                                    DurationFigure {
                                        minutes: total_minutes,
                                        class: "text-lg leading-7 font-semibold",
                                    }
                                }
                                div { class: "flex flex-col gap-0.5",
                                    span { class: "text-muted-foreground text-xs",
                                        "Average a working day"
                                    }
                                    DurationFigure {
                                        minutes: average_minutes,
                                        class: "text-lg leading-7 font-semibold",
                                    }
                                    span { class: "text-muted-foreground text-xs",
                                        "Over {working_days_label}"
                                    }
                                }
                            }
                            DayBars {
                                title: chart_title,
                                bars,
                                is_empty: is_empty_week,
                                div { class: "bg-card flex flex-col items-center gap-3 rounded-lg px-3 py-2",
                                    p { class: "text-[13px] font-medium text-balance",
                                        "{no_time_line}"
                                    }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        onclick: show_everyone,
                                        "Show everyone"
                                    }
                                }
                            }
                        }
                        section {
                            "aria-label": "Where the time went",
                            class: ranking_class,
                            div { class: "flex items-baseline justify-between gap-3",
                                h2 { class: "text-sm font-medium", "Where the time went" }
                                span { class: "text-muted-foreground text-xs tabular-nums",
                                    "{project_count_label}"
                                }
                            }
                            ProjectRanking {
                                rows: ranking.rows,
                                other: ranking.other,
                                empty_line,
                            }
                        }
                    }
                }
            }
        }
    }
}
