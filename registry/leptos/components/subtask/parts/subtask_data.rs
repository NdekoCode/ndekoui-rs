use leptos::prelude::*;

use super::subtask_parts::StatusId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subtask {
    pub id: String,
    pub number: u32,
    pub title: String,
    pub status: StatusId,
    pub assignee_id: Option<&'static str>,
}

pub const TEAM_KEY: &str = "MOS";

fn subtask_of(
    id: &str,
    number: u32,
    title: &str,
    status: StatusId,
    assignee_id: Option<&'static str>,
) -> Subtask {
    Subtask {
        id: id.to_string(),
        number,
        title: title.to_string(),
        status,
        assignee_id,
    }
}

/// The sub-tasks of the export task, as the demos start.
pub fn subtasks() -> Vec<Subtask> {
    vec![
        subtask_of(
            "mos-215",
            215,
            "Pick the columns finance needs",
            StatusId::Done,
            Some("leo"),
        ),
        subtask_of(
            "mos-216",
            216,
            "Write the CSV writer with escaped fields",
            StatusId::Done,
            Some("leo"),
        ),
        subtask_of(
            "mos-218",
            218,
            "Add the totals row",
            StatusId::InProgress,
            Some("leo"),
        ),
        subtask_of(
            "mos-219",
            219,
            "Respect the account time zone in dates",
            StatusId::InReview,
            Some("tomas"),
        ),
        subtask_of(
            "mos-220",
            220,
            "Download button on the invoices page",
            StatusId::Todo,
            Some("mei"),
        ),
        subtask_of(
            "mos-222",
            222,
            "Test with ten thousand invoices",
            StatusId::Done,
            Some("sana"),
        ),
        subtask_of(
            "mos-223",
            223,
            "Note the export in the changelog",
            StatusId::Backlog,
            None,
        ),
    ]
}

pub fn key_of(number: u32) -> String {
    format!("{TEAM_KEY}-{number}")
}

pub fn is_done(subtask: &Subtask) -> bool {
    subtask.status == StatusId::Done
}

pub fn done_count_of(subtasks: &[Subtask]) -> usize {
    subtasks.iter().filter(|subtask| is_done(subtask)).count()
}

fn toggled_status_of(status: StatusId) -> StatusId {
    if status == StatusId::Done {
        return StatusId::Todo;
    }
    StatusId::Done
}

fn toggled_of(subtask: &Subtask, subtask_id: &str) -> Subtask {
    if subtask.id != subtask_id {
        return subtask.clone();
    }
    Subtask {
        status: toggled_status_of(subtask.status),
        ..subtask.clone()
    }
}

pub fn with_toggled(subtasks: &[Subtask], subtask_id: &str) -> Vec<Subtask> {
    let toggled = subtasks
        .iter()
        .map(|subtask| toggled_of(subtask, subtask_id));
    toggled.collect()
}

pub fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("{count} {singular}");
    }
    format!("{count} {plural}")
}

fn subtask_in(subtasks: &[Subtask], subtask_id: &str) -> Option<Subtask> {
    let mut candidates = subtasks.iter();
    let found = candidates.find(|subtask| subtask.id == subtask_id);
    found.cloned()
}

/// A row keeps its first sub-task: this follows the sub-task with the same
/// id in the list, and keeps the last one once the row leaves it.
pub fn use_subtask(subtasks: Signal<Vec<Subtask>>, subtask: &Subtask) -> Memo<Subtask> {
    let first = subtask.clone();
    Memo::new(move |previous: Option<&Subtask>| {
        let found = subtasks.with(|all| subtask_in(all, &first.id));
        let kept = previous.unwrap_or(&first).clone();
        found.unwrap_or(kept)
    })
}

/// Whether the row's sub-task is done, as `use_subtask` follows it.
pub fn use_done_state(subtasks: Signal<Vec<Subtask>>, subtask: &Subtask) -> Signal<bool> {
    let current = use_subtask(subtasks, subtask);
    Signal::derive(move || current.with(is_done))
}

/// The first `count` sub-tasks, as a demo that shows fewer starts.
pub fn first_subtasks(count: usize) -> Vec<Subtask> {
    let first = subtasks().into_iter().take(count);
    first.collect()
}
