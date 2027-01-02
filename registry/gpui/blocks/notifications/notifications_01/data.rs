#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IssueTypeId {
    Task,
    Bug,
    Story,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NotificationKind {
    Mention,
    Comment,
    Assigned,
    Status,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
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

#[derive(Clone)]
pub struct AssignedTask {
    pub number: u32,
    pub title: &'static str,
    pub issue_type: IssueTypeId,
    pub status: &'static str,
}

pub const TEAM_KEY: &str = "MOS";

pub const WORKSPACE_NAME: &str = "Mossline";

pub const PEOPLE: [Person; 4] = [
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
        kind: NotificationKind::Status,
        sender_id: "sana",
        task_number: 139,
        task_title: "Rate limit the public share links",
        task_type: IssueTypeId::Task,
        event: "moved it to In review",
        excerpt: None,
        age: "5h",
        is_unread: false,
    },
    InboxItem {
        id: "n-5",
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

pub const ASSIGNED_TASKS: [AssignedTask; 3] = [
    AssignedTask {
        number: 155,
        title: "Empty states for the plant library",
        issue_type: IssueTypeId::Task,
        status: "In review",
    },
    AssignedTask {
        number: 152,
        title: "Offline drafts for field notes",
        issue_type: IssueTypeId::Story,
        status: "In progress",
    },
    AssignedTask {
        number: 164,
        title: "Copy for the weekly digest email",
        issue_type: IssueTypeId::Task,
        status: "Todo",
    },
];
