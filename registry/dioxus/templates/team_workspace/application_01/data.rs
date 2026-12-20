//! The workspace of the demo: its people, the tasks of the Mossline Web team
//! with their feeds, the inbox, and the team with its invitations.

use ndekoui_dioxus::icons::{
    CircleCheckIcon, CircleDashedIcon, CircleIcon, Columns3Icon, EclipseIcon, EyeIcon, Icon,
    InboxIcon, UsersIcon,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusId {
    InProgress,
    InReview,
    Todo,
    Backlog,
    Done,
}

impl StatusId {
    /// The value as the React demo names it, for menu values and swap keys.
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
    /// The value as the React demo names it, for menu values and swap keys.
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
    /// The value as the React demo names it, for menu values and swap keys.
    pub fn value(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Bug => "bug",
            Self::Story => "story",
            Self::Epic => "epic",
        }
    }
}

/// The size a task is given on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    S,
    M,
    L,
    Xl,
}

impl Size {
    /// The size as the React demo writes it.
    pub fn label(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
            Self::Xl => "XL",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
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
    pub color: &'static str,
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

/// A child issue. Its number is its identity: React's id is always `mos-`
/// and the number.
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
    Priority,
}

/// What a feed item is: a comment, or a change of a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedKind {
    Comment,
    Change(ChangeKind),
}

/// A comment or a change in a task's feed, React's `FeedComment` and
/// `FeedChange`. `text` is the comment's body, or the sentence that tells
/// the change.
#[derive(Clone, Debug, PartialEq)]
pub struct FeedItem {
    pub id: String,
    pub author_id: &'static str,
    pub at: String,
    pub kind: FeedKind,
    pub text: String,
}

/// Time worked on a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkedTime {
    pub minutes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentTask {
    pub number: u32,
    pub title: &'static str,
}

/// A task of the team. Its id is always `mos-` and its number.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: String,
    pub number: u32,
    pub title: String,
    pub kind: IssueTypeId,
    pub status: StatusId,
    pub priority: PriorityId,
    pub label_ids: Vec<&'static str>,
    pub assignee_ids: Vec<&'static str>,
    pub due: Option<String>,
    pub estimate_minutes: Option<u32>,
    pub size: Option<Size>,
    pub tracked_by_id: Option<&'static str>,
    pub created_at: String,
    pub parent: Option<ParentTask>,
    pub description: Vec<String>,
    pub children: Vec<ChildIssue>,
    pub feed: Vec<FeedItem>,
    pub worked: Vec<WorkedTime>,
}

/// A page of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Inbox,
    MyTasks,
    Board,
    Team,
}

/// A team, drawn as a tile in its colour.
#[derive(PartialEq)]
pub struct Entity {
    pub name: &'static str,
    pub color: &'static str,
}

#[derive(PartialEq)]
pub struct Workspace {
    pub id: &'static str,
    pub name: &'static str,
    pub member_count: usize,
}

pub struct NavItem {
    pub id: PageId,
    pub label: &'static str,
    pub icon: Icon,
}

pub struct NavGroup {
    pub id: &'static str,
    pub label: Option<&'static str>,
    pub team: Option<&'static Entity>,
    pub items: &'static [NavItem],
}

/// Pages live in a static list, so the same page is the same address.
impl PartialEq for NavItem {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

/// Groups live in a static list, so the same group is the same address.
impl PartialEq for NavGroup {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    Mention,
    Comment,
    Assigned,
    Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InboxItem {
    pub id: &'static str,
    pub kind: NotificationKind,
    pub sender_id: &'static str,
    pub task_number: u32,
    pub task_title: &'static str,
    pub task_type: IssueTypeId,
    pub event: &'static str,
    pub excerpt: Option<&'static str>,
    pub age: &'static str,
    pub is_unread: bool,
}

/// Where a member stands right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Tracking,
    Online,
    Away,
    Offline,
}

/// What a member may do in the team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Manager,
    Member,
    Viewer,
}

/// A task a member holds, or one nobody holds yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberTask {
    pub id: &'static str,
    pub number: &'static str,
    pub title: &'static str,
    pub issue_type: IssueTypeId,
    pub status: StatusId,
}

/// The time a member tracked today on one task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityEntry {
    pub task_id: &'static str,
    pub number: &'static str,
    pub title: &'static str,
    pub minutes: u32,
}

/// A person of the team, with the task they hold and their day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub role: Role,
    pub presence: Presence,
    pub is_current_user: bool,
    pub task: Option<MemberTask>,
    pub estimate_minutes: u32,
    pub activity: Vec<ActivityEntry>,
}

/// An invitation sent and not taken yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub id: String,
    pub email: String,
    pub role: Role,
    pub sent_label: &'static str,
}

pub const WORKSPACE_NAME: &str = "Mossline";

pub const TEAM_KEY: &str = "MOS";

pub const TEAM_NAME: &str = "Mossline Web";

pub const TODAY: &str = "2026-11-05";

pub const CURRENT_USER_ID: &str = "amara";

pub const WORKSPACES: &[Workspace] = &[Workspace {
    id: "mossline",
    name: WORKSPACE_NAME,
    member_count: 5,
}];

const WEB_TEAM: Entity = Entity {
    name: TEAM_NAME,
    color: "var(--info)",
};

pub const NAV_GROUPS: &[NavGroup] = &[
    NavGroup {
        id: "personal",
        label: None,
        team: None,
        items: &[
            NavItem {
                id: PageId::Inbox,
                label: "Inbox",
                icon: InboxIcon,
            },
            NavItem {
                id: PageId::MyTasks,
                label: "My tasks",
                icon: CircleCheckIcon,
            },
        ],
    },
    NavGroup {
        id: "team",
        label: None,
        team: Some(&WEB_TEAM),
        items: &[
            NavItem {
                id: PageId::Board,
                label: "Board",
                icon: Columns3Icon,
            },
            NavItem {
                id: PageId::Team,
                label: "Team",
                icon: UsersIcon,
            },
        ],
    },
];

/// A static, so the current user can be lent for the app's whole life.
pub static PEOPLE: [Person; 5] = [
    Person {
        id: "amara",
        name: "Amara Okafor",
        role: "Product designer",
    },
    Person {
        id: "leo",
        name: "Léo Martin",
        role: "Frontend engineer",
    },
    Person {
        id: "sana",
        name: "Sana Iqbal",
        role: "Backend engineer",
    },
    Person {
        id: "tomas",
        name: "Tomás Rivera",
        role: "Mobile engineer",
    },
    Person {
        id: "mei",
        name: "Mei Lin",
        role: "Product manager",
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

/// The icon of each status, React's `STATUS_ICONS`.
pub fn status_icon_of(id: StatusId) -> Icon {
    match id {
        StatusId::Backlog => CircleDashedIcon,
        StatusId::Todo => CircleIcon,
        StatusId::InProgress => EclipseIcon,
        StatusId::InReview => EyeIcon,
        StatusId::Done => CircleCheckIcon,
    }
}

pub const BOARD_ORDER: [StatusId; 5] = [
    StatusId::Backlog,
    StatusId::Todo,
    StatusId::InProgress,
    StatusId::InReview,
    StatusId::Done,
];

pub const PRIORITIES: [Priority; 5] = [
    Priority {
        id: PriorityId::Urgent,
        name: "Urgent",
        color: "var(--destructive)",
    },
    Priority {
        id: PriorityId::High,
        name: "High",
        color: "var(--warning)",
    },
    Priority {
        id: PriorityId::Medium,
        name: "Medium",
        color: "var(--info)",
    },
    Priority {
        id: PriorityId::Low,
        name: "Low",
        color: "var(--muted-foreground)",
    },
    Priority {
        id: PriorityId::None,
        name: "No priority",
        color: "var(--muted-foreground)",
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

fn created_by(task_number: u32, author_id: &'static str, at: &str) -> FeedItem {
    let id = format!("f-{task_number}-0");
    change(&id, author_id, at, ChangeKind::Created, "created the task")
}

fn paragraphs_of(paragraphs: &[&str]) -> Vec<String> {
    let owned = paragraphs.iter().map(|paragraph| paragraph.to_string());
    owned.collect()
}

/// The tasks the app starts with, React's `TASKS`.
pub fn first_tasks() -> Vec<Task> {
    vec![
        Task {
            id: "mos-148".to_string(),
            number: 148,
            title: "Booking calendar skips the first week on Safari".to_string(),
            kind: IssueTypeId::Bug,
            status: StatusId::InProgress,
            priority: PriorityId::Urgent,
            label_ids: vec!["frontend"],
            assignee_ids: vec!["leo"],
            due: Some("2026-11-06".to_string()),
            estimate_minutes: Some(480),
            size: Some(Size::M),
            tracked_by_id: Some("leo"),
            created_at: "2026-11-02T09:14:00".to_string(),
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
                created_by(148, "mei", "2026-11-02T09:14:00"),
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
                comment(
                    "f-148-8",
                    "sana",
                    "2026-11-05T10:58:00",
                    "Can you check the empty week on the mobile view?",
                ),
            ],
            worked: vec![WorkedTime { minutes: 145 }, WorkedTime { minutes: 55 }],
        },
        Task {
            id: "mos-152".to_string(),
            number: 152,
            title: "Offline drafts for field notes".to_string(),
            kind: IssueTypeId::Story,
            status: StatusId::InProgress,
            priority: PriorityId::High,
            label_ids: vec!["frontend", "mobile"],
            assignee_ids: vec!["tomas", "amara"],
            due: Some("2026-11-12".to_string()),
            estimate_minutes: Some(720),
            size: Some(Size::L),
            tracked_by_id: Some("tomas"),
            created_at: "2026-10-29T14:02:00".to_string(),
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
                created_by(152, "mei", "2026-10-29T14:02:00"),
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
                comment(
                    "f-152-4",
                    "leo",
                    "2026-11-05T10:24:00",
                    "Drafts now sync as soon as the tab is back online",
                ),
            ],
            worked: vec![WorkedTime { minutes: 380 }, WorkedTime { minutes: 150 }],
        },
        Task {
            id: "mos-139".to_string(),
            number: 139,
            title: "Rate limit the public share links".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::InReview,
            priority: PriorityId::High,
            label_ids: vec!["api"],
            assignee_ids: vec!["sana"],
            due: Some("2026-11-04".to_string()),
            estimate_minutes: Some(240),
            size: Some(Size::S),
            tracked_by_id: None,
            created_at: "2026-10-27T11:30:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Shared notes can be opened by anyone with the link. Limit each link to a fair number of opens per minute so a leaked link cannot be scraped.",
            ]),
            children: Vec::new(),
            feed: vec![
                created_by(139, "sana", "2026-10-27T11:30:00"),
                change(
                    "f-139-2",
                    "sana",
                    "2026-11-03T15:10:00",
                    ChangeKind::Status,
                    "moved it from In progress to In review",
                ),
            ],
            worked: vec![WorkedTime { minutes: 265 }],
        },
        Task {
            id: "mos-155".to_string(),
            number: 155,
            title: "Empty states for the plant library".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::InReview,
            priority: PriorityId::Medium,
            label_ids: vec!["design"],
            assignee_ids: vec!["amara"],
            due: Some("2026-11-09".to_string()),
            estimate_minutes: Some(180),
            size: Some(Size::S),
            tracked_by_id: Some("amara"),
            created_at: "2026-11-01T10:05:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "A library without plants, a search without results and a tag without notes each get one sentence on what is missing and the action that fills it.",
            ]),
            children: Vec::new(),
            feed: vec![
                created_by(155, "mei", "2026-11-01T10:05:00"),
                change(
                    "f-155-2",
                    "amara",
                    "2026-11-04T16:40:00",
                    ChangeKind::Status,
                    "moved it from In progress to In review",
                ),
            ],
            worked: vec![WorkedTime { minutes: 140 }],
        },
        Task {
            id: "mos-160".to_string(),
            number: 160,
            title: "Sync photo captions across devices".to_string(),
            kind: IssueTypeId::Story,
            status: StatusId::Todo,
            priority: PriorityId::Medium,
            label_ids: vec!["api", "mobile"],
            assignee_ids: vec!["sana", "tomas"],
            due: Some("2026-11-18".to_string()),
            estimate_minutes: Some(360),
            size: Some(Size::M),
            tracked_by_id: None,
            created_at: "2026-10-30T09:40:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "A caption edited on the phone shows on the web within a few seconds, and two edits made offline keep the order they were written in.",
            ]),
            children: vec![
                child(
                    165,
                    "Store captions with their edit time",
                    StatusId::Todo,
                    Some("sana"),
                ),
                child(
                    167,
                    "Merge offline edits by edit time",
                    StatusId::Todo,
                    Some("tomas"),
                ),
                child(
                    168,
                    "Show the caption sync state on the photo",
                    StatusId::Todo,
                    None,
                ),
            ],
            feed: vec![
                created_by(160, "tomas", "2026-10-30T09:40:00"),
                comment(
                    "f-160-2",
                    "tomas",
                    "2026-11-04T18:12:00",
                    "Captions written offline keep their order now",
                ),
            ],
            worked: Vec::new(),
        },
        Task {
            id: "mos-161".to_string(),
            number: 161,
            title: "Keyboard shortcuts sheet".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::Todo,
            priority: PriorityId::Low,
            label_ids: vec!["frontend", "accessibility"],
            assignee_ids: vec!["leo", "amara"],
            due: None,
            estimate_minutes: Some(120),
            size: Some(Size::S),
            tracked_by_id: None,
            created_at: "2026-11-02T15:20:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "One sheet that lists every shortcut of the notes editor, opened with the question mark key.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(161, "leo", "2026-11-02T15:20:00")],
            worked: Vec::new(),
        },
        Task {
            id: "mos-163".to_string(),
            number: 163,
            title: "Map tiles flicker when zooming out".to_string(),
            kind: IssueTypeId::Bug,
            status: StatusId::Todo,
            priority: PriorityId::High,
            label_ids: vec!["frontend", "performance"],
            assignee_ids: Vec::new(),
            due: Some("2026-11-10".to_string()),
            estimate_minutes: None,
            size: Some(Size::M),
            tracked_by_id: None,
            created_at: "2026-11-04T13:22:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Zooming out on the garden map shows grey squares for a moment before the tiles come back.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(163, "tomas", "2026-11-04T13:22:00")],
            worked: Vec::new(),
        },
        Task {
            id: "mos-164".to_string(),
            number: 164,
            title: "Copy for the weekly digest email".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::Todo,
            priority: PriorityId::Low,
            label_ids: vec!["design"],
            assignee_ids: vec!["amara"],
            due: Some("2026-11-20".to_string()),
            estimate_minutes: Some(60),
            size: Some(Size::S),
            tracked_by_id: None,
            created_at: "2026-11-03T14:30:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "The weekly digest lists the notes a person missed. It needs a subject line, one sentence of intro and the label of the button that opens the app.",
            ]),
            children: Vec::new(),
            feed: vec![
                created_by(164, "mei", "2026-11-03T14:30:00"),
                change(
                    "f-164-2",
                    "mei",
                    "2026-11-05T08:55:00",
                    ChangeKind::Assignee,
                    "assigned Amara Okafor",
                ),
            ],
            worked: Vec::new(),
        },
        Task {
            id: "mos-166".to_string(),
            number: 166,
            title: "Search across notes and tags".to_string(),
            kind: IssueTypeId::Epic,
            status: StatusId::Todo,
            priority: PriorityId::Medium,
            label_ids: vec!["api", "frontend", "performance"],
            assignee_ids: vec!["sana", "leo", "mei"],
            due: Some("2026-12-01".to_string()),
            estimate_minutes: None,
            size: Some(Size::Xl),
            tracked_by_id: None,
            created_at: "2026-10-26T10:00:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "One search field that finds notes by their text, their tags and the plants they mention, with results that arrive while typing.",
            ]),
            children: vec![
                child(
                    175,
                    "Index note text and tags",
                    StatusId::Done,
                    Some("sana"),
                ),
                child(
                    176,
                    "Search endpoint with paging",
                    StatusId::InProgress,
                    Some("sana"),
                ),
                child(
                    177,
                    "Search field with results while typing",
                    StatusId::Todo,
                    Some("leo"),
                ),
                child(
                    178,
                    "Highlight the matched words",
                    StatusId::Todo,
                    Some("leo"),
                ),
                child(
                    179,
                    "Empty state for a search without results",
                    StatusId::Backlog,
                    None,
                ),
                child(
                    180,
                    "Search plants mentioned in notes",
                    StatusId::Backlog,
                    Some("mei"),
                ),
            ],
            feed: vec![
                created_by(166, "mei", "2026-10-26T10:00:00"),
                change(
                    "f-166-2",
                    "mei",
                    "2026-11-04T11:15:00",
                    ChangeKind::Priority,
                    "set the priority to Medium",
                ),
            ],
            worked: vec![WorkedTime { minutes: 90 }, WorkedTime { minutes: 60 }],
        },
        Task {
            id: "mos-170".to_string(),
            number: 170,
            title: "Dark mode for the print view".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::Backlog,
            priority: PriorityId::None,
            label_ids: vec!["design"],
            assignee_ids: vec!["amara"],
            due: None,
            estimate_minutes: None,
            size: Some(Size::M),
            tracked_by_id: None,
            created_at: "2026-10-28T12:00:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Printing a note from dark mode keeps a white page and black text, whatever the theme on screen.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(170, "amara", "2026-10-28T12:00:00")],
            worked: Vec::new(),
        },
        Task {
            id: "mos-171".to_string(),
            number: 171,
            title: "Import notes from a CSV file".to_string(),
            kind: IssueTypeId::Story,
            status: StatusId::Backlog,
            priority: PriorityId::Low,
            label_ids: vec!["api"],
            assignee_ids: Vec::new(),
            due: None,
            estimate_minutes: None,
            size: Some(Size::M),
            tracked_by_id: None,
            created_at: "2026-10-29T16:45:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "A gardener moving from a spreadsheet picks a CSV file, matches its columns to note fields and sees the notes before they are created.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(171, "sana", "2026-10-29T16:45:00")],
            worked: Vec::new(),
        },
        Task {
            id: "mos-172".to_string(),
            number: 172,
            title: "Shorter cold start on the mobile app".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::Backlog,
            priority: PriorityId::Medium,
            label_ids: vec!["mobile", "performance"],
            assignee_ids: vec!["tomas"],
            due: None,
            estimate_minutes: Some(480),
            size: Some(Size::L),
            tracked_by_id: None,
            created_at: "2026-10-30T08:20:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Load the notes list before the map and the photo cache, so the first screen appears before anything else is ready.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(172, "tomas", "2026-10-30T08:20:00")],
            worked: Vec::new(),
        },
        Task {
            id: "mos-174".to_string(),
            number: 174,
            title: "Screen reader names for the map controls".to_string(),
            kind: IssueTypeId::Bug,
            status: StatusId::Backlog,
            priority: PriorityId::High,
            label_ids: vec!["accessibility"],
            assignee_ids: vec!["amara"],
            due: None,
            estimate_minutes: Some(90),
            size: Some(Size::S),
            tracked_by_id: None,
            created_at: "2026-11-03T09:10:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "The zoom and layer buttons of the garden map are read as “button” with no name.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(174, "leo", "2026-11-03T09:10:00")],
            worked: Vec::new(),
        },
        Task {
            id: "mos-120".to_string(),
            number: 120,
            title: "Onboarding checklist".to_string(),
            kind: IssueTypeId::Story,
            status: StatusId::Done,
            priority: PriorityId::Medium,
            label_ids: vec!["design", "frontend"],
            assignee_ids: vec!["amara", "leo"],
            due: Some("2026-10-30".to_string()),
            estimate_minutes: Some(600),
            size: Some(Size::L),
            tracked_by_id: None,
            created_at: "2026-10-12T10:00:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Four steps for a new gardener: add a first plant, write a first note, take a photo and invite someone.",
            ]),
            children: vec![
                child(
                    121,
                    "Checklist card on the home screen",
                    StatusId::Done,
                    Some("amara"),
                ),
                child(
                    122,
                    "Mark a step done when it happens",
                    StatusId::Done,
                    Some("leo"),
                ),
                child(
                    123,
                    "Hide the checklist once it is complete",
                    StatusId::Done,
                    Some("leo"),
                ),
                child(125, "Copy for each step", StatusId::Done, Some("amara")),
            ],
            feed: vec![
                created_by(120, "mei", "2026-10-12T10:00:00"),
                change(
                    "f-120-2",
                    "leo",
                    "2026-10-30T17:20:00",
                    ChangeKind::Status,
                    "moved it from In review to Done",
                ),
            ],
            worked: vec![WorkedTime { minutes: 420 }, WorkedTime { minutes: 300 }],
        },
        Task {
            id: "mos-124".to_string(),
            number: 124,
            title: "Crash when a photo has no capture date".to_string(),
            kind: IssueTypeId::Bug,
            status: StatusId::Done,
            priority: PriorityId::Urgent,
            label_ids: vec!["mobile"],
            assignee_ids: vec!["tomas"],
            due: Some("2026-10-28".to_string()),
            estimate_minutes: Some(120),
            size: Some(Size::S),
            tracked_by_id: None,
            created_at: "2026-10-26T08:30:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Photos saved by some messaging apps have no capture date, and the timeline crashed while sorting them.",
            ]),
            children: Vec::new(),
            feed: vec![
                created_by(124, "mei", "2026-10-26T08:30:00"),
                change(
                    "f-124-2",
                    "tomas",
                    "2026-10-28T15:00:00",
                    ChangeKind::Status,
                    "moved it from In review to Done",
                ),
            ],
            worked: vec![WorkedTime { minutes: 185 }],
        },
        Task {
            id: "mos-127".to_string(),
            number: 127,
            title: "Paginate the notes list".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::Done,
            priority: PriorityId::Medium,
            label_ids: vec!["api", "performance"],
            assignee_ids: vec!["sana"],
            due: Some("2026-11-02".to_string()),
            estimate_minutes: Some(240),
            size: Some(Size::M),
            tracked_by_id: None,
            created_at: "2026-10-20T11:00:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "The notes list loads fifty notes at a time and the next fifty as the list scrolls.",
            ]),
            children: Vec::new(),
            feed: vec![
                created_by(127, "sana", "2026-10-20T11:00:00"),
                change(
                    "f-127-2",
                    "leo",
                    "2026-11-02T16:30:00",
                    ChangeKind::Status,
                    "moved it from In review to Done",
                ),
            ],
            worked: vec![WorkedTime { minutes: 240 }],
        },
        Task {
            id: "mos-133".to_string(),
            number: 133,
            title: "Tag colours in the sidebar".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::Done,
            priority: PriorityId::Low,
            label_ids: vec!["design"],
            assignee_ids: vec!["amara"],
            due: None,
            estimate_minutes: Some(60),
            size: Some(Size::S),
            tracked_by_id: None,
            created_at: "2026-10-22T09:00:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Each tag in the sidebar shows the colour picked for it, so a tag reads the same in the list and on the note.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(133, "amara", "2026-10-22T09:00:00")],
            worked: vec![WorkedTime { minutes: 75 }],
        },
        Task {
            id: "mos-141".to_string(),
            number: 141,
            title: "Share sheet on Android".to_string(),
            kind: IssueTypeId::Task,
            status: StatusId::Done,
            priority: PriorityId::Medium,
            label_ids: vec!["mobile"],
            assignee_ids: vec!["tomas"],
            due: Some("2026-11-03".to_string()),
            estimate_minutes: Some(180),
            size: Some(Size::S),
            tracked_by_id: None,
            created_at: "2026-10-27T13:00:00".to_string(),
            parent: None,
            description: paragraphs_of(&[
                "Sharing a note on Android opens the system share sheet with the note text and its first photo.",
            ]),
            children: Vec::new(),
            feed: vec![created_by(141, "tomas", "2026-10-27T13:00:00")],
            worked: vec![WorkedTime { minutes: 150 }],
        },
    ]
}

pub const INBOX: [InboxItem; 6] = [
    InboxItem {
        id: "n-1",
        kind: NotificationKind::Mention,
        sender_id: "sana",
        task_number: 148,
        task_title: "Booking calendar skips the first week on Safari",
        task_type: IssueTypeId::Bug,
        event: "mentioned you",
        excerpt: Some("Can you check the empty week on the mobile view?"),
        age: "4m",
        is_unread: true,
    },
    InboxItem {
        id: "n-2",
        kind: NotificationKind::Comment,
        sender_id: "leo",
        task_number: 152,
        task_title: "Offline drafts for field notes",
        task_type: IssueTypeId::Story,
        event: "commented",
        excerpt: Some("Drafts now sync as soon as the tab is back online"),
        age: "38m",
        is_unread: true,
    },
    InboxItem {
        id: "n-3",
        kind: NotificationKind::Assigned,
        sender_id: "mei",
        task_number: 164,
        task_title: "Copy for the weekly digest email",
        task_type: IssueTypeId::Task,
        event: "assigned it to you",
        excerpt: None,
        age: "2h",
        is_unread: true,
    },
    InboxItem {
        id: "n-4",
        kind: NotificationKind::Comment,
        sender_id: "tomas",
        task_number: 160,
        task_title: "Sync photo captions across devices",
        task_type: IssueTypeId::Story,
        event: "commented",
        excerpt: Some("Captions written offline keep their order now"),
        age: "Yesterday",
        is_unread: false,
    },
    InboxItem {
        id: "n-5",
        kind: NotificationKind::Status,
        sender_id: "sana",
        task_number: 139,
        task_title: "Rate limit the public share links",
        task_type: IssueTypeId::Task,
        event: "moved it to In review",
        excerpt: None,
        age: "Tue",
        is_unread: false,
    },
    InboxItem {
        id: "n-6",
        kind: NotificationKind::Status,
        sender_id: "leo",
        task_number: 127,
        task_title: "Paginate the notes list",
        task_type: IssueTypeId::Task,
        event: "moved it to Done",
        excerpt: None,
        age: "Mon",
        is_unread: false,
    },
];

/// The label of a role, React's `ROLE_LABEL`.
pub fn role_label_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "Manager",
        Role::Member => "Member",
        Role::Viewer => "Viewer",
    }
}

/// The value a menu or a select carries for a role.
pub fn role_value_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "manager",
        Role::Member => "member",
        Role::Viewer => "viewer",
    }
}

/// The role a menu or a select value names, if any.
pub fn role_of(value: &str) -> Option<Role> {
    let roles = [Role::Manager, Role::Member, Role::Viewer];
    let mut matching = roles
        .into_iter()
        .filter(|role| role_value_of(*role) == value);
    matching.next()
}

const fn task_of(
    id: &'static str,
    number: &'static str,
    title: &'static str,
    issue_type: IssueTypeId,
    status: StatusId,
) -> MemberTask {
    MemberTask {
        id,
        number,
        title,
        issue_type,
        status,
    }
}

const fn entry_of(
    task_id: &'static str,
    number: &'static str,
    title: &'static str,
    minutes: u32,
) -> ActivityEntry {
    ActivityEntry {
        task_id,
        number,
        title,
        minutes,
    }
}

/// The members the team starts with, React's `MEMBERS`.
pub fn first_members() -> Vec<Member> {
    vec![
        Member {
            id: "amara",
            name: "Amara Okafor",
            title: "Product designer",
            role: Role::Manager,
            presence: Presence::Tracking,
            is_current_user: true,
            task: Some(task_of(
                "mos-155",
                "MOS-155",
                "Empty states for the plant library",
                IssueTypeId::Task,
                StatusId::InReview,
            )),
            estimate_minutes: 180,
            activity: vec![
                entry_of(
                    "mos-155",
                    "MOS-155",
                    "Empty states for the plant library",
                    40,
                ),
                entry_of("mos-152", "MOS-152", "Offline drafts for field notes", 35),
            ],
        },
        Member {
            id: "leo",
            name: "Léo Martin",
            title: "Frontend engineer",
            role: Role::Member,
            presence: Presence::Tracking,
            is_current_user: false,
            task: Some(task_of(
                "mos-148",
                "MOS-148",
                "Booking calendar skips the first week on Safari",
                IssueTypeId::Bug,
                StatusId::InProgress,
            )),
            estimate_minutes: 480,
            activity: vec![
                entry_of(
                    "mos-148",
                    "MOS-148",
                    "Booking calendar skips the first week on Safari",
                    95,
                ),
                entry_of("mos-166", "MOS-166", "Search across notes and tags", 20),
            ],
        },
        Member {
            id: "sana",
            name: "Sana Iqbal",
            title: "Backend engineer",
            role: Role::Member,
            presence: Presence::Online,
            is_current_user: false,
            task: Some(task_of(
                "mos-139",
                "MOS-139",
                "Rate limit the public share links",
                IssueTypeId::Task,
                StatusId::InReview,
            )),
            estimate_minutes: 240,
            activity: vec![
                entry_of(
                    "mos-139",
                    "MOS-139",
                    "Rate limit the public share links",
                    25,
                ),
                entry_of("mos-166", "MOS-166", "Search across notes and tags", 50),
            ],
        },
        Member {
            id: "tomas",
            name: "Tomás Rivera",
            title: "Mobile engineer",
            role: Role::Member,
            presence: Presence::Tracking,
            is_current_user: false,
            task: Some(task_of(
                "mos-152",
                "MOS-152",
                "Offline drafts for field notes",
                IssueTypeId::Story,
                StatusId::InProgress,
            )),
            estimate_minutes: 720,
            activity: vec![entry_of(
                "mos-152",
                "MOS-152",
                "Offline drafts for field notes",
                110,
            )],
        },
        Member {
            id: "mei",
            name: "Mei Lin",
            title: "Product manager",
            role: Role::Manager,
            presence: Presence::Away,
            is_current_user: false,
            task: Some(task_of(
                "mos-166",
                "MOS-166",
                "Search across notes and tags",
                IssueTypeId::Epic,
                StatusId::Todo,
            )),
            estimate_minutes: 0,
            activity: vec![entry_of(
                "mos-166",
                "MOS-166",
                "Search across notes and tags",
                30,
            )],
        },
    ]
}

pub const OPEN_TASKS: [MemberTask; 3] = [
    task_of(
        "mos-161",
        "MOS-161",
        "Keyboard shortcuts sheet",
        IssueTypeId::Task,
        StatusId::Todo,
    ),
    task_of(
        "mos-163",
        "MOS-163",
        "Map tiles flicker when zooming out",
        IssueTypeId::Bug,
        StatusId::Todo,
    ),
    task_of(
        "mos-174",
        "MOS-174",
        "Screen reader names for the map controls",
        IssueTypeId::Bug,
        StatusId::Backlog,
    ),
];

fn invitation_of(id: &str, email: &str, role: Role, sent_label: &'static str) -> Invitation {
    Invitation {
        id: id.to_string(),
        email: email.to_string(),
        role,
        sent_label,
    }
}

/// The invitations the team starts with, React's `INVITATIONS`.
pub fn first_invitations() -> Vec<Invitation> {
    vec![
        invitation_of(
            "invite-noor",
            "noor.haddad@mossline.example",
            Role::Member,
            "Sent 2 days ago",
        ),
        invitation_of(
            "invite-kofi",
            "kofi.mensah@mossline.example",
            Role::Viewer,
            "Sent this morning",
        ),
    ]
}
