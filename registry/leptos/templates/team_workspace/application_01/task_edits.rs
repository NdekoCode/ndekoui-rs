//! The edits a task takes: a patch of one property, which notes a status
//! change in the feed, a new task, and a new comment.

use ndekoui_leptos::time::{local_offset_ms, now_ms};

use super::data::{
    CURRENT_USER_ID, ChangeKind, ChildIssue, FeedItem, FeedKind, IssueTypeId, PriorityId, StatusId,
    TODAY, Task,
};
use super::task_model::status_of;

const MS_PER_SECOND: f64 = 1000.0;

const SECONDS_PER_MINUTE: u64 = 60;

const SECONDS_PER_HOUR: u64 = 3600;

const SECONDS_PER_DAY: u64 = 86_400;

/// One property of a task changed, as React's `Partial<Task>` patch.
#[derive(Clone, Debug, PartialEq)]
pub enum TaskPatch {
    Status(StatusId),
    Priority(PriorityId),
    Assignees(Vec<&'static str>),
    Labels(Vec<&'static str>),
    Due(Option<String>),
    Estimate(Option<u32>),
    Description(Vec<String>),
    Children(Vec<ChildIssue>),
}

/// The local time of day, as date-fns writes `HH:mm:ss`.
fn clock_time() -> String {
    let now = now_ms();
    let offset = local_offset_ms(now);
    let local_ms = now + offset;
    let local_seconds = local_ms / MS_PER_SECOND;
    let whole_seconds = local_seconds.floor() as u64;
    let of_day = whole_seconds % SECONDS_PER_DAY;
    let hours = of_day / SECONDS_PER_HOUR;
    let of_hour = of_day % SECONDS_PER_HOUR;
    let minutes = of_hour / SECONDS_PER_MINUTE;
    let seconds = of_day % SECONDS_PER_MINUTE;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

fn now_stamp() -> String {
    let time = clock_time();
    format!("{TODAY}T{time}")
}

fn local_id_of(prefix: &str) -> String {
    let stamp = now_ms() as u64;
    format!("{prefix}-{stamp}")
}

fn status_change_of(from: StatusId, to: StatusId) -> FeedItem {
    let from_name = status_of(from).name;
    let to_name = status_of(to).name;
    FeedItem {
        id: local_id_of("change"),
        author_id: CURRENT_USER_ID,
        at: now_stamp(),
        kind: FeedKind::Change(ChangeKind::Status),
        text: format!("moved it from {from_name} to {to_name}"),
    }
}

fn apply_patch(task: &mut Task, patch: TaskPatch) {
    match patch {
        TaskPatch::Status(status) => task.status = status,
        TaskPatch::Priority(priority) => task.priority = priority,
        TaskPatch::Assignees(ids) => task.assignee_ids = ids,
        TaskPatch::Labels(ids) => task.label_ids = ids,
        TaskPatch::Due(due) => task.due = due,
        TaskPatch::Estimate(minutes) => task.estimate_minutes = minutes,
        TaskPatch::Description(paragraphs) => task.description = paragraphs,
        TaskPatch::Children(children) => task.children = children,
    }
}

fn new_status_of(patch: &TaskPatch) -> Option<StatusId> {
    let TaskPatch::Status(status) = patch else {
        return None;
    };
    Some(*status)
}

/// The task with the patch applied; a new status adds a line to the feed.
pub fn patched_task(task: &Task, patch: TaskPatch) -> Task {
    let mut next = task.clone();
    let next_status = new_status_of(&patch);
    apply_patch(&mut next, patch);
    let Some(next_status) = next_status else {
        return next;
    };
    if next_status == task.status {
        return next;
    }
    let change = status_change_of(task.status, next_status);
    next.feed.push(change);
    next
}

/// A task just made in `status`, with the feed line that says so.
pub fn new_task_of(
    number: u32,
    status: StatusId,
    title: String,
    assignee_ids: Vec<&'static str>,
) -> Task {
    let stamp = now_stamp();
    let created = FeedItem {
        id: local_id_of("created"),
        author_id: CURRENT_USER_ID,
        at: stamp.clone(),
        kind: FeedKind::Change(ChangeKind::Created),
        text: "created the task".to_string(),
    };
    let id = format!("mos-{number}");
    Task {
        id,
        number,
        title,
        kind: IssueTypeId::Task,
        status,
        priority: PriorityId::None,
        label_ids: Vec::new(),
        assignee_ids,
        due: None,
        estimate_minutes: None,
        size: None,
        tracked_by_id: None,
        created_at: stamp,
        parent: None,
        description: Vec::new(),
        children: Vec::new(),
        feed: vec![created],
        worked: Vec::new(),
    }
}

pub fn comment_of(body: String) -> FeedItem {
    FeedItem {
        id: local_id_of("comment"),
        author_id: CURRENT_USER_ID,
        at: now_stamp(),
        kind: FeedKind::Comment,
        text: body,
    }
}

pub fn with_comment(task: &Task, comment: FeedItem) -> Task {
    let mut next = task.clone();
    next.feed.push(comment);
    next
}
