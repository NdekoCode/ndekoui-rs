use super::data::{
    Health, LEADS, Lead, LeadId, SPRINTS, Sprint, SprintId, WORKSTREAMS, Workstream,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkstreamRow {
    pub id: &'static str,
    pub name: &'static str,
    pub lead: &'static Lead,
    pub done: u32,
    pub open: u32,
    pub blocked: u32,
    pub planned: u32,
    pub share: f64,
    pub health: Health,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Totals {
    pub done: u32,
    pub open: u32,
    pub blocked: u32,
    pub planned: u32,
    pub share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalTone {
    Good,
    Behind,
    Neutral,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub tone: GoalTone,
    pub done: u32,
    pub planned: u32,
    pub share: f64,
    /// Where the team should be by today, as a share of the plan. `None` once the sprint is over.
    pub expected_share: Option<f64>,
    pub verdict: String,
    pub time_line: String,
}

pub fn sprint_of(sprint_id: SprintId) -> &'static Sprint {
    let sprint = SPRINTS.iter().find(|candidate| candidate.id == sprint_id);
    if let Some(sprint) = sprint {
        return sprint;
    }
    &SPRINTS[0]
}

fn lead_of(lead_id: LeadId) -> &'static Lead {
    let lead = LEADS.iter().find(|candidate| candidate.id == lead_id);
    if let Some(lead) = lead {
        return lead;
    }
    &LEADS[0]
}

fn share_of(part: u32, whole: u32) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    f64::from(part) / f64::from(whole)
}

fn sum_of(values: &[u32]) -> u32 {
    values.iter().sum()
}

fn row_of(sprint: &Sprint, workstream: &Workstream) -> WorkstreamRow {
    let figures = sprint
        .workstreams
        .iter()
        .find(|candidate| candidate.workstream_id == workstream.id);
    let done = figures.map_or(0, |found| found.done);
    let open = figures.map_or(0, |found| found.open);
    let blocked = figures.map_or(0, |found| found.blocked);
    let health = figures.map_or(Health::OnTrack, |found| found.health);
    let planned = done + open;
    WorkstreamRow {
        id: workstream.id,
        name: workstream.name,
        lead: lead_of(workstream.lead_id),
        done,
        open,
        blocked,
        planned,
        share: share_of(done, planned),
        health,
    }
}

pub fn rows_of(sprint: &Sprint) -> Vec<WorkstreamRow> {
    let mut rows = Vec::new();
    for workstream in WORKSTREAMS.iter() {
        rows.push(row_of(sprint, workstream));
    }
    rows
}

pub fn totals_of(rows: &[WorkstreamRow]) -> Totals {
    let done_each: Vec<u32> = rows.iter().map(|row| row.done).collect();
    let open_each: Vec<u32> = rows.iter().map(|row| row.open).collect();
    let blocked_each: Vec<u32> = rows.iter().map(|row| row.blocked).collect();
    let done = sum_of(&done_each);
    let open = sum_of(&open_each);
    let blocked = sum_of(&blocked_each);
    let planned = done + open;
    let share = share_of(done, planned);
    Totals {
        done,
        open,
        blocked,
        planned,
        share,
    }
}

fn task_count_of(count: u32) -> String {
    if count == 1 {
        return "1 task".to_string();
    }
    format!("{count} tasks")
}

fn day_count_of(count: u32) -> String {
    if count == 1 {
        return "1 working day".to_string();
    }
    format!("{count} working days")
}

fn pace_verdict_of(gap: i64) -> String {
    if gap == 0 {
        return "On pace".to_string();
    }
    let missing = gap.unsigned_abs();
    let count = u32::try_from(missing).unwrap_or(u32::MAX);
    let tasks = task_count_of(count);
    if gap > 0 {
        return format!("{tasks} ahead of pace");
    }
    format!("{tasks} behind pace")
}

fn pace_tone_of(gap: i64) -> GoalTone {
    if gap < 0 {
        return GoalTone::Behind;
    }
    GoalTone::Good
}

fn finished_tone_of(totals: &Totals) -> GoalTone {
    if totals.done == totals.planned {
        return GoalTone::Good;
    }
    GoalTone::Neutral
}

fn finished_verdict_of(totals: &Totals, sprint: &Sprint) -> String {
    let moved = totals.planned - totals.done;
    if moved == 0 {
        return "Every planned task was done".to_string();
    }
    let moved_tasks = task_count_of(moved);
    let next_sprint = sprint.number + 1;
    format!("{moved_tasks} moved to sprint {next_sprint}")
}

pub fn goal_of(sprint: &Sprint, totals: &Totals) -> Goal {
    let is_finished = sprint.days_elapsed >= sprint.working_days;
    if is_finished {
        return Goal {
            tone: finished_tone_of(totals),
            done: totals.done,
            planned: totals.planned,
            share: totals.share,
            expected_share: None,
            verdict: finished_verdict_of(totals, sprint),
            time_line: sprint.range_label.to_string(),
        };
    }
    let elapsed_share = share_of(sprint.days_elapsed, sprint.working_days);
    let raw_expected = f64::from(totals.planned) * elapsed_share;
    let expected = raw_expected.round() as u32;
    let gap = i64::from(totals.done) - i64::from(expected);
    let days_left = sprint.working_days - sprint.days_elapsed;
    let days_left_label = day_count_of(days_left);
    Goal {
        tone: pace_tone_of(gap),
        done: totals.done,
        planned: totals.planned,
        share: totals.share,
        expected_share: Some(share_of(expected, totals.planned)),
        verdict: pace_verdict_of(gap),
        time_line: format!("{days_left_label} left, {expected} expected done by today"),
    }
}

pub fn needs_attention(row: &WorkstreamRow) -> bool {
    row.health != Health::OnTrack
}

fn format_share(share: f64) -> String {
    let rounded = percent_amount_of(share);
    format!("{rounded}%")
}

pub fn percent_amount_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

pub fn csv_rows_of(rows: &[WorkstreamRow]) -> Vec<Vec<String>> {
    let header = vec![
        "Workstream".to_string(),
        "Lead".to_string(),
        "Done".to_string(),
        "Open".to_string(),
        "Blocked".to_string(),
        "Progress".to_string(),
        "Health".to_string(),
    ];
    let mut lines = vec![header];
    for row in rows {
        let meta = row.health.meta();
        lines.push(vec![
            row.name.to_string(),
            row.lead.name.to_string(),
            row.done.to_string(),
            row.open.to_string(),
            row.blocked.to_string(),
            format_share(row.share),
            meta.label.to_string(),
        ]);
    }
    lines
}
