//! The lanes, tasks, people, types, priorities and labels the board starts
//! from.

use std::collections::HashMap;

use ndekoui_dioxus::icons::{
    BookmarkIcon, CheckIcon, CircleAlertIcon, CircleCheckIcon, CircleDashedIcon, CircleIcon,
    EclipseIcon, EyeIcon, Icon, ZapIcon,
};

/// A lane of the board, in the order of `LANES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

impl LaneId {
    /// The id React gives the lane, which is also its droppable id.
    pub fn value(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Todo => "todo",
            Self::InProgress => "in-progress",
            Self::InReview => "in-review",
            Self::Done => "done",
        }
    }

    pub fn meta(self) -> &'static LaneMeta {
        &LANES[self as usize]
    }
}

/// A type of issue, in the order of `ISSUE_TYPES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueType {
    Task,
    Bug,
    Story,
    Epic,
}

/// A priority, in the order of `PRIORITIES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Urgent,
    High,
    Medium,
    Low,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    S,
    M,
    L,
    Xl,
}

impl Size {
    pub fn label(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
            Self::Xl => "XL",
        }
    }
}

/// A label, in the order of `LABELS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelId {
    Design,
    Web,
    Mobile,
    Api,
    Research,
}

pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: String,
    pub number: String,
    pub title: String,
    pub issue_type: IssueType,
    pub priority: Priority,
    pub size: Option<Size>,
    pub labels: Vec<LabelId>,
    pub assignee_ids: Vec<&'static str>,
    pub estimate_minutes: u32,
    pub worked_minutes: u32,
    pub is_tracked: bool,
}

/// The task ids of each lane, in the order of `LANES`.
pub type Columns = [Vec<String>; 5];

pub struct Meta {
    pub label: &'static str,
    pub color: &'static str,
}

pub struct GlyphMeta {
    pub label: &'static str,
    pub color: &'static str,
    pub icon: Icon,
}

pub struct LaneMeta {
    pub id: LaneId,
    pub label: &'static str,
    pub color: &'static str,
    pub icon: Icon,
}

pub const LANES: &[LaneMeta] = &[
    LaneMeta {
        id: LaneId::Backlog,
        label: "Backlog",
        color: "var(--muted-foreground)",
        icon: CircleDashedIcon,
    },
    LaneMeta {
        id: LaneId::Todo,
        label: "Todo",
        color: "var(--info)",
        icon: CircleIcon,
    },
    LaneMeta {
        id: LaneId::InProgress,
        label: "In progress",
        color: "var(--warning)",
        icon: EclipseIcon,
    },
    LaneMeta {
        id: LaneId::InReview,
        label: "In review",
        color: "var(--primary)",
        icon: EyeIcon,
    },
    LaneMeta {
        id: LaneId::Done,
        label: "Done",
        color: "var(--success)",
        icon: CircleCheckIcon,
    },
];

/// Indexed by `IssueType`.
pub const ISSUE_TYPES: &[GlyphMeta] = &[
    GlyphMeta {
        label: "Task",
        color: "var(--info)",
        icon: CheckIcon,
    },
    GlyphMeta {
        label: "Bug",
        color: "var(--destructive)",
        icon: CircleAlertIcon,
    },
    GlyphMeta {
        label: "Story",
        color: "var(--success)",
        icon: BookmarkIcon,
    },
    GlyphMeta {
        label: "Epic",
        color: "var(--primary)",
        icon: ZapIcon,
    },
];

/// Indexed by `Priority`.
pub const PRIORITIES: &[Meta] = &[
    Meta {
        label: "Urgent",
        color: "var(--destructive)",
    },
    Meta {
        label: "High",
        color: "var(--warning)",
    },
    Meta {
        label: "Medium",
        color: "var(--info)",
    },
    Meta {
        label: "Low",
        color: "var(--muted-foreground)",
    },
];

/// Indexed by `LabelId`.
pub const LABELS: &[Meta] = &[
    Meta {
        label: "Design",
        color: "var(--primary)",
    },
    Meta {
        label: "Web",
        color: "var(--info)",
    },
    Meta {
        label: "Mobile",
        color: "var(--success)",
    },
    Meta {
        label: "API",
        color: "var(--warning)",
    },
    Meta {
        label: "Research",
        color: "var(--muted-foreground)",
    },
];

pub const PEOPLE: &[Person] = &[
    Person {
        id: "amara",
        name: "Amara Okafor",
    },
    Person {
        id: "lucas",
        name: "Lucas Moreau",
    },
    Person {
        id: "priya",
        name: "Priya Raman",
    },
    Person {
        id: "mateo",
        name: "Mateo Silva",
    },
    Person {
        id: "hana",
        name: "Hana Kobayashi",
    },
    Person {
        id: "jonas",
        name: "Jonas Weber",
    },
];

pub const TEAM_NAME: &str = "Product";

pub const TASK_PREFIX: &str = "LAT";

/// A task as the board first holds it.
struct TaskSeed {
    id: &'static str,
    number: &'static str,
    title: &'static str,
    issue_type: IssueType,
    priority: Priority,
    size: Option<Size>,
    labels: &'static [LabelId],
    assignee_ids: &'static [&'static str],
    estimate_minutes: u32,
    worked_minutes: u32,
    is_tracked: bool,
}

const TASK_LIST: &[TaskSeed] = &[
    TaskSeed {
        id: "task-151",
        number: "LAT-151",
        title: "Let managers export a timesheet as CSV",
        issue_type: IssueType::Story,
        priority: Priority::Medium,
        size: Some(Size::M),
        labels: &[LabelId::Web, LabelId::Api],
        assignee_ids: &[],
        estimate_minutes: 0,
        worked_minutes: 0,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-150",
        number: "LAT-150",
        title: "Interview three teams about weekly planning",
        issue_type: IssueType::Task,
        priority: Priority::Low,
        size: Some(Size::S),
        labels: &[LabelId::Research],
        assignee_ids: &["hana"],
        estimate_minutes: 180,
        worked_minutes: 0,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-149",
        number: "LAT-149",
        title: "Dark mode for the public report pages",
        issue_type: IssueType::Epic,
        priority: Priority::Low,
        size: Some(Size::Xl),
        labels: &[LabelId::Design, LabelId::Web],
        assignee_ids: &[],
        estimate_minutes: 0,
        worked_minutes: 0,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-146",
        number: "LAT-146",
        title: "Timesheet export drops the last day of the month",
        issue_type: IssueType::Bug,
        priority: Priority::Urgent,
        size: Some(Size::S),
        labels: &[LabelId::Api],
        assignee_ids: &["mateo"],
        estimate_minutes: 120,
        worked_minutes: 25,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-145",
        number: "LAT-145",
        title: "Empty state for a project without tasks",
        issue_type: IssueType::Task,
        priority: Priority::Medium,
        size: Some(Size::S),
        labels: &[LabelId::Design],
        assignee_ids: &["amara"],
        estimate_minutes: 90,
        worked_minutes: 0,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-129",
        number: "LAT-129",
        title: "Test the invitation flow on a slow network",
        issue_type: IssueType::Task,
        priority: Priority::High,
        size: Some(Size::M),
        labels: &[LabelId::Web, LabelId::Mobile, LabelId::Research],
        assignee_ids: &["jonas"],
        estimate_minutes: 240,
        worked_minutes: 0,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-142",
        number: "LAT-142",
        title: "Redraw the onboarding checklist for small screens",
        issue_type: IssueType::Story,
        priority: Priority::High,
        size: Some(Size::L),
        labels: &[LabelId::Design, LabelId::Mobile],
        assignee_ids: &["amara", "priya"],
        estimate_minutes: 480,
        worked_minutes: 305,
        is_tracked: true,
    },
    TaskSeed {
        id: "task-141",
        number: "LAT-141",
        title: "Paginate the invoices endpoint",
        issue_type: IssueType::Task,
        priority: Priority::Medium,
        size: Some(Size::M),
        labels: &[LabelId::Api],
        assignee_ids: &["lucas"],
        estimate_minutes: 180,
        worked_minutes: 95,
        is_tracked: true,
    },
    TaskSeed {
        id: "task-120",
        number: "LAT-120",
        title: "Reports beta with two pilot customers",
        issue_type: IssueType::Epic,
        priority: Priority::High,
        size: Some(Size::Xl),
        labels: &[LabelId::Research, LabelId::Web],
        assignee_ids: &["hana", "lucas", "amara"],
        estimate_minutes: 0,
        worked_minutes: 640,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-144",
        number: "LAT-144",
        title: "Invoices total rounds to the wrong cent",
        issue_type: IssueType::Bug,
        priority: Priority::Urgent,
        size: Some(Size::S),
        labels: &[LabelId::Api],
        assignee_ids: &["mateo"],
        estimate_minutes: 60,
        worked_minutes: 20,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-136",
        number: "LAT-136",
        title: "Chart the hours of the week as day bars",
        issue_type: IssueType::Story,
        priority: Priority::Medium,
        size: Some(Size::M),
        labels: &[LabelId::Web, LabelId::Design],
        assignee_ids: &["priya"],
        estimate_minutes: 300,
        worked_minutes: 290,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-133",
        number: "LAT-133",
        title: "Fix the focus ring of the date picker",
        issue_type: IssueType::Bug,
        priority: Priority::Low,
        size: Some(Size::S),
        labels: &[LabelId::Web],
        assignee_ids: &["priya"],
        estimate_minutes: 45,
        worked_minutes: 40,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-119",
        number: "LAT-119",
        title: "Audit the contrast of the status chips",
        issue_type: IssueType::Task,
        priority: Priority::Medium,
        size: Some(Size::S),
        labels: &[LabelId::Design],
        assignee_ids: &["amara"],
        estimate_minutes: 120,
        worked_minutes: 110,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-117",
        number: "LAT-117",
        title: "Plan the reports beta with two customers",
        issue_type: IssueType::Task,
        priority: Priority::Medium,
        size: Some(Size::M),
        labels: &[LabelId::Research],
        assignee_ids: &["hana"],
        estimate_minutes: 150,
        worked_minutes: 165,
        is_tracked: false,
    },
    TaskSeed {
        id: "task-112",
        number: "LAT-112",
        title: "Sign in with a magic link on mobile",
        issue_type: IssueType::Story,
        priority: Priority::High,
        size: Some(Size::L),
        labels: &[LabelId::Mobile, LabelId::Api],
        assignee_ids: &["mateo", "jonas"],
        estimate_minutes: 600,
        worked_minutes: 540,
        is_tracked: false,
    },
];

const COLUMNS: [&[&str]; 5] = [
    &["task-151", "task-150", "task-149"],
    &["task-146", "task-145", "task-129"],
    &["task-142", "task-141", "task-120", "task-144"],
    &["task-136", "task-133"],
    &["task-119", "task-117", "task-112"],
];

fn task_of(seed: &TaskSeed) -> Task {
    Task {
        id: seed.id.to_string(),
        number: seed.number.to_string(),
        title: seed.title.to_string(),
        issue_type: seed.issue_type,
        priority: seed.priority,
        size: seed.size,
        labels: seed.labels.to_vec(),
        assignee_ids: seed.assignee_ids.to_vec(),
        estimate_minutes: seed.estimate_minutes,
        worked_minutes: seed.worked_minutes,
        is_tracked: seed.is_tracked,
    }
}

fn entry_of(seed: &TaskSeed) -> (String, Task) {
    let task = task_of(seed);
    (task.id.clone(), task)
}

fn owned_ids(ids: &[&str]) -> Vec<String> {
    let owned = ids.iter().map(|id| id.to_string());
    owned.collect()
}

/// The tasks the board starts with, by id.
pub fn first_tasks() -> HashMap<String, Task> {
    let entries = TASK_LIST.iter().map(entry_of);
    entries.collect()
}

/// The task ids each lane starts with.
pub fn first_columns() -> Columns {
    COLUMNS.map(owned_ids)
}
