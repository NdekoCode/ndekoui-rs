#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MilestoneState {
    Done,
    Current,
    Upcoming,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Todo,
    Doing,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Drawing,
    Sheet,
    Document,
}

#[derive(Clone)]
pub struct Milestone {
    pub title: &'static str,
    pub date: &'static str,
    pub state: MilestoneState,
}

#[derive(Clone)]
pub struct Task {
    pub title: &'static str,
    pub owner: &'static str,
    pub due: &'static str,
    pub state: TaskState,
}

#[derive(Clone)]
pub struct ProjectFile {
    pub name: &'static str,
    pub kind: FileKind,
    pub size: &'static str,
    pub updated_by: &'static str,
    pub updated: &'static str,
}

#[derive(Clone)]
pub struct ActivityItem {
    pub person: &'static str,
    pub action: &'static str,
    pub target: &'static str,
    pub when: &'static str,
}

#[derive(Clone)]
pub struct Workspace {
    pub name: &'static str,
    pub href: &'static str,
    pub projects_href: &'static str,
}

#[derive(Clone)]
pub struct Project {
    pub title: &'static str,
    pub status: &'static str,
    pub lead: &'static str,
    pub due: &'static str,
    pub tasks_done: u32,
    pub tasks_total: u32,
    pub summary: &'static str,
}

#[derive(Clone)]
pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    pub count: Option<u32>,
}

pub const WORKSPACE: Workspace = Workspace {
    name: "Morrow Studio",
    href: "#",
    projects_href: "#projects",
};

pub const PROJECT: Project = Project {
    title: "Harbour Street clinic fit-out",
    status: "On track",
    lead: "Noor Haddad",
    due: "Due 18 Dec",
    tasks_done: 24,
    tasks_total: 36,
    summary: "A ground-floor clinic in a former bank: four treatment rooms, a reception that keeps the old counter, and a step-free entrance on Harbour Street. The landlord signs off the drawings before the builder starts on 6 January.",
};

pub const MEMBERS: &[&str] = &[
    "Noor Haddad",
    "Tomasz Wilk",
    "Ama Owusu",
    "Lise Berg",
    "Jonah Reyes",
    "Priya Natarajan",
];

pub const TABS: &[Tab] = &[
    Tab {
        id: "overview",
        label: "Overview",
        count: None,
    },
    Tab {
        id: "tasks",
        label: "Tasks",
        count: Some(36),
    },
    Tab {
        id: "files",
        label: "Files",
        count: Some(8),
    },
    Tab {
        id: "activity",
        label: "Activity",
        count: None,
    },
];

pub const MILESTONES: &[Milestone] = &[
    Milestone {
        title: "Measured survey",
        date: "2 Sep",
        state: MilestoneState::Done,
    },
    Milestone {
        title: "Concept layout agreed",
        date: "27 Sep",
        state: MilestoneState::Done,
    },
    Milestone {
        title: "Change of use approved",
        date: "14 Nov",
        state: MilestoneState::Done,
    },
    Milestone {
        title: "Construction drawings",
        date: "18 Dec",
        state: MilestoneState::Current,
    },
    Milestone {
        title: "Builder starts on site",
        date: "6 Jan",
        state: MilestoneState::Upcoming,
    },
];

pub const TASKS: &[Task] = &[
    Task {
        title: "Detail the entrance ramp at 1:12",
        owner: "Tomasz Wilk",
        due: "9 Dec",
        state: TaskState::Doing,
    },
    Task {
        title: "Survey the old banking counter for reuse",
        owner: "Ama Owusu",
        due: "10 Dec",
        state: TaskState::Doing,
    },
    Task {
        title: "Acoustic walls between treatment rooms",
        owner: "Lise Berg",
        due: "11 Dec",
        state: TaskState::Todo,
    },
    Task {
        title: "Lighting layout for rooms 1 to 4",
        owner: "Jonah Reyes",
        due: "12 Dec",
        state: TaskState::Todo,
    },
    Task {
        title: "Finishes schedule for the reception",
        owner: "Noor Haddad",
        due: "13 Dec",
        state: TaskState::Todo,
    },
    Task {
        title: "Confirm drainage under the new sinks",
        owner: "Priya Natarajan",
        due: "15 Dec",
        state: TaskState::Todo,
    },
    Task {
        title: "Fire strategy sign-off",
        owner: "Tomasz Wilk",
        due: "16 Dec",
        state: TaskState::Todo,
    },
    Task {
        title: "Send drawings to the landlord",
        owner: "Noor Haddad",
        due: "18 Dec",
        state: TaskState::Todo,
    },
    Task {
        title: "Mark the walls to demolish",
        owner: "Ama Owusu",
        due: "28 Nov",
        state: TaskState::Done,
    },
    Task {
        title: "Asbestos survey of the ceiling void",
        owner: "Lise Berg",
        due: "21 Nov",
        state: TaskState::Done,
    },
];

pub const FILES: &[ProjectFile] = &[
    ProjectFile {
        name: "Ground floor plan, rev F.pdf",
        kind: FileKind::Drawing,
        size: "4.2 MB",
        updated_by: "Tomasz Wilk",
        updated: "Today",
    },
    ProjectFile {
        name: "Sections A to D, rev C.pdf",
        kind: FileKind::Drawing,
        size: "3.1 MB",
        updated_by: "Tomasz Wilk",
        updated: "Yesterday",
    },
    ProjectFile {
        name: "Door schedule.xlsx",
        kind: FileKind::Sheet,
        size: "96 KB",
        updated_by: "Ama Owusu",
        updated: "3 Dec",
    },
    ProjectFile {
        name: "Finishes schedule.xlsx",
        kind: FileKind::Sheet,
        size: "120 KB",
        updated_by: "Noor Haddad",
        updated: "2 Dec",
    },
    ProjectFile {
        name: "Client brief, signed.pdf",
        kind: FileKind::Document,
        size: "880 KB",
        updated_by: "Noor Haddad",
        updated: "12 Sep",
    },
    ProjectFile {
        name: "Measured survey.pdf",
        kind: FileKind::Drawing,
        size: "6.8 MB",
        updated_by: "Lise Berg",
        updated: "2 Sep",
    },
    ProjectFile {
        name: "Change of use decision.pdf",
        kind: FileKind::Document,
        size: "410 KB",
        updated_by: "Priya Natarajan",
        updated: "14 Nov",
    },
    ProjectFile {
        name: "Cost plan, stage 4.xlsx",
        kind: FileKind::Sheet,
        size: "64 KB",
        updated_by: "Jonah Reyes",
        updated: "29 Nov",
    },
];

pub const ACTIVITY: &[ActivityItem] = &[
    ActivityItem {
        person: "Tomasz Wilk",
        action: "uploaded",
        target: "Ground floor plan, rev F",
        when: "2 h ago",
    },
    ActivityItem {
        person: "Ama Owusu",
        action: "started",
        target: "Survey the old banking counter",
        when: "4 h ago",
    },
    ActivityItem {
        person: "Noor Haddad",
        action: "moved the due date of",
        target: "Send drawings to the landlord",
        when: "Yesterday",
    },
    ActivityItem {
        person: "Lise Berg",
        action: "finished",
        target: "Asbestos survey of the ceiling void",
        when: "21 Nov",
    },
    ActivityItem {
        person: "Priya Natarajan",
        action: "attached",
        target: "Change of use decision",
        when: "14 Nov",
    },
    ActivityItem {
        person: "Jonah Reyes",
        action: "updated",
        target: "Cost plan, stage 4",
        when: "29 Nov",
    },
];
