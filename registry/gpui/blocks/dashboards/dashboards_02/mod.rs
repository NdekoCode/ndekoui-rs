pub mod chart_kit;
pub mod data;
pub mod day_bars;
pub mod duration_figure;
pub mod figures;
pub mod project_ranking;
pub mod report_frame;

use std::sync::LazyLock;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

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
    ExportButton, PeriodOption, PeriodSwitch, ReportToolbar, download_csv, report_surface_look,
    use_simulated_load,
};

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

struct MemberFace {
    key: Key,
    name: &'static str,
}

component!(MemberFace);

impl MemberFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for MemberFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, .. } = self;

        Avatar::new().look(Look::new().size_5()).seed(name)
    }
}

struct WeekSkeleton {
    key: Key,
}

component!(WeekSkeleton);

impl WeekSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WeekSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let chart_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_5().p_5(),
        ]);
        let ranking_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_4().p_5(),
        ]);
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_4()
                    .lg(|look| look.grid_columns(&[Track::Fr(1.6), Track::Fr(1.0)])),
            )
            .data("aria-hidden", true)
            .child(
                div()
                    .look(chart_look)
                    .child(Skeleton::new().look(Look::new().h_3p5().w(rems(7.0))))
                    .child(
                        div()
                            .look(Look::new().flex().gap_8())
                            .child(Skeleton::new().look(Look::new().h_9().w_24()))
                            .child(Skeleton::new().look(Look::new().h_9().w_24())),
                    )
                    .child(
                        Skeleton::new()
                            .look(Look::new().h(px(204.0)).w_full().rounded(theme().radius_lg)),
                    ),
            )
            .child(
                div()
                    .look(ranking_look)
                    .child(Skeleton::new().look(Look::new().h_3p5().w(rems(9.0))))
                    .children(SKELETON_ROWS.into_iter().map(|row| {
                        div()
                            .id(row)
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(Skeleton::new().look(Look::new().h_3().w_full()))
                            .child(Skeleton::new().look(Look::new().h_1().w_3_4()))
                    })),
            )
    }
}

pub struct Dashboards02 {
    key: Key,
}

component!(Dashboards02);
ndekoui_gpui::default_new!(Dashboards02);

#[allow(dead_code)]
impl Dashboards02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dashboards02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let load = use_simulated_load(window, cx, INITIAL_QUERY);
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
        let change_week = {
            let requested = requested.clone();
            move |value: &'static str| {
                let Some(week_id) = week_id_of(value) else {
                    return;
                };
                let requested = requested;
                requested.write().week_id = week_id;
            }
        };
        let change_scope = {
            let requested = requested.clone();
            move |value: Option<String>| {
                let Some(value) = value else {
                    return;
                };
                let Some(scope) = scope_of(&value) else {
                    return;
                };
                let requested = requested;
                requested.write().scope = scope;
            }
        };
        let show_everyone = move |_: ClickEvent| {
            let requested = requested;
            requested.write().scope = Scope::Everyone;
        };
        let export_week = move |_: ()| download_csv(&file_name, &export_rows);
        let chart_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_5().p_5(),
        ]);
        let ranking_look = cn([
            report_surface_look(),
            Look::new().flex().flex_col().gap_3().p_5(),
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
                    .title(title)
                    .meta(meta)
                    .child(
                        Select::new()
                            .items(scope_items)
                            .value(requested_scope)
                            .on_value_change(change_scope)
                            .child(
                                SelectTrigger::new()
                                    .look(Look::new().w_40().sm(|look| look.w(rems(11.0))))
                                    .aria_label("Whose time")
                                    .child(SelectValue::new()),
                            )
                            .child(SelectContent::new().align(Align::End).children(
                                SCOPE_OPTIONS.iter().map(|option| {
                                    SelectItem::new()
                                        .key(option.label)
                                        .value(option.value.value())
                                        .when_some(option.member, |parent, member| {
                                            parent.child(MemberFace::new().name(member.name))
                                        })
                                        .child(option.label)
                                }),
                            )),
                    )
                    .child(
                        ExportButton::new()
                            .disabled(is_first_load)
                            .on_export(export_week),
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
                        PeriodSwitch::new(WEEK_OPTIONS.as_slice())
                            .label("Week")
                            .value(requested_week)
                            .is_updating(is_updating)
                            .on_value_change(change_week),
                    )
                    .map(|parent| {
                        if is_first_load {
                            return parent.child(WeekSkeleton::new());
                        }
                        parent.child(
                            html::tag()
                                .look(Look::new().grid().items_start().gap_4().lg(|look| {
                                    look.grid_columns(&[Track::Fr(1.6), Track::Fr(1.0)])
                                }))
                                .aria_busy(is_updating)
                                .child(
                                    div()
                                        .look(chart_look)
                                        .role(Role::Region)
                                        .aria_label("Hours by day")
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
                                                            Look::new().flex().flex_col().gap_0p5(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        ),
                                                                )
                                                                .child("Hours by day"),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child(day_note),
                                                        ),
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
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_wrap()
                                                        .gap_x_10()
                                                        .gap_y_3(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().flex().flex_col().gap_0p5(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child("Tracked"),
                                                        )
                                                        .child(
                                                            DurationFigure::new()
                                                                .look(
                                                                    Look::new()
                                                                        .text_lg()
                                                                        .line_height(rems(1.75))
                                                                        .font_weight(
                                                                            FontWeight::SEMIBOLD,
                                                                        ),
                                                                )
                                                                .minutes(total_minutes),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().flex().flex_col().gap_0p5(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child("Average a working day"),
                                                        )
                                                        .child(
                                                            DurationFigure::new()
                                                                .look(
                                                                    Look::new()
                                                                        .text_lg()
                                                                        .line_height(rems(1.75))
                                                                        .font_weight(
                                                                            FontWeight::SEMIBOLD,
                                                                        ),
                                                                )
                                                                .minutes(average_minutes),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child(format!(
                                                                    "Over {working_days_label}"
                                                                )),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            DayBars::new(bars)
                                                .title(chart_title)
                                                .is_empty(is_empty_week)
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .bg(theme().card)
                                                                .flex()
                                                                .flex_col()
                                                                .items_center()
                                                                .gap_3()
                                                                .rounded(theme().radius_lg)
                                                                .px_3()
                                                                .py_2(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_size(px(13.0))
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        )
                                                                        .balance(),
                                                                )
                                                                .child(no_time_line),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Outline)
                                                                .size(ButtonSize::Sm)
                                                                .on_click(show_everyone)
                                                                .child("Show everyone"),
                                                        ),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(ranking_look)
                                        .role(Role::Region)
                                        .aria_label("Where the time went")
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_baseline()
                                                        .justify_between()
                                                        .gap_3(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child("Where the time went"),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .tabular(),
                                                        )
                                                        .child(project_count_label),
                                                ),
                                        )
                                        .child(
                                            ProjectRanking::new(ranking.rows)
                                                .other(ranking.other)
                                                .empty_line(empty_line),
                                        ),
                                ),
                        )
                    }),
            )
    }
}
