#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Tracking,
    Online,
    Away,
    Offline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueType {
    Task,
    Bug,
    Story,
    Epic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleName {
    Manager,
    Member,
    Viewer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberTask {
    pub id: &'static str,
    pub number: &'static str,
    pub title: &'static str,
    pub issue_type: IssueType,
    pub status: StatusId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityEntry {
    pub task_id: &'static str,
    pub number: &'static str,
    pub title: &'static str,
    pub minutes: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub role: RoleName,
    pub presence: Presence,
    pub is_current_user: bool,
    pub task: Option<MemberTask>,
    pub estimate_minutes: u32,
    pub activity: Vec<ActivityEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub id: String,
    pub email: String,
    pub role: RoleName,
    pub sent_label: &'static str,
}

pub const STATUS_ORDER: [StatusId; 5] = [
    StatusId::Backlog,
    StatusId::Todo,
    StatusId::InProgress,
    StatusId::InReview,
    StatusId::Done,
];

pub const TEAM_NAME: &str = "Product";

pub fn role_label_of(role: RoleName) -> &'static str {
    match role {
        RoleName::Manager => "Manager",
        RoleName::Member => "Member",
        RoleName::Viewer => "Viewer",
    }
}

pub fn role_value_of(role: RoleName) -> &'static str {
    match role {
        RoleName::Manager => "manager",
        RoleName::Member => "member",
        RoleName::Viewer => "viewer",
    }
}

pub fn role_of(value: &str) -> Option<RoleName> {
    let roles = [RoleName::Manager, RoleName::Member, RoleName::Viewer];
    let mut matching = roles
        .into_iter()
        .filter(|role| role_value_of(*role) == value);
    matching.next()
}

const fn task_of(
    id: &'static str,
    number: &'static str,
    title: &'static str,
    issue_type: IssueType,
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

pub const OPEN_TASKS: [MemberTask; 3] = [
    task_of(
        "task-129",
        "LAT-129",
        "Test the invitation flow on a slow network",
        IssueType::Task,
        StatusId::Todo,
    ),
    task_of(
        "task-146",
        "LAT-146",
        "Timesheet export drops the last day of the month",
        IssueType::Bug,
        StatusId::Todo,
    ),
    task_of(
        "task-127",
        "LAT-127",
        "Write the copy for the invitation e-mail",
        IssueType::Task,
        StatusId::Backlog,
    ),
];

pub fn first_members() -> Vec<Member> {
    vec![
        Member {
            id: "amara",
            name: "Amara Okafor",
            title: "Product designer",
            role: RoleName::Manager,
            presence: Presence::Tracking,
            is_current_user: true,
            task: Some(task_of(
                "task-142",
                "LAT-142",
                "Redraw the onboarding checklist for small screens",
                IssueType::Story,
                StatusId::InProgress,
            )),
            estimate_minutes: 240,
            activity: vec![
                entry_of(
                    "task-142",
                    "LAT-142",
                    "Redraw the onboarding checklist for small screens",
                    135,
                ),
                entry_of(
                    "task-138",
                    "LAT-138",
                    "Review the empty states of the reports page",
                    50,
                ),
                entry_of(
                    "task-119",
                    "LAT-119",
                    "Audit the contrast of the status chips",
                    25,
                ),
            ],
        },
        Member {
            id: "lucas",
            name: "Lucas Moreau",
            title: "Engineering lead",
            role: RoleName::Manager,
            presence: Presence::Tracking,
            is_current_user: false,
            task: Some(task_of(
                "task-141",
                "LAT-141",
                "Paginate the invoices endpoint",
                IssueType::Task,
                StatusId::InProgress,
            )),
            estimate_minutes: 180,
            activity: vec![
                entry_of("task-141", "LAT-141", "Paginate the invoices endpoint", 95),
                entry_of(
                    "task-130",
                    "LAT-130",
                    "Review the pull requests of the week",
                    70,
                ),
            ],
        },
        Member {
            id: "priya",
            name: "Priya Raman",
            title: "Frontend engineer",
            role: RoleName::Member,
            presence: Presence::Online,
            is_current_user: false,
            task: Some(task_of(
                "task-136",
                "LAT-136",
                "Chart the hours of the week as day bars",
                IssueType::Story,
                StatusId::InReview,
            )),
            estimate_minutes: 300,
            activity: vec![
                entry_of(
                    "task-136",
                    "LAT-136",
                    "Chart the hours of the week as day bars",
                    210,
                ),
                entry_of(
                    "task-133",
                    "LAT-133",
                    "Fix the focus ring of the date picker",
                    40,
                ),
            ],
        },
        Member {
            id: "mateo",
            name: "Mateo Silva",
            title: "Backend engineer",
            role: RoleName::Member,
            presence: Presence::Away,
            is_current_user: false,
            task: Some(task_of(
                "task-144",
                "LAT-144",
                "Invoices total rounds to the wrong cent",
                IssueType::Bug,
                StatusId::Todo,
            )),
            estimate_minutes: 0,
            activity: vec![entry_of(
                "task-144",
                "LAT-144",
                "Invoices total rounds to the wrong cent",
                20,
            )],
        },
        Member {
            id: "hana",
            name: "Hana Kobayashi",
            title: "Product manager",
            role: RoleName::Member,
            presence: Presence::Tracking,
            is_current_user: false,
            task: Some(task_of(
                "task-120",
                "LAT-120",
                "Reports beta with two pilot customers",
                IssueType::Epic,
                StatusId::InProgress,
            )),
            estimate_minutes: 480,
            activity: vec![entry_of(
                "task-120",
                "LAT-120",
                "Reports beta with two pilot customers",
                160,
            )],
        },
        Member {
            id: "jonas",
            name: "Jonas Weber",
            title: "QA engineer",
            role: RoleName::Member,
            presence: Presence::Offline,
            is_current_user: false,
            task: None,
            estimate_minutes: 0,
            activity: Vec::new(),
        },
        Member {
            id: "zola",
            name: "Zola Mbeki",
            title: "Content designer",
            role: RoleName::Viewer,
            presence: Presence::Online,
            is_current_user: false,
            task: None,
            estimate_minutes: 0,
            activity: vec![entry_of(
                "task-127",
                "LAT-127",
                "Write the copy for the invitation e-mail",
                45,
            )],
        },
    ]
}

fn invitation_of(id: &str, email: &str, role: RoleName, sent_label: &'static str) -> Invitation {
    Invitation {
        id: id.to_string(),
        email: email.to_string(),
        role,
        sent_label,
    }
}

pub fn first_invitations() -> Vec<Invitation> {
    vec![
        invitation_of(
            "invite-noor",
            "noor.haddad@lattice.example",
            RoleName::Member,
            "Sent 2 days ago",
        ),
        invitation_of(
            "invite-kofi",
            "kofi.mensah@lattice.example",
            RoleName::Viewer,
            "Sent this morning",
        ),
    ]
}
