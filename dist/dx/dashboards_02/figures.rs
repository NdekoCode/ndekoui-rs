use std::cmp::Ordering;

use super::data::{
    MEMBERS, Member, MemberId, PROJECTS, ProjectId, WEEKS, Week, WeekId, member_week_of,
};

/// Whose time the report shows: the whole team or one member.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Everyone,
    Member(MemberId),
}

impl Scope {
    /// The value of the scope's option, also written in the export's file name.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Everyone => "everyone",
            Self::Member(member_id) => member_id.value(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekQuery {
    pub week_id: WeekId,
    pub scope: Scope,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayBar {
    pub axis_label: String,
    pub label: String,
    pub minutes: u32,
    pub is_today: bool,
    pub is_ahead: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RankedProject {
    pub id: ProjectId,
    pub name: &'static str,
    pub minutes: u32,
    pub share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OtherProjects {
    pub count: usize,
    pub minutes: u32,
    pub share: f64,
}

/// The ranked projects, the rest grouped as one row, and how many projects there are.
#[derive(Clone, Debug, PartialEq)]
pub struct Ranking {
    pub rows: Vec<RankedProject>,
    pub other: Option<OtherProjects>,
    pub project_count: usize,
}

/// A duration split for display.
pub struct DurationParts {
    pub hours: u32,
    pub minutes: u32,
}

const RANKED_ROWS: usize = 4;

const WORKING_DAYS: usize = 5;

const MINUTES_PER_HOUR: u32 = 60;

pub fn week_of(week_id: WeekId) -> &'static Week {
    let week = WEEKS.iter().find(|candidate| candidate.id == week_id);
    if let Some(week) = week {
        return week;
    }
    &WEEKS[0]
}

pub fn member_of(scope: Scope) -> Option<&'static Member> {
    MEMBERS
        .iter()
        .find(|candidate| Scope::Member(candidate.id) == scope)
}

fn members_in(scope: Scope) -> Vec<MemberId> {
    let Scope::Member(member_id) = scope else {
        let ids = MEMBERS.iter().map(|member| member.id);
        return ids.collect();
    };
    vec![member_id]
}

fn sum_of(values: &[u32]) -> u32 {
    values.iter().sum()
}

fn is_ahead_of(week: &Week, index: usize) -> bool {
    let Some(today_index) = week.today_index else {
        return false;
    };
    index > today_index
}

fn day_minutes_of(member_ids: &[MemberId], week_id: WeekId, index: usize) -> Vec<u32> {
    let mut minutes = Vec::new();
    for member_id in member_ids {
        let member_week = member_week_of(*member_id, week_id);
        minutes.push(member_week.days[index]);
    }
    minutes
}

pub fn day_bars_of(query: WeekQuery) -> Vec<DayBar> {
    let week = week_of(query.week_id);
    let member_ids = members_in(query.scope);
    let mut bars = Vec::new();
    for (index, day) in week.days.iter().enumerate() {
        let day_minutes = day_minutes_of(&member_ids, query.week_id, index);
        let minutes = sum_of(&day_minutes);
        let is_today = week.today_index == Some(index);
        let is_ahead = is_ahead_of(week, index);
        bars.push(DayBar {
            axis_label: format!("{} {}", day.short, day.date),
            label: format!("{} {} {}", day.name, day.date, day.month),
            minutes,
            is_today,
            is_ahead,
        });
    }
    bars
}

pub fn total_minutes_of(bars: &[DayBar]) -> u32 {
    let minutes: Vec<u32> = bars.iter().map(|bar| bar.minutes).collect();
    sum_of(&minutes)
}

/// Monday to Friday, counted up to today while the week is running.
pub fn working_days_so_far_of(week: &Week) -> usize {
    let Some(today_index) = week.today_index else {
        return WORKING_DAYS;
    };
    let days_so_far = today_index + 1;
    days_so_far.min(WORKING_DAYS)
}

/// Weekend time stays in the total but not in the average of a working day.
pub fn average_workday_minutes_of(bars: &[DayBar], week: &Week) -> u32 {
    let working_days = working_days_so_far_of(week);
    let weekday_bars = bars.get(..WORKING_DAYS).unwrap_or(bars);
    let weekday_minutes = total_minutes_of(weekday_bars);
    let average = f64::from(weekday_minutes) / working_days as f64;
    average.round() as u32
}

fn add_minutes(totals: &mut Vec<(ProjectId, u32)>, project_id: ProjectId, minutes: u32) {
    let total = totals.iter_mut().find(|(id, _)| *id == project_id);
    if let Some((_, current)) = total {
        *current += minutes;
        return;
    }
    totals.push((project_id, minutes));
}

fn add_member_week(totals: &mut Vec<(ProjectId, u32)>, member_id: MemberId, week_id: WeekId) {
    let member_week = member_week_of(member_id, week_id);
    let week_total = sum_of(&member_week.days);
    let mix_count = member_week.mix.len();
    let last_mix_index = mix_count.saturating_sub(1);
    let mut allocated = 0;
    for (index, entry) in member_week.mix.iter().enumerate() {
        let is_last = index == last_mix_index;
        if is_last {
            let remainder = week_total.saturating_sub(allocated);
            add_minutes(totals, entry.project_id, remainder);
            continue;
        }
        let raw_minutes = f64::from(week_total) * entry.share;
        let minutes = raw_minutes.round() as u32;
        allocated += minutes;
        add_minutes(totals, entry.project_id, minutes);
    }
}

fn project_name_of(project_id: ProjectId) -> &'static str {
    let project = PROJECTS.iter().find(|candidate| candidate.id == project_id);
    if let Some(project) = project {
        return project.name;
    }
    project_id.value()
}

fn share_of(minutes: u32, total_minutes: u32) -> f64 {
    if total_minutes == 0 {
        return 0.0;
    }
    f64::from(minutes) / f64::from(total_minutes)
}

fn by_minutes_then_name(first: &RankedProject, second: &RankedProject) -> Ordering {
    let by_minutes = second.minutes.cmp(&first.minutes);
    let by_name = first.name.cmp(second.name);
    by_minutes.then(by_name)
}

fn ranked_project_of(project_id: ProjectId, minutes: u32, total_minutes: u32) -> RankedProject {
    RankedProject {
        id: project_id,
        name: project_name_of(project_id),
        minutes,
        share: share_of(minutes, total_minutes),
    }
}

pub fn ranking_of(query: WeekQuery) -> Ranking {
    let mut totals = Vec::new();
    let member_ids = members_in(query.scope);
    for member_id in member_ids {
        add_member_week(&mut totals, member_id, query.week_id);
    }
    let all_minutes: Vec<u32> = totals.iter().map(|(_, minutes)| *minutes).collect();
    let total_minutes = sum_of(&all_minutes);
    let mut sorted = Vec::new();
    for (project_id, minutes) in totals {
        sorted.push(ranked_project_of(project_id, minutes, total_minutes));
    }
    sorted.sort_by(by_minutes_then_name);
    let project_count = sorted.len();
    let ranked_count = RANKED_ROWS.min(project_count);
    let rest = sorted.split_off(ranked_count);
    let rest_each: Vec<u32> = rest.iter().map(|project| project.minutes).collect();
    let rest_minutes = sum_of(&rest_each);
    let other = other_of(rest.len(), rest_minutes, total_minutes);
    Ranking {
        rows: sorted,
        other,
        project_count,
    }
}

fn other_of(count: usize, minutes: u32, total_minutes: u32) -> Option<OtherProjects> {
    if count == 0 {
        return None;
    }
    let share = share_of(minutes, total_minutes);
    Some(OtherProjects {
        count,
        minutes,
        share,
    })
}

pub fn duration_parts_of(total_minutes: u32) -> DurationParts {
    let hours = total_minutes / MINUTES_PER_HOUR;
    let minutes = total_minutes % MINUTES_PER_HOUR;
    DurationParts { hours, minutes }
}

pub fn format_duration(total_minutes: u32) -> String {
    let parts = duration_parts_of(total_minutes);
    format!("{}h {:02}m", parts.hours, parts.minutes)
}

pub fn csv_rows_of(bars: &[DayBar]) -> Vec<Vec<String>> {
    let header = vec![
        "Day".to_string(),
        "Tracked time".to_string(),
        "Minutes".to_string(),
    ];
    let mut rows = vec![header];
    for bar in bars {
        let duration = format_duration(bar.minutes);
        let minutes = bar.minutes.to_string();
        rows.push(vec![bar.label.clone(), duration, minutes]);
    }
    rows
}
