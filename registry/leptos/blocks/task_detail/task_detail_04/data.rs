//! The task, the people on it, its sub-tasks, comments and the changes
//! made to it.

#[allow(
    dead_code,
    reason = "the demo task shows one status, the glyph draws each of them"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
    pub first_name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Subtask {
    pub id: String,
    pub number: u32,
    pub title: String,
    pub is_done: bool,
    pub assignee_id: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaskComment {
    pub id: String,
    pub author_id: &'static str,
    pub at: &'static str,
    pub body: String,
    /// Order of what was added during the visit, which all shares the same
    /// time; 0 for what was there before.
    pub seq: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkEventKind {
    Created,
    Status,
    Assignee,
    Estimate,
    Subtask,
    Comment,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkEvent {
    pub id: String,
    pub kind: WorkEventKind,
    pub actor_id: &'static str,
    pub at: &'static str,
    pub text: String,
    pub seq: u64,
}

pub struct Task {
    pub key: &'static str,
    pub title: &'static str,
    pub project: &'static str,
    pub status: StatusId,
    pub assignee_ids: &'static [&'static str],
    pub due: &'static str,
    pub description: &'static str,
}

/// The previews read every time against one fixed moment, so the server and
/// the browser print the same labels.
pub const NOW: &str = "2026-11-05T11:00:00";

pub const TEAM_KEY: &str = "MOS";

pub const CURRENT_USER_ID: &str = "amara";

pub const PEOPLE: [Person; 5] = [
    Person {
        id: "amara",
        name: "Amara Okafor",
        first_name: "Amara",
    },
    Person {
        id: "leo",
        name: "Léo Martin",
        first_name: "Léo",
    },
    Person {
        id: "sana",
        name: "Sana Iqbal",
        first_name: "Sana",
    },
    Person {
        id: "tomas",
        name: "Tomás Rivera",
        first_name: "Tomás",
    },
    Person {
        id: "mei",
        name: "Mei Lin",
        first_name: "Mei",
    },
];

pub const TASK: Task = Task {
    key: "MOS-214",
    title: "Export invoices as CSV",
    project: "Billing",
    status: StatusId::InProgress,
    assignee_ids: &["leo", "tomas"],
    due: "2026-11-07",
    description: "Finance copies invoices into the ledger by hand every month. Add an export on the invoices page that writes the filtered range to a CSV file finance can import as it is.",
};

fn subtask_of(number: u32, title: &str, is_done: bool, assignee_id: &'static str) -> Subtask {
    Subtask {
        id: format!("mos-{number}"),
        number,
        title: title.to_string(),
        is_done,
        assignee_id: Some(assignee_id),
    }
}

pub fn first_subtasks() -> Vec<Subtask> {
    vec![
        subtask_of(215, "Pick the columns finance needs", true, "leo"),
        subtask_of(216, "Write the CSV writer with escaped fields", true, "leo"),
        subtask_of(218, "Add the totals row", false, "leo"),
        subtask_of(219, "Dates in the account time zone", false, "tomas"),
        subtask_of(220, "Download button on the invoices page", false, "mei"),
    ]
}

fn comment_of(id: &str, author_id: &'static str, at: &'static str, body: &str) -> TaskComment {
    TaskComment {
        id: id.to_string(),
        author_id,
        at,
        body: body.to_string(),
        seq: 0,
    }
}

pub fn first_comments() -> Vec<TaskComment> {
    vec![
        comment_of(
            "c1",
            "sana",
            "2026-11-04T15:20:00",
            "Should the export include voided invoices? Finance filters them out by hand today.",
        ),
        comment_of(
            "c2",
            "leo",
            "2026-11-04T16:05:00",
            "I would keep them with a Status column, so the totals still match the ledger.",
        ),
        comment_of(
            "c3",
            "tomas",
            "2026-11-05T10:05:00",
            "@Amara Okafor the time zone part is in review. Dates now follow the account setting.",
        ),
    ]
}

fn event_of(
    id: &str,
    kind: WorkEventKind,
    actor_id: &'static str,
    at: &'static str,
    text: &str,
) -> WorkEvent {
    WorkEvent {
        id: id.to_string(),
        kind,
        actor_id,
        at,
        text: text.to_string(),
        seq: 0,
    }
}

pub fn first_events() -> Vec<WorkEvent> {
    vec![
        event_of(
            "e1",
            WorkEventKind::Created,
            "sana",
            "2026-11-03T09:12:00",
            "created the task",
        ),
        event_of(
            "e2",
            WorkEventKind::Assignee,
            "mei",
            "2026-11-04T10:05:00",
            "assigned Léo and Tomás",
        ),
        event_of(
            "e3",
            WorkEventKind::Estimate,
            "leo",
            "2026-11-04T10:20:00",
            "set the estimate to 6h",
        ),
        event_of(
            "e4",
            WorkEventKind::Status,
            "leo",
            "2026-11-04T14:02:00",
            "moved the task to In progress",
        ),
        event_of(
            "e5",
            WorkEventKind::Subtask,
            "leo",
            "2026-11-05T09:40:00",
            "completed MOS-216 Write the CSV writer with escaped fields",
        ),
    ]
}

/// What the team answers to the first comments of the visit, in order.
pub fn later_replies() -> Vec<TaskComment> {
    vec![
        comment_of(
            "later-1",
            "leo",
            NOW,
            "Thanks, I will fold that into the totals row change.",
        ),
        comment_of(
            "later-2",
            "tomas",
            NOW,
            "Noted. I will check it on the October file after lunch.",
        ),
    ]
}
