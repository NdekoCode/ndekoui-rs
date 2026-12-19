//! The tasks, people, statuses, priorities, types and labels the list
//! starts from.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusId {
    InProgress,
    InReview,
    Todo,
    Backlog,
    Done,
}

impl StatusId {
    /// The status as the React demo names it, for menu and filter values.
    pub fn value(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::InReview => "in_review",
            Self::Todo => "todo",
            Self::Backlog => "backlog",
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
    /// The priority as the React demo names it, for menu and filter values.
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

impl IssueTypeId {
    /// The type as the React demo names it, for filter values.
    pub fn value(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Bug => "bug",
            Self::Story => "story",
            Self::Epic => "epic",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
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
pub struct SubTaskCount {
    pub done: u32,
    pub total: u32,
}

/// A task of the list. Its number is its identity: React's id is always
/// `mos-` and the number.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub number: u32,
    pub title: String,
    pub kind: IssueTypeId,
    pub status: StatusId,
    pub priority: PriorityId,
    pub label_ids: Vec<&'static str>,
    pub assignee_ids: Vec<&'static str>,
    pub due: Option<&'static str>,
    pub sub_tasks: Option<SubTaskCount>,
    pub tracked_by_id: Option<&'static str>,
}

pub const TEAM_KEY: &str = "MOS";

pub const TODAY: &str = "2026-11-05";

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
        id: StatusId::Todo,
        name: "Todo",
        color: "var(--muted-foreground)",
    },
    Status {
        id: StatusId::Backlog,
        name: "Backlog",
        color: "var(--muted-foreground)",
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

/// A task of the first list, with fixed text.
struct TaskSeed {
    number: u32,
    title: &'static str,
    kind: IssueTypeId,
    status: StatusId,
    priority: PriorityId,
    label_ids: &'static [&'static str],
    assignee_ids: &'static [&'static str],
    due: Option<&'static str>,
    sub_tasks: Option<SubTaskCount>,
    tracked_by_id: Option<&'static str>,
}

const TASKS: [TaskSeed; 18] = [
    TaskSeed {
        number: 148,
        title: "Booking calendar skips the first week on Safari",
        kind: IssueTypeId::Bug,
        status: StatusId::InProgress,
        priority: PriorityId::Urgent,
        label_ids: &["frontend"],
        assignee_ids: &["leo"],
        due: Some("2026-11-06"),
        sub_tasks: None,
        tracked_by_id: Some("leo"),
    },
    TaskSeed {
        number: 152,
        title: "Offline drafts for field notes",
        kind: IssueTypeId::Story,
        status: StatusId::InProgress,
        priority: PriorityId::High,
        label_ids: &["frontend", "mobile"],
        assignee_ids: &["tomas", "amara"],
        due: Some("2026-11-12"),
        sub_tasks: Some(SubTaskCount { done: 2, total: 5 }),
        tracked_by_id: None,
    },
    TaskSeed {
        number: 139,
        title: "Rate limit the public share links",
        kind: IssueTypeId::Task,
        status: StatusId::InReview,
        priority: PriorityId::High,
        label_ids: &["api"],
        assignee_ids: &["sana"],
        due: Some("2026-11-04"),
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 155,
        title: "Empty states for the plant library",
        kind: IssueTypeId::Task,
        status: StatusId::InReview,
        priority: PriorityId::Medium,
        label_ids: &["design"],
        assignee_ids: &["amara"],
        due: Some("2026-11-09"),
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 160,
        title: "Sync photo captions across devices",
        kind: IssueTypeId::Story,
        status: StatusId::Todo,
        priority: PriorityId::Medium,
        label_ids: &["api", "mobile"],
        assignee_ids: &["sana", "tomas"],
        due: Some("2026-11-18"),
        sub_tasks: Some(SubTaskCount { done: 0, total: 3 }),
        tracked_by_id: None,
    },
    TaskSeed {
        number: 161,
        title: "Keyboard shortcuts sheet",
        kind: IssueTypeId::Task,
        status: StatusId::Todo,
        priority: PriorityId::Low,
        label_ids: &["frontend", "accessibility"],
        assignee_ids: &["leo"],
        due: None,
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 163,
        title: "Map tiles flicker when zooming out",
        kind: IssueTypeId::Bug,
        status: StatusId::Todo,
        priority: PriorityId::High,
        label_ids: &["frontend", "performance"],
        assignee_ids: &[],
        due: Some("2026-11-10"),
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 164,
        title: "Copy for the weekly digest email",
        kind: IssueTypeId::Task,
        status: StatusId::Todo,
        priority: PriorityId::Low,
        label_ids: &["design"],
        assignee_ids: &["mei"],
        due: Some("2026-11-20"),
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 166,
        title: "Search across notes and tags",
        kind: IssueTypeId::Epic,
        status: StatusId::Todo,
        priority: PriorityId::Medium,
        label_ids: &["api", "frontend", "performance"],
        assignee_ids: &["sana", "leo", "mei"],
        due: Some("2026-12-01"),
        sub_tasks: Some(SubTaskCount { done: 1, total: 6 }),
        tracked_by_id: None,
    },
    TaskSeed {
        number: 170,
        title: "Dark mode for the print view",
        kind: IssueTypeId::Task,
        status: StatusId::Backlog,
        priority: PriorityId::None,
        label_ids: &["design"],
        assignee_ids: &[],
        due: None,
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 171,
        title: "Import notes from a CSV file",
        kind: IssueTypeId::Story,
        status: StatusId::Backlog,
        priority: PriorityId::Low,
        label_ids: &["api"],
        assignee_ids: &[],
        due: None,
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 172,
        title: "Shorter cold start on the mobile app",
        kind: IssueTypeId::Task,
        status: StatusId::Backlog,
        priority: PriorityId::Medium,
        label_ids: &["mobile", "performance"],
        assignee_ids: &["tomas"],
        due: None,
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 174,
        title: "Screen reader names for the map controls",
        kind: IssueTypeId::Bug,
        status: StatusId::Backlog,
        priority: PriorityId::High,
        label_ids: &["accessibility"],
        assignee_ids: &[],
        due: None,
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 120,
        title: "Onboarding checklist",
        kind: IssueTypeId::Story,
        status: StatusId::Done,
        priority: PriorityId::Medium,
        label_ids: &["design", "frontend"],
        assignee_ids: &["amara", "leo"],
        due: Some("2026-10-30"),
        sub_tasks: Some(SubTaskCount { done: 4, total: 4 }),
        tracked_by_id: None,
    },
    TaskSeed {
        number: 124,
        title: "Crash when a photo has no capture date",
        kind: IssueTypeId::Bug,
        status: StatusId::Done,
        priority: PriorityId::Urgent,
        label_ids: &["mobile"],
        assignee_ids: &["tomas"],
        due: Some("2026-10-28"),
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 127,
        title: "Paginate the notes list",
        kind: IssueTypeId::Task,
        status: StatusId::Done,
        priority: PriorityId::Medium,
        label_ids: &["api", "performance"],
        assignee_ids: &["sana"],
        due: Some("2026-11-02"),
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 133,
        title: "Tag colours in the sidebar",
        kind: IssueTypeId::Task,
        status: StatusId::Done,
        priority: PriorityId::Low,
        label_ids: &["design"],
        assignee_ids: &["amara"],
        due: None,
        sub_tasks: None,
        tracked_by_id: None,
    },
    TaskSeed {
        number: 141,
        title: "Share sheet on Android",
        kind: IssueTypeId::Task,
        status: StatusId::Done,
        priority: PriorityId::Medium,
        label_ids: &["mobile"],
        assignee_ids: &["tomas"],
        due: Some("2026-11-03"),
        sub_tasks: None,
        tracked_by_id: None,
    },
];

fn task_of(seed: &TaskSeed) -> Task {
    Task {
        number: seed.number,
        title: seed.title.to_string(),
        kind: seed.kind,
        status: seed.status,
        priority: seed.priority,
        label_ids: seed.label_ids.to_vec(),
        assignee_ids: seed.assignee_ids.to_vec(),
        due: seed.due,
        sub_tasks: seed.sub_tasks,
        tracked_by_id: seed.tracked_by_id,
    }
}

/// The tasks the list starts with.
pub fn first_tasks() -> Vec<Task> {
    let tasks = TASKS.iter().map(task_of);
    tasks.collect()
}
