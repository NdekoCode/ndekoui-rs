//! The team, its people, its figures and what they did lately.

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

/// The kind of an issue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueType {
    Task,
    Bug,
    Story,
}

/// The week the figures count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    This,
    Last,
}

/// An issue a member works on or touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberTask {
    pub key: &'static str,
    pub title: &'static str,
    pub issue_type: IssueType,
}

/// The minutes a member tracked in each week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Minutes {
    pub this: usize,
    pub last: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub role: Role,
    pub presence: Presence,
    pub task: Option<MemberTask>,
    pub minutes: Minutes,
}

/// What a member did to an issue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityKind {
    Closed,
    Commented,
    Moved,
    Created,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Activity {
    pub id: &'static str,
    pub member_id: &'static str,
    pub kind: ActivityKind,
    pub task: MemberTask,
    pub detail: Option<&'static str>,
    pub age: &'static str,
}

/// The figures of the team over one week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamFigures {
    pub open_tasks: usize,
    pub done_tasks: usize,
    pub tracked_minutes: usize,
}

pub struct Team {
    pub name: &'static str,
    pub color: &'static str,
    pub description: &'static str,
}

pub const WORKSPACE_NAME: &str = "Fernhall";

pub const TEAM: Team = Team {
    name: "Atlas Redesign",
    color: "var(--info)",
    description: "Redraws the booking flow and the onboarding for the spring release.",
};

pub fn period_label_of(period: Period) -> &'static str {
    match period {
        Period::This => "This week",
        Period::Last => "Last week",
    }
}

pub fn figures_of(period: Period) -> TeamFigures {
    match period {
        Period::This => TeamFigures {
            open_tasks: 14,
            done_tasks: 23,
            tracked_minutes: 7720,
        },
        Period::Last => TeamFigures {
            open_tasks: 19,
            done_tasks: 17,
            tracked_minutes: 9105,
        },
    }
}

pub const MEMBERS: &[Member] = &[
    Member {
        id: "amara",
        name: "Amara Okafor",
        title: "Product designer",
        role: Role::Manager,
        presence: Presence::Tracking,
        task: Some(MemberTask {
            key: "FRN-158",
            title: "Onboarding checklist on small screens",
            issue_type: IssueType::Story,
        }),
        minutes: Minutes {
            this: 1835,
            last: 2220,
        },
    },
    Member {
        id: "leo",
        name: "Léo Martin",
        title: "Frontend engineer",
        role: Role::Member,
        presence: Presence::Online,
        task: Some(MemberTask {
            key: "FRN-152",
            title: "Offline drafts for field notes",
            issue_type: IssueType::Story,
        }),
        minutes: Minutes {
            this: 2010,
            last: 2385,
        },
    },
    Member {
        id: "sana",
        name: "Sana Iqbal",
        title: "Backend engineer",
        role: Role::Member,
        presence: Presence::Tracking,
        task: Some(MemberTask {
            key: "FRN-148",
            title: "Booking calendar skips a week",
            issue_type: IssueType::Bug,
        }),
        minutes: Minutes {
            this: 1690,
            last: 2140,
        },
    },
    Member {
        id: "tomas",
        name: "Tomás Rivera",
        title: "QA engineer",
        role: Role::Member,
        presence: Presence::Away,
        task: None,
        minutes: Minutes {
            this: 1240,
            last: 1600,
        },
    },
    Member {
        id: "mei",
        name: "Mei Lin",
        title: "Content designer",
        role: Role::Viewer,
        presence: Presence::Offline,
        task: Some(MemberTask {
            key: "FRN-164",
            title: "Copy for the weekly digest",
            issue_type: IssueType::Task,
        }),
        minutes: Minutes {
            this: 945,
            last: 760,
        },
    },
];

pub const ACTIVITY: &[Activity] = &[
    Activity {
        id: "a1",
        member_id: "sana",
        kind: ActivityKind::Moved,
        task: MemberTask {
            key: "FRN-148",
            title: "Booking calendar skips a week",
            issue_type: IssueType::Bug,
        },
        detail: Some("to In progress"),
        age: "12m",
    },
    Activity {
        id: "a2",
        member_id: "leo",
        kind: ActivityKind::Commented,
        task: MemberTask {
            key: "FRN-152",
            title: "Offline drafts for field notes",
            issue_type: IssueType::Story,
        },
        detail: Some("Drafts now sync as soon as the tab is back online"),
        age: "40m",
    },
    Activity {
        id: "a3",
        member_id: "amara",
        kind: ActivityKind::Created,
        task: MemberTask {
            key: "FRN-173",
            title: "Empty state for a team without plans",
            issue_type: IssueType::Task,
        },
        detail: None,
        age: "1h",
    },
    Activity {
        id: "a4",
        member_id: "tomas",
        kind: ActivityKind::Closed,
        task: MemberTask {
            key: "FRN-127",
            title: "Paginate the notes list",
            issue_type: IssueType::Task,
        },
        detail: None,
        age: "3h",
    },
    Activity {
        id: "a5",
        member_id: "mei",
        kind: ActivityKind::Commented,
        task: MemberTask {
            key: "FRN-164",
            title: "Copy for the weekly digest",
            issue_type: IssueType::Task,
        },
        detail: Some("First draft is in the doc, the subject line still needs a pass"),
        age: "Yesterday",
    },
    Activity {
        id: "a6",
        member_id: "leo",
        kind: ActivityKind::Closed,
        task: MemberTask {
            key: "FRN-131",
            title: "Retry failed photo uploads",
            issue_type: IssueType::Bug,
        },
        detail: None,
        age: "Yesterday",
    },
    Activity {
        id: "a7",
        member_id: "amara",
        kind: ActivityKind::Moved,
        task: MemberTask {
            key: "FRN-158",
            title: "Onboarding checklist on small screens",
            issue_type: IssueType::Story,
        },
        detail: Some("to In review"),
        age: "Mon",
    },
];
