//! The tasks of the cycle, with the people, statuses, priorities, types and
//! labels they draw from.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

impl StatusId {
    /// The status as the React demo names it, for menu values and swap keys.
    pub fn value(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::InReview => "in_review",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PriorityId {
    Urgent,
    High,
    Medium,
    Low,
    None,
}

impl PriorityId {
    /// The priority as the React demo names it, for menu values and swap
    /// keys.
    pub fn value(self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::None => "none",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IssueTypeId {
    Task,
    Bug,
    Story,
    Epic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub id: StatusId,
    pub name: &'static str,
    pub color: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Priority {
    pub id: PriorityId,
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IssueType {
    pub id: IssueTypeId,
    pub name: &'static str,
    pub color: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
}

/// A child issue. Its number is its identity: React's id is `mos-` and the
/// number, or `child-` and the number for one added here.
#[derive(Clone, Debug, PartialEq)]
pub struct ChildIssue {
    pub number: u32,
    pub title: String,
    pub status: StatusId,
    pub assignee_id: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Created,
    Status,
    Assignee,
    Estimate,
    Label,
}

/// What a feed item is: a comment, or a change of a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedKind {
    Comment,
    Change(ChangeKind),
}

/// A comment or a change in the task's feed. `text` is the comment's body,
/// or the sentence that tells the change.
#[derive(Clone, Debug, PartialEq)]
pub struct FeedItem {
    pub id: String,
    pub author_id: &'static str,
    pub at: String,
    pub kind: FeedKind,
    pub text: String,
}

/// Time someone tracked on the task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkedTime {
    pub person_id: &'static str,
    pub minutes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentTask {
    pub number: u32,
    pub title: &'static str,
}

/// A task of the cycle. Its number is its identity: React's id is always
/// `mos-` and the number.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskDetail {
    pub number: u32,
    pub title: &'static str,
    pub kind: IssueTypeId,
    pub status: StatusId,
    pub priority: PriorityId,
    pub label_ids: Vec<&'static str>,
    pub assignee_ids: Vec<&'static str>,
    pub due: Option<String>,
    pub estimate_minutes: Option<u32>,
    pub created_at: &'static str,
    pub updated_at: String,
    pub reporter_id: &'static str,
    pub parent: Option<ParentTask>,
    pub description: Vec<String>,
    pub children: Vec<ChildIssue>,
    pub feed: Vec<FeedItem>,
    pub worked: Vec<WorkedTime>,
}

pub const TEAM_KEY: &str = "MOS";

pub const TEAM_NAME: &str = "Mossline Web";

pub const TODAY: &str = "2026-11-05";

pub const CURRENT_USER_ID: &str = "amara";

pub const PEOPLE: [Person; 5] = [
    Person {
        id: "amara",
        name: "Amara Okafor",
    },
    Person {
        id: "leo",
        name: "Léo Martin",
    },
    Person {
        id: "sana",
        name: "Sana Iqbal",
    },
    Person {
        id: "tomas",
        name: "Tomás Rivera",
    },
    Person {
        id: "mei",
        name: "Mei Lin",
    },
];

pub const STATUSES: [Status; 5] = [
    Status {
        id: StatusId::Backlog,
        name: "Backlog",
        color: "var(--muted-foreground)",
    },
    Status {
        id: StatusId::Todo,
        name: "Todo",
        color: "var(--muted-foreground)",
    },
    Status {
        id: StatusId::InProgress,
        name: "In progress",
        color: "var(--warning)",
    },
    Status {
        id: StatusId::InReview,
        name: "In review",
        color: "var(--primary)",
    },
    Status {
        id: StatusId::Done,
        name: "Done",
        color: "var(--success)",
    },
];

pub const PRIORITIES: [Priority; 5] = [
    Priority {
        id: PriorityId::Urgent,
        name: "Urgent",
    },
    Priority {
        id: PriorityId::High,
        name: "High",
    },
    Priority {
        id: PriorityId::Medium,
        name: "Medium",
    },
    Priority {
        id: PriorityId::Low,
        name: "Low",
    },
    Priority {
        id: PriorityId::None,
        name: "No priority",
    },
];

pub const ISSUE_TYPES: [IssueType; 4] = [
    IssueType {
        id: IssueTypeId::Task,
        name: "Task",
        color: "var(--info)",
    },
    IssueType {
        id: IssueTypeId::Bug,
        name: "Bug",
        color: "var(--destructive)",
    },
    IssueType {
        id: IssueTypeId::Story,
        name: "Story",
        color: "var(--success)",
    },
    IssueType {
        id: IssueTypeId::Epic,
        name: "Epic",
        color: "var(--primary)",
    },
];

pub const LABELS: [Label; 6] = [
    Label {
        id: "frontend",
        name: "Frontend",
        color: "var(--info)",
    },
    Label {
        id: "design",
        name: "Design",
        color: "hsl(280 62% 58%)",
    },
    Label {
        id: "api",
        name: "API",
        color: "var(--success)",
    },
    Label {
        id: "mobile",
        name: "Mobile",
        color: "hsl(190 75% 40%)",
    },
    Label {
        id: "performance",
        name: "Performance",
        color: "var(--warning)",
    },
    Label {
        id: "accessibility",
        name: "Accessibility",
        color: "hsl(330 70% 55%)",
    },
];

fn child(
    number: u32,
    title: &str,
    status: StatusId,
    assignee_id: Option<&'static str>,
) -> ChildIssue {
    ChildIssue {
        number,
        title: title.to_string(),
        status,
        assignee_id,
    }
}

fn change(id: &str, author_id: &'static str, at: &str, kind: ChangeKind, text: &str) -> FeedItem {
    FeedItem {
        id: id.to_string(),
        author_id,
        at: at.to_string(),
        kind: FeedKind::Change(kind),
        text: text.to_string(),
    }
}

fn comment(id: &str, author_id: &'static str, at: &str, body: &str) -> FeedItem {
    FeedItem {
        id: id.to_string(),
        author_id,
        at: at.to_string(),
        kind: FeedKind::Comment,
        text: body.to_string(),
    }
}

fn paragraphs_of(paragraphs: &[&str]) -> Vec<String> {
    let owned = paragraphs.iter().map(|paragraph| paragraph.to_string());
    owned.collect()
}

fn calendar_task() -> TaskDetail {
    TaskDetail {
        number: 148,
        title: "Booking calendar skips the first week on Safari",
        kind: IssueTypeId::Bug,
        status: StatusId::InProgress,
        priority: PriorityId::Urgent,
        label_ids: vec!["frontend"],
        assignee_ids: vec!["leo"],
        due: Some("2026-11-06".to_string()),
        estimate_minutes: Some(480),
        created_at: "2026-11-02T09:14:00",
        updated_at: "2026-11-05T10:31:00".to_string(),
        reporter_id: "mei",
        worked: vec![
            WorkedTime {
                person_id: "leo",
                minutes: 145,
            },
            WorkedTime {
                person_id: "sana",
                minutes: 55,
            },
        ],
        parent: Some(ParentTask {
            number: 131,
            title: "Booking flow redesign",
        }),
        description: paragraphs_of(&[
            "On Safari, the booking calendar opens on the second week of the month when the month starts on a Sunday. The first row of days is never drawn, so nobody can book the 1st or the 2nd.",
            "Open a studio page, pick November and look at the first row: it is there in the other browsers and missing in Safari.",
            "The month should start on its first day in every browser, with the week starting on the day set for the workspace.",
        ]),
        children: vec![
            child(
                149,
                "Reproduce on the last two Safari versions",
                StatusId::Done,
                Some("leo"),
            ),
            child(
                150,
                "Fix the week offset when a month starts on Sunday",
                StatusId::InProgress,
                Some("leo"),
            ),
            child(
                151,
                "Add a test month that starts on a Sunday",
                StatusId::Todo,
                Some("sana"),
            ),
            child(
                153,
                "Check the calendar in the mobile web view",
                StatusId::Todo,
                Some("tomas"),
            ),
        ],
        feed: vec![
            change(
                "f-148-1",
                "mei",
                "2026-11-02T09:14:00",
                ChangeKind::Created,
                "created the task",
            ),
            change(
                "f-148-2",
                "mei",
                "2026-11-02T09:15:00",
                ChangeKind::Assignee,
                "assigned Léo Martin",
            ),
            comment(
                "f-148-3",
                "leo",
                "2026-11-03T11:02:00",
                "Reproduced on both versions. It only happens when the 1st is a Sunday and the week starts on Monday.",
            ),
            change(
                "f-148-4",
                "leo",
                "2026-11-04T08:40:00",
                ChangeKind::Status,
                "moved it from Todo to In progress",
            ),
            comment(
                "f-148-5",
                "sana",
                "2026-11-04T16:20:00",
                "The week number for the 1st comes back one higher on Safari. I can pair on it tomorrow morning.",
            ),
            change(
                "f-148-6",
                "leo",
                "2026-11-05T09:05:00",
                ChangeKind::Estimate,
                "set the estimate to 8h 00m",
            ),
            comment(
                "f-148-7",
                "mei",
                "2026-11-05T10:31:00",
                "Studios open November bookings on Monday, so this is the one to land first.",
            ),
        ],
    }
}

fn drafts_task() -> TaskDetail {
    TaskDetail {
        number: 152,
        title: "Offline drafts for field notes",
        kind: IssueTypeId::Story,
        status: StatusId::InProgress,
        priority: PriorityId::High,
        label_ids: vec!["frontend", "mobile"],
        assignee_ids: vec!["tomas", "amara"],
        due: Some("2026-11-12".to_string()),
        estimate_minutes: None,
        created_at: "2026-10-29T14:02:00",
        updated_at: "2026-11-04T17:45:00".to_string(),
        reporter_id: "mei",
        worked: vec![
            WorkedTime {
                person_id: "tomas",
                minutes: 380,
            },
            WorkedTime {
                person_id: "amara",
                minutes: 150,
            },
        ],
        parent: None,
        description: paragraphs_of(&[
            "A note written without a connection stays on the device as a draft and syncs on its own once the device is back online.",
            "Drafts show a quiet mark in the list until they are synced, and a conflict keeps both versions side by side.",
        ]),
        children: vec![
            child(
                156,
                "Store drafts on the device",
                StatusId::Done,
                Some("tomas"),
            ),
            child(
                157,
                "Draft mark in the notes list",
                StatusId::Done,
                Some("amara"),
            ),
            child(
                158,
                "Sync drafts when the device is back online",
                StatusId::InProgress,
                Some("tomas"),
            ),
            child(
                159,
                "Conflict view with both versions",
                StatusId::Todo,
                Some("amara"),
            ),
            child(162, "Copy for the offline banner", StatusId::Backlog, None),
        ],
        feed: vec![
            change(
                "f-152-1",
                "mei",
                "2026-10-29T14:02:00",
                ChangeKind::Created,
                "created the task",
            ),
            comment(
                "f-152-2",
                "amara",
                "2026-11-03T10:12:00",
                "The draft mark is in review. I kept it to a small dot so the list does not get louder.",
            ),
            change(
                "f-152-3",
                "tomas",
                "2026-11-04T17:45:00",
                ChangeKind::Label,
                "added the label Mobile",
            ),
        ],
    }
}

fn share_links_task() -> TaskDetail {
    TaskDetail {
        number: 139,
        title: "Rate limit the public share links",
        kind: IssueTypeId::Task,
        status: StatusId::InReview,
        priority: PriorityId::High,
        label_ids: vec!["api"],
        assignee_ids: vec!["sana"],
        due: Some("2026-11-04".to_string()),
        estimate_minutes: Some(240),
        created_at: "2026-10-27T11:30:00",
        updated_at: "2026-11-03T15:10:00".to_string(),
        reporter_id: "sana",
        worked: vec![WorkedTime {
            person_id: "sana",
            minutes: 265,
        }],
        parent: None,
        description: paragraphs_of(&[
            "Shared notes can be opened by anyone with the link. Limit each link to a fair number of opens per minute so a leaked link cannot be scraped.",
        ]),
        children: Vec::new(),
        feed: vec![
            change(
                "f-139-1",
                "sana",
                "2026-10-27T11:30:00",
                ChangeKind::Created,
                "created the task",
            ),
            change(
                "f-139-2",
                "sana",
                "2026-11-03T15:10:00",
                ChangeKind::Status,
                "moved it from In progress to In review",
            ),
        ],
    }
}

fn map_tiles_task() -> TaskDetail {
    TaskDetail {
        number: 163,
        title: "Map tiles flicker when zooming out",
        kind: IssueTypeId::Bug,
        status: StatusId::Todo,
        priority: PriorityId::None,
        label_ids: Vec::new(),
        assignee_ids: Vec::new(),
        due: None,
        estimate_minutes: None,
        created_at: "2026-11-04T13:22:00",
        updated_at: "2026-11-04T13:22:00".to_string(),
        reporter_id: "tomas",
        worked: Vec::new(),
        parent: None,
        description: paragraphs_of(&[
            "Zooming out on the garden map shows grey squares for a moment before the tiles come back.",
        ]),
        children: Vec::new(),
        feed: vec![change(
            "f-163-1",
            "tomas",
            "2026-11-04T13:22:00",
            ChangeKind::Created,
            "created the task",
        )],
    }
}

/// The tasks the cycle starts with, as React's `TASKS`.
pub fn first_tasks() -> Vec<TaskDetail> {
    vec![
        calendar_task(),
        drafts_task(),
        share_links_task(),
        map_tiles_task(),
    ]
}
