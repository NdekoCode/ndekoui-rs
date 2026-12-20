/// The kinds of issue a task can be.
#[derive(Clone, Copy, PartialEq)]
pub enum IssueType {
    Task,
    Bug,
    Story,
}

/// Where a task stands.
#[derive(Clone, Copy, PartialEq)]
pub enum StatusId {
    Todo,
    InProgress,
    InReview,
    Done,
}

/// What happened on a task, with what the notification tells about it.
#[derive(Clone, Copy, PartialEq)]
pub enum NotificationKind {
    Mention {
        quote: &'static str,
    },
    Comment {
        quote: &'static str,
    },
    Assigned {
        due: &'static str,
        estimate: &'static str,
        status: StatusId,
    },
    Status {
        from: StatusId,
        to: StatusId,
    },
}

/// The day a notification came in, as the list groups them.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayGroup {
    Today,
    Yesterday,
    Earlier,
}

/// The notifications the list shows.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum InboxFilter {
    All,
    Unread,
    Mentions,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Person {
    pub name: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
pub struct TaskRef {
    pub key: &'static str,
    pub title: &'static str,
    pub issue_type: IssueType,
    pub project: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
pub struct InboxItem {
    pub id: &'static str,
    pub kind: NotificationKind,
    pub sender: Person,
    pub task: TaskRef,
    pub day: DayGroup,
    pub time: &'static str,
    pub is_unread: bool,
}

pub const WORKSPACE_NAME: &str = "Fernhall";

pub const YOU: Person = Person {
    name: "Amara Okafor",
};

const LEO: Person = Person {
    name: "Léo Martin"
};

const SANA: Person = Person { name: "Sana Iqbal" };

const TOMAS: Person = Person {
    name: "Tomás Rivera",
};

const MEI: Person = Person { name: "Mei Lin" };

const JONAS: Person = Person {
    name: "Jonas Weber",
};

pub const DAY_ORDER: [DayGroup; 3] = [DayGroup::Today, DayGroup::Yesterday, DayGroup::Earlier];

pub fn day_label_of(day: DayGroup) -> &'static str {
    match day {
        DayGroup::Today => "Today",
        DayGroup::Yesterday => "Yesterday",
        DayGroup::Earlier => "Earlier this week",
    }
}

pub const INBOX: &[InboxItem] = &[
    InboxItem {
        id: "n-148",
        kind: NotificationKind::Mention {
            quote: "Can you check the empty week on the phone layout? It only happens when the month starts on a Sunday.",
        },
        sender: SANA,
        task: TaskRef {
            key: "FRN-148",
            title: "Booking calendar skips a week",
            issue_type: IssueType::Bug,
            project: "Field App",
        },
        day: DayGroup::Today,
        time: "09:41",
        is_unread: true,
    },
    InboxItem {
        id: "n-152",
        kind: NotificationKind::Comment {
            quote: "Drafts now sync as soon as the tab is back online. When both sides changed, the last edit wins and the other one stays in the history.",
        },
        sender: LEO,
        task: TaskRef {
            key: "FRN-152",
            title: "Offline drafts for field notes",
            issue_type: IssueType::Story,
            project: "Field App",
        },
        day: DayGroup::Today,
        time: "09:05",
        is_unread: true,
    },
    InboxItem {
        id: "n-164",
        kind: NotificationKind::Assigned {
            due: "Friday",
            estimate: "3h",
            status: StatusId::Todo,
        },
        sender: MEI,
        task: TaskRef {
            key: "FRN-164",
            title: "Copy for the weekly digest",
            issue_type: IssueType::Task,
            project: "Growth",
        },
        day: DayGroup::Today,
        time: "08:30",
        is_unread: true,
    },
    InboxItem {
        id: "n-139",
        kind: NotificationKind::Status {
            from: StatusId::InProgress,
            to: StatusId::InReview,
        },
        sender: TOMAS,
        task: TaskRef {
            key: "FRN-139",
            title: "Rate limit the share links",
            issue_type: IssueType::Task,
            project: "Platform",
        },
        day: DayGroup::Yesterday,
        time: "17:20",
        is_unread: false,
    },
    InboxItem {
        id: "n-158",
        kind: NotificationKind::Comment {
            quote: "The last step wraps on a 375 px screen. Could the button go under the text there?",
        },
        sender: MEI,
        task: TaskRef {
            key: "FRN-158",
            title: "Onboarding checklist on small screens",
            issue_type: IssueType::Story,
            project: "Growth",
        },
        day: DayGroup::Yesterday,
        time: "11:02",
        is_unread: false,
    },
    InboxItem {
        id: "n-171",
        kind: NotificationKind::Mention {
            quote: "The CSV leaves out the project column. Is that on purpose?",
        },
        sender: JONAS,
        task: TaskRef {
            key: "FRN-171",
            title: "Weekly report export",
            issue_type: IssueType::Task,
            project: "Platform",
        },
        day: DayGroup::Earlier,
        time: "Mon",
        is_unread: false,
    },
    InboxItem {
        id: "n-127",
        kind: NotificationKind::Status {
            from: StatusId::InReview,
            to: StatusId::Done,
        },
        sender: SANA,
        task: TaskRef {
            key: "FRN-127",
            title: "Paginate the notes list",
            issue_type: IssueType::Task,
            project: "Field App",
        },
        day: DayGroup::Earlier,
        time: "Mon",
        is_unread: false,
    },
];
