use std::borrow::Cow;
use std::collections::BTreeMap;

use ndekoui_dioxus::icons::{
    BellIcon, CircleCheckIcon, CircleDashedIcon, ClockIcon, FolderIcon, HashIcon, Icon, InboxIcon,
    LayersIcon, MonitorIcon, RefreshCwIcon, SettingsIcon, UserIcon, UsersIcon,
};

use super::settings_kit::{ChoiceOption, SelectOption};

/// A page of the app or of its settings.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Inbox,
    MyTasks,
    Projects,
    Members,
    TeamTasks,
    TeamCycles,
    TeamTimesheets,
    SettingsProfile,
    SettingsPreferences,
    SettingsNotifications,
    SettingsTeamGeneral,
    SettingsTeamMembers,
    SettingsStatuses,
    SettingsLabels,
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

#[derive(PartialEq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
}

/// A project; a draft made in the app gets its own id.
#[derive(Clone, PartialEq)]
pub struct Project {
    pub id: Cow<'static, str>,
    pub name: &'static str,
    pub lead_id: &'static str,
}

/// A task, known by its number: `LAT-142` is number 142.
#[derive(Clone, Copy, PartialEq)]
pub struct Task {
    pub number: u32,
    pub title: &'static str,
    pub project_id: &'static str,
    pub assignee_id: &'static str,
    pub due: &'static str,
    pub is_done: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Notification {
    pub id: &'static str,
    pub actor_id: &'static str,
    pub action: &'static str,
    pub subject: &'static str,
    pub time: &'static str,
    pub is_unread: bool,
}

#[derive(PartialEq)]
pub struct EmptyPage {
    pub title: &'static str,
    pub line: &'static str,
}

pub const WORKSPACES: &[Workspace] = &[
    Workspace {
        id: "lattice",
        name: "Lattice Studio",
        member_count: 6,
    },
    Workspace {
        id: "quarry",
        name: "Quarry Works",
        member_count: 21,
    },
    Workspace {
        id: "moonridge",
        name: "Moonridge",
        member_count: 1,
    },
];

pub const PRODUCT_TEAM: Entity = Entity {
    name: "Product",
    color: "var(--info)",
};

pub const CURRENT_USER_ID: &str = "amara";

pub const PEOPLE: &[Person] = &[
    Person {
        id: "amara",
        name: "Amara Okafor",
        role: "Product designer",
    },
    Person {
        id: "lucas",
        name: "Lucas Moreau",
        role: "Engineering lead",
    },
    Person {
        id: "priya",
        name: "Priya Raman",
        role: "Frontend engineer",
    },
    Person {
        id: "mateo",
        name: "Mateo Silva",
        role: "Backend engineer",
    },
    Person {
        id: "hana",
        name: "Hana Kobayashi",
        role: "Product manager",
    },
    Person {
        id: "jonas",
        name: "Jonas Weber",
        role: "QA engineer",
    },
];

pub const PROJECTS: &[Project] = &[
    Project {
        id: Cow::Borrowed("onboarding"),
        name: "Onboarding",
        lead_id: "hana",
    },
    Project {
        id: Cow::Borrowed("reports"),
        name: "Reports",
        lead_id: "lucas",
    },
    Project {
        id: Cow::Borrowed("billing"),
        name: "Billing",
        lead_id: "mateo",
    },
    Project {
        id: Cow::Borrowed("design-system"),
        name: "Design system",
        lead_id: "amara",
    },
];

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
        id: "workspace",
        label: Some("Workspace"),
        team: None,
        items: &[
            NavItem {
                id: PageId::Projects,
                label: "Projects",
                icon: FolderIcon,
            },
            NavItem {
                id: PageId::Members,
                label: "Members",
                icon: UsersIcon,
            },
        ],
    },
    NavGroup {
        id: "team",
        label: None,
        team: Some(&PRODUCT_TEAM),
        items: &[
            NavItem {
                id: PageId::TeamTasks,
                label: "Tasks",
                icon: LayersIcon,
            },
            NavItem {
                id: PageId::TeamCycles,
                label: "Cycles",
                icon: RefreshCwIcon,
            },
            NavItem {
                id: PageId::TeamTimesheets,
                label: "Timesheets",
                icon: ClockIcon,
            },
        ],
    },
];

pub const TASKS: &[Task] = &[
    Task {
        number: 142,
        title: "Redraw the onboarding checklist for small screens",
        project_id: "onboarding",
        assignee_id: "amara",
        due: "Today",
        is_done: false,
    },
    Task {
        number: 141,
        title: "Paginate the invoices endpoint",
        project_id: "billing",
        assignee_id: "mateo",
        due: "Today",
        is_done: false,
    },
    Task {
        number: 138,
        title: "Review the empty states of the reports page",
        project_id: "reports",
        assignee_id: "amara",
        due: "Tomorrow",
        is_done: false,
    },
    Task {
        number: 136,
        title: "Chart the hours of the week as day bars",
        project_id: "reports",
        assignee_id: "priya",
        due: "Thursday",
        is_done: false,
    },
    Task {
        number: 131,
        title: "Pick the icon set for the billing settings",
        project_id: "billing",
        assignee_id: "amara",
        due: "Friday",
        is_done: false,
    },
    Task {
        number: 129,
        title: "Test the invitation flow on a slow network",
        project_id: "onboarding",
        assignee_id: "jonas",
        due: "Friday",
        is_done: false,
    },
    Task {
        number: 127,
        title: "Write the copy for the invitation e-mail",
        project_id: "onboarding",
        assignee_id: "amara",
        due: "Next week",
        is_done: false,
    },
    Task {
        number: 119,
        title: "Audit the contrast of the status chips",
        project_id: "design-system",
        assignee_id: "amara",
        due: "Monday",
        is_done: true,
    },
    Task {
        number: 117,
        title: "Plan the reports beta with two customers",
        project_id: "reports",
        assignee_id: "hana",
        due: "Monday",
        is_done: true,
    },
];

pub const NOTIFICATIONS: &[Notification] = &[
    Notification {
        id: "note-1",
        actor_id: "lucas",
        action: "assigned you",
        subject: "LAT-142 Redraw the onboarding checklist",
        time: "12 min",
        is_unread: true,
    },
    Notification {
        id: "note-2",
        actor_id: "priya",
        action: "commented on",
        subject: "LAT-138 Review the empty states",
        time: "1 h",
        is_unread: true,
    },
    Notification {
        id: "note-3",
        actor_id: "jonas",
        action: "moved to In review",
        subject: "LAT-131 Pick the icon set",
        time: "3 h",
        is_unread: true,
    },
    Notification {
        id: "note-4",
        actor_id: "mateo",
        action: "mentioned you in",
        subject: "LAT-141 Paginate the invoices endpoint",
        time: "Yesterday",
        is_unread: false,
    },
];

const CYCLES_PAGE: EmptyPage = EmptyPage {
    title: "No cycle running",
    line: "A cycle is a time box of one or two weeks for the team’s tasks",
};

const TIMESHEETS_PAGE: EmptyPage = EmptyPage {
    title: "No time logged this week",
    line: "Hours the team logs on tasks appear here, day by day",
};

/// The empty state of a page that has nothing to list yet.
pub fn empty_page_of(page_id: PageId) -> Option<&'static EmptyPage> {
    match page_id {
        PageId::TeamCycles => Some(&CYCLES_PAGE),
        PageId::TeamTimesheets => Some(&TIMESHEETS_PAGE),
        _ => None,
    }
}

pub fn person_of(person_id: &str) -> &'static Person {
    let found = PEOPLE.iter().find(|candidate| candidate.id == person_id);
    if let Some(person) = found {
        return person;
    }
    &PEOPLE[0]
}

pub fn project_of(project_id: &str) -> &'static Project {
    let found = PROJECTS.iter().find(|candidate| candidate.id == project_id);
    if let Some(project) = found {
        return project;
    }
    &PROJECTS[0]
}

/// What a task shows as its number, such as `LAT-142`.
pub fn number_label_of(task: &Task) -> String {
    format!("LAT-{}", task.number)
}

/// A value of a task property, such as a status or a label; one added in the app gets its own
/// id and name.
#[derive(Clone, PartialEq)]
pub struct PropertyValue {
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub color: &'static str,
    pub task_count: usize,
}

pub const SETTINGS_GROUPS: &[NavGroup] = &[
    NavGroup {
        id: "account",
        label: Some("Account"),
        team: None,
        items: &[
            NavItem {
                id: PageId::SettingsProfile,
                label: "Profile",
                icon: UserIcon,
            },
            NavItem {
                id: PageId::SettingsPreferences,
                label: "Preferences",
                icon: MonitorIcon,
            },
            NavItem {
                id: PageId::SettingsNotifications,
                label: "Notifications",
                icon: BellIcon,
            },
        ],
    },
    NavGroup {
        id: "team-settings",
        label: None,
        team: Some(&PRODUCT_TEAM),
        items: &[
            NavItem {
                id: PageId::SettingsTeamGeneral,
                label: "General",
                icon: SettingsIcon,
            },
            NavItem {
                id: PageId::SettingsTeamMembers,
                label: "Members",
                icon: UsersIcon,
            },
        ],
    },
    NavGroup {
        id: "task-properties",
        label: Some("Task properties"),
        team: None,
        items: &[
            NavItem {
                id: PageId::SettingsStatuses,
                label: "Statuses",
                icon: CircleDashedIcon,
            },
            NavItem {
                id: PageId::SettingsLabels,
                label: "Labels",
                icon: HashIcon,
            },
        ],
    },
];

pub const ROLE_OPTIONS: &[SelectOption] = &[
    SelectOption {
        value: "manager",
        label: "Manager",
    },
    SelectOption {
        value: "member",
        label: "Member",
    },
    SelectOption {
        value: "viewer",
        label: "Viewer",
    },
];

const INITIAL_ROLE_PAIRS: &[(&str, &str)] = &[
    ("amara", "manager"),
    ("lucas", "manager"),
    ("priya", "member"),
    ("mateo", "member"),
    ("hana", "member"),
    ("jonas", "viewer"),
];

/// Each person's role in the team, by person id.
pub fn initial_roles() -> BTreeMap<&'static str, &'static str> {
    let pairs = INITIAL_ROLE_PAIRS.iter().copied();
    pairs.collect()
}

pub const TIME_ZONES: &[SelectOption] = &[
    SelectOption {
        value: "Africa/Kinshasa",
        label: "Kinshasa (GMT+1)",
    },
    SelectOption {
        value: "Africa/Lagos",
        label: "Lagos (GMT+1)",
    },
    SelectOption {
        value: "Europe/Paris",
        label: "Paris (GMT+1)",
    },
    SelectOption {
        value: "Europe/London",
        label: "London (GMT+0)",
    },
    SelectOption {
        value: "America/New_York",
        label: "New York (GMT-5)",
    },
    SelectOption {
        value: "Asia/Tokyo",
        label: "Tokyo (GMT+9)",
    },
];

pub const WEEK_STARTS: &[SelectOption] = &[
    SelectOption {
        value: "monday",
        label: "Monday",
    },
    SelectOption {
        value: "sunday",
        label: "Sunday",
    },
];

pub const STATUSES: &[PropertyValue] = &[
    PropertyValue {
        id: Cow::Borrowed("backlog"),
        name: Cow::Borrowed("Backlog"),
        color: "var(--muted-foreground)",
        task_count: 1,
    },
    PropertyValue {
        id: Cow::Borrowed("todo"),
        name: Cow::Borrowed("Todo"),
        color: "var(--info)",
        task_count: 2,
    },
    PropertyValue {
        id: Cow::Borrowed("in-progress"),
        name: Cow::Borrowed("In progress"),
        color: "var(--warning)",
        task_count: 3,
    },
    PropertyValue {
        id: Cow::Borrowed("in-review"),
        name: Cow::Borrowed("In review"),
        color: "var(--primary)",
        task_count: 1,
    },
    PropertyValue {
        id: Cow::Borrowed("done"),
        name: Cow::Borrowed("Done"),
        color: "var(--success)",
        task_count: 2,
    },
];

pub const LABELS: &[PropertyValue] = &[
    PropertyValue {
        id: Cow::Borrowed("design"),
        name: Cow::Borrowed("Design"),
        color: "var(--primary)",
        task_count: 4,
    },
    PropertyValue {
        id: Cow::Borrowed("web"),
        name: Cow::Borrowed("Web"),
        color: "var(--info)",
        task_count: 5,
    },
    PropertyValue {
        id: Cow::Borrowed("mobile"),
        name: Cow::Borrowed("Mobile"),
        color: "var(--success)",
        task_count: 1,
    },
    PropertyValue {
        id: Cow::Borrowed("api"),
        name: Cow::Borrowed("API"),
        color: "var(--warning)",
        task_count: 2,
    },
    PropertyValue {
        id: Cow::Borrowed("research"),
        name: Cow::Borrowed("Research"),
        color: "var(--muted-foreground)",
        task_count: 1,
    },
];

pub const VISIBILITY_OPTIONS: &[ChoiceOption] = &[
    ChoiceOption {
        value: "public",
        label: "Public",
        line: "Everyone in Lattice Studio can find the team and join it",
    },
    ChoiceOption {
        value: "private",
        label: "Private",
        line: "Only the 6 members and the people they invite see the team and its tasks",
    },
];
