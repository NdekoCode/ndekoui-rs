use std::sync::LazyLock;

use ndekoui_dioxus::icons::{ChartLineIcon, ClockIcon, GaugeIcon, Icon};

/// A page of the app.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Overview,
    WeeklyReport,
    ProjectHealth,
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

pub const WORKSPACES: &[Workspace] = &[Workspace {
    id: "tidewell",
    name: "Tidewell Studio",
    member_count: 14,
}];

const PRODUCT_TEAM: Entity = Entity {
    name: "Product team",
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

pub const NAV_GROUPS: &[NavGroup] = &[
    NavGroup {
        id: "workspace",
        label: Some("Workspace"),
        team: None,
        items: &[NavItem {
            id: PageId::Overview,
            label: "Overview",
            icon: ChartLineIcon,
        }],
    },
    NavGroup {
        id: "team",
        label: None,
        team: Some(&PRODUCT_TEAM),
        items: &[
            NavItem {
                id: PageId::WeeklyReport,
                label: "Weekly report",
                icon: ClockIcon,
            },
            NavItem {
                id: PageId::ProjectHealth,
                label: "Project health",
                icon: GaugeIcon,
            },
        ],
    },
];

pub fn person_of(person_id: &str) -> &'static Person {
    let mut people = PEOPLE.iter();
    let found = people.find(|candidate| candidate.id == person_id);
    found.unwrap_or(&PEOPLE[0])
}

/// The stretch of time the overview covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodId {
    Days,
    Weeks,
    Months,
}

impl PeriodId {
    /// The value of the period's tab.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Days => "days",
            Self::Weeks => "weeks",
            Self::Months => "months",
        }
    }
}

/// The figure the chart draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricId {
    Tracked,
    Closed,
    Billable,
    Review,
}

impl MetricId {
    /// The value of the figure's tab.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Tracked => "tracked",
            Self::Closed => "closed",
            Self::Billable => "billable",
            Self::Review => "review",
        }
    }
}

pub struct PeriodPoint {
    pub axis_label: &'static str,
    pub label: &'static str,
}

pub struct Period {
    pub id: PeriodId,
    pub switch_label: &'static str,
    pub label: &'static str,
    pub unit_plural: &'static str,
    pub per_unit: &'static str,
    pub file_slug: &'static str,
    pub points: &'static [PeriodPoint],
}

/// How the points of a period add up to the figure of the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aggregate {
    Sum,
    Average,
}

/// How the figure is compared with the previous period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Percent,
    Points,
    HoursLowerIsBetter,
}

#[derive(PartialEq)]
pub struct MetricDefinition {
    pub id: MetricId,
    pub label: &'static str,
    pub chart_title: &'static str,
    pub csv_heading: &'static str,
    pub aggregate: Aggregate,
    pub change: Change,
    pub suffix: &'static str,
}

pub struct MetricSeries {
    pub values: &'static [f64],
    pub previous_total: f64,
}

pub struct WorkspaceSummary {
    pub name: &'static str,
    pub people_count: usize,
}

pub const WORKSPACE: WorkspaceSummary = WorkspaceSummary {
    name: WORKSPACES[0].name,
    people_count: WORKSPACES[0].member_count,
};

pub static PERIODS: [Period; 3] = [
    Period {
        id: PeriodId::Days,
        switch_label: "Days",
        label: "Last 12 working days",
        unit_plural: "working days",
        per_unit: "per working day",
        file_slug: "last-12-working-days",
        points: &[
            PeriodPoint {
                axis_label: "20 Oct",
                label: "Tuesday 20 October",
            },
            PeriodPoint {
                axis_label: "21 Oct",
                label: "Wednesday 21 October",
            },
            PeriodPoint {
                axis_label: "22 Oct",
                label: "Thursday 22 October",
            },
            PeriodPoint {
                axis_label: "23 Oct",
                label: "Friday 23 October",
            },
            PeriodPoint {
                axis_label: "26 Oct",
                label: "Monday 26 October",
            },
            PeriodPoint {
                axis_label: "27 Oct",
                label: "Tuesday 27 October",
            },
            PeriodPoint {
                axis_label: "28 Oct",
                label: "Wednesday 28 October",
            },
            PeriodPoint {
                axis_label: "29 Oct",
                label: "Thursday 29 October",
            },
            PeriodPoint {
                axis_label: "30 Oct",
                label: "Friday 30 October",
            },
            PeriodPoint {
                axis_label: "2 Nov",
                label: "Monday 2 November",
            },
            PeriodPoint {
                axis_label: "3 Nov",
                label: "Tuesday 3 November",
            },
            PeriodPoint {
                axis_label: "4 Nov",
                label: "Wednesday 4 November",
            },
        ],
    },
    Period {
        id: PeriodId::Weeks,
        switch_label: "Weeks",
        label: "Last 12 weeks",
        unit_plural: "weeks",
        per_unit: "per week",
        file_slug: "last-12-weeks",
        points: &[
            PeriodPoint {
                axis_label: "W33",
                label: "Week 33, 10 to 16 August",
            },
            PeriodPoint {
                axis_label: "W34",
                label: "Week 34, 17 to 23 August",
            },
            PeriodPoint {
                axis_label: "W35",
                label: "Week 35, 24 to 30 August",
            },
            PeriodPoint {
                axis_label: "W36",
                label: "Week 36, 31 August to 6 September",
            },
            PeriodPoint {
                axis_label: "W37",
                label: "Week 37, 7 to 13 September",
            },
            PeriodPoint {
                axis_label: "W38",
                label: "Week 38, 14 to 20 September",
            },
            PeriodPoint {
                axis_label: "W39",
                label: "Week 39, 21 to 27 September",
            },
            PeriodPoint {
                axis_label: "W40",
                label: "Week 40, 28 September to 4 October",
            },
            PeriodPoint {
                axis_label: "W41",
                label: "Week 41, 5 to 11 October",
            },
            PeriodPoint {
                axis_label: "W42",
                label: "Week 42, 12 to 18 October",
            },
            PeriodPoint {
                axis_label: "W43",
                label: "Week 43, 19 to 25 October",
            },
            PeriodPoint {
                axis_label: "W44",
                label: "Week 44, 26 October to 1 November",
            },
        ],
    },
    Period {
        id: PeriodId::Months,
        switch_label: "Months",
        label: "Last 12 months",
        unit_plural: "months",
        per_unit: "per month",
        file_slug: "last-12-months",
        points: &[
            PeriodPoint {
                axis_label: "Nov",
                label: "November 2025",
            },
            PeriodPoint {
                axis_label: "Dec",
                label: "December 2025",
            },
            PeriodPoint {
                axis_label: "Jan",
                label: "January 2026",
            },
            PeriodPoint {
                axis_label: "Feb",
                label: "February 2026",
            },
            PeriodPoint {
                axis_label: "Mar",
                label: "March 2026",
            },
            PeriodPoint {
                axis_label: "Apr",
                label: "April 2026",
            },
            PeriodPoint {
                axis_label: "May",
                label: "May 2026",
            },
            PeriodPoint {
                axis_label: "Jun",
                label: "June 2026",
            },
            PeriodPoint {
                axis_label: "Jul",
                label: "July 2026",
            },
            PeriodPoint {
                axis_label: "Aug",
                label: "August 2026",
            },
            PeriodPoint {
                axis_label: "Sep",
                label: "September 2026",
            },
            PeriodPoint {
                axis_label: "Oct",
                label: "October 2026",
            },
        ],
    },
];

pub static METRICS: [MetricDefinition; 4] = [
    MetricDefinition {
        id: MetricId::Tracked,
        label: "Tracked time",
        chart_title: "Hours tracked",
        csv_heading: "Tracked time (hours)",
        aggregate: Aggregate::Sum,
        change: Change::Percent,
        suffix: "h",
    },
    MetricDefinition {
        id: MetricId::Closed,
        label: "Tasks closed",
        chart_title: "Tasks closed",
        csv_heading: "Tasks closed",
        aggregate: Aggregate::Sum,
        change: Change::Percent,
        suffix: "",
    },
    MetricDefinition {
        id: MetricId::Billable,
        label: "Billable share",
        chart_title: "Billable share of tracked time",
        csv_heading: "Billable share (%)",
        aggregate: Aggregate::Average,
        change: Change::Points,
        suffix: "%",
    },
    MetricDefinition {
        id: MetricId::Review,
        label: "Time in review",
        chart_title: "Average time in review",
        csv_heading: "Time in review (hours)",
        aggregate: Aggregate::Average,
        change: Change::HoursLowerIsBetter,
        suffix: "h",
    },
];

/// The values of one figure over one period, and its total over the period before.
pub fn series_of(period_id: PeriodId, metric_id: MetricId) -> MetricSeries {
    match (period_id, metric_id) {
        (PeriodId::Days, MetricId::Tracked) => MetricSeries {
            values: &[
                78.0, 84.0, 81.0, 69.0, 88.0, 91.0, 86.0, 72.0, 80.0, 93.0, 89.0, 85.0,
            ],
            previous_total: 948.0,
        },
        (PeriodId::Days, MetricId::Closed) => MetricSeries {
            values: &[
                14.0, 17.0, 12.0, 9.0, 19.0, 21.0, 16.0, 11.0, 15.0, 22.0, 18.0, 17.0,
            ],
            previous_total: 176.0,
        },
        (PeriodId::Days, MetricId::Billable) => MetricSeries {
            values: &[
                66.0, 71.0, 69.0, 64.0, 72.0, 74.0, 70.0, 65.0, 68.0, 75.0, 73.0, 71.0,
            ],
            previous_total: 67.0,
        },
        (PeriodId::Days, MetricId::Review) => MetricSeries {
            values: &[
                9.0, 7.0, 11.0, 14.0, 8.0, 6.0, 9.0, 12.0, 10.0, 7.0, 8.0, 9.0,
            ],
            previous_total: 11.0,
        },
        (PeriodId::Weeks, MetricId::Tracked) => MetricSeries {
            values: &[
                402.0, 418.0, 436.0, 391.0, 447.0, 452.0, 438.0, 429.0, 461.0, 455.0, 470.0, 444.0,
            ],
            previous_total: 5120.0,
        },
        (PeriodId::Weeks, MetricId::Closed) => MetricSeries {
            values: &[
                71.0, 78.0, 84.0, 66.0, 90.0, 88.0, 79.0, 83.0, 95.0, 87.0, 102.0, 91.0,
            ],
            previous_total: 1046.0,
        },
        (PeriodId::Weeks, MetricId::Billable) => MetricSeries {
            values: &[
                63.0, 65.0, 68.0, 61.0, 70.0, 69.0, 67.0, 66.0, 71.0, 70.0, 72.0, 69.0,
            ],
            previous_total: 66.0,
        },
        (PeriodId::Weeks, MetricId::Review) => MetricSeries {
            values: &[
                16.0, 14.0, 13.0, 18.0, 12.0, 11.0, 13.0, 12.0, 10.0, 11.0, 9.0, 10.0,
            ],
            previous_total: 15.0,
        },
        (PeriodId::Months, MetricId::Tracked) => MetricSeries {
            values: &[
                1710.0, 1520.0, 1880.0, 1840.0, 1795.0, 1905.0, 1870.0, 1610.0, 1490.0, 1930.0,
                1985.0, 2010.0,
            ],
            previous_total: 20180.0,
        },
        (PeriodId::Months, MetricId::Closed) => MetricSeries {
            values: &[
                312.0, 268.0, 344.0, 351.0, 330.0, 372.0, 365.0, 290.0, 274.0, 381.0, 398.0, 412.0,
            ],
            previous_total: 3720.0,
        },
        (PeriodId::Months, MetricId::Billable) => MetricSeries {
            values: &[
                61.0, 58.0, 64.0, 63.0, 62.0, 66.0, 65.0, 59.0, 57.0, 67.0, 68.0, 69.0,
            ],
            previous_total: 61.0,
        },
        (PeriodId::Months, MetricId::Review) => MetricSeries {
            values: &[
                22.0, 25.0, 19.0, 18.0, 17.0, 16.0, 15.0, 19.0, 21.0, 14.0, 12.0, 11.0,
            ],
            previous_total: 21.0,
        },
    }
}

/// A week the report covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeekId {
    W43,
    W44,
    W45,
}

impl WeekId {
    /// The value of the week's tab.
    pub const fn value(self) -> &'static str {
        match self {
            Self::W43 => "w43",
            Self::W44 => "w44",
            Self::W45 => "w45",
        }
    }
}

/// A member of the team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberId {
    Amara,
    Lucas,
    Priya,
    Mateo,
    Jonas,
}

impl MemberId {
    /// The value of the member's option, also written in the export's file name.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Amara => "amara",
            Self::Lucas => "lucas",
            Self::Priya => "priya",
            Self::Mateo => "mateo",
            Self::Jonas => "jonas",
        }
    }
}

/// A project the team tracks time on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProjectId {
    Harbor,
    Billing,
    Design,
    Support,
    Research,
    Hiring,
}

impl ProjectId {
    /// The project's id, shown when the project has no name.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Harbor => "harbor",
            Self::Billing => "billing",
            Self::Design => "design",
            Self::Support => "support",
            Self::Research => "research",
            Self::Hiring => "hiring",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekDay {
    pub name: &'static str,
    pub short: &'static str,
    pub date: u32,
    pub month: &'static str,
}

pub struct Week {
    pub id: WeekId,
    pub number: u32,
    pub range_label: &'static str,
    pub days: [WeekDay; 7],
    /// Index of today in `days`, or `None` when the week is over. Days after it are ahead.
    pub today_index: Option<usize>,
}

pub struct Member {
    pub id: MemberId,
    pub name: &'static str,
}

pub struct Project {
    pub id: ProjectId,
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectShare {
    pub project_id: ProjectId,
    pub share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MemberWeek {
    /// Minutes tracked from Monday to Sunday.
    pub days: [u32; 7],
    pub mix: &'static [ProjectShare],
}

pub const TEAM_NAME: &str = PRODUCT_TEAM.name;

struct DayName {
    name: &'static str,
    short: &'static str,
}

const DAY_NAMES: [DayName; 7] = [
    DayName {
        name: "Monday",
        short: "Mon",
    },
    DayName {
        name: "Tuesday",
        short: "Tue",
    },
    DayName {
        name: "Wednesday",
        short: "Wed",
    },
    DayName {
        name: "Thursday",
        short: "Thu",
    },
    DayName {
        name: "Friday",
        short: "Fri",
    },
    DayName {
        name: "Saturday",
        short: "Sat",
    },
    DayName {
        name: "Sunday",
        short: "Sun",
    },
];

fn week_day_of(month: &'static str, first_date: u32, index: usize) -> WeekDay {
    let day = &DAY_NAMES[index];
    let offset = index as u32;
    let date = first_date + offset;
    WeekDay {
        name: day.name,
        short: day.short,
        date,
        month,
    }
}

/// The seven days of a week that stays inside one month.
fn week_days(month: &'static str, first_date: u32) -> [WeekDay; 7] {
    std::array::from_fn(|index| week_day_of(month, first_date, index))
}

const fn day(name: &'static str, short: &'static str, date: u32, month: &'static str) -> WeekDay {
    WeekDay {
        name,
        short,
        date,
        month,
    }
}

fn weeks_of() -> [Week; 3] {
    [
        Week {
            id: WeekId::W43,
            number: 43,
            range_label: "19 to 25 October 2026",
            days: week_days("October", 19),
            today_index: None,
        },
        Week {
            id: WeekId::W44,
            number: 44,
            range_label: "26 October to 1 November 2026",
            days: [
                day("Monday", "Mon", 26, "October"),
                day("Tuesday", "Tue", 27, "October"),
                day("Wednesday", "Wed", 28, "October"),
                day("Thursday", "Thu", 29, "October"),
                day("Friday", "Fri", 30, "October"),
                day("Saturday", "Sat", 31, "October"),
                day("Sunday", "Sun", 1, "November"),
            ],
            today_index: None,
        },
        Week {
            id: WeekId::W45,
            number: 45,
            range_label: "2 to 8 November 2026",
            days: week_days("November", 2),
            today_index: Some(3),
        },
    ]
}

pub static WEEKS: LazyLock<[Week; 3]> = LazyLock::new(weeks_of);

pub static MEMBERS: [Member; 5] = [
    Member {
        id: MemberId::Amara,
        name: "Amara Okafor",
    },
    Member {
        id: MemberId::Lucas,
        name: "Lucas Moreau",
    },
    Member {
        id: MemberId::Priya,
        name: "Priya Raman",
    },
    Member {
        id: MemberId::Mateo,
        name: "Mateo Silva",
    },
    Member {
        id: MemberId::Jonas,
        name: "Jonas Weber",
    },
];

pub static PROJECTS: [Project; 6] = [
    Project {
        id: ProjectId::Harbor,
        name: "Harbor mobile app",
    },
    Project {
        id: ProjectId::Billing,
        name: "Billing revamp",
    },
    Project {
        id: ProjectId::Design,
        name: "Design system",
    },
    Project {
        id: ProjectId::Support,
        name: "Support rotation",
    },
    Project {
        id: ProjectId::Research,
        name: "Customer interviews",
    },
    Project {
        id: ProjectId::Hiring,
        name: "Hiring loop",
    },
];

/// The minutes and the project mix of one member in one week.
pub fn member_week_of(member_id: MemberId, week_id: WeekId) -> MemberWeek {
    match (member_id, week_id) {
        (MemberId::Amara, WeekId::W43) => MemberWeek {
            days: [450, 480, 420, 510, 390, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.45,
                },
                ProjectShare {
                    project_id: ProjectId::Design,
                    share: 0.35,
                },
                ProjectShare {
                    project_id: ProjectId::Research,
                    share: 0.2,
                },
            ],
        },
        (MemberId::Amara, WeekId::W44) => MemberWeek {
            days: [465, 500, 480, 455, 420, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.5,
                },
                ProjectShare {
                    project_id: ProjectId::Design,
                    share: 0.3,
                },
                ProjectShare {
                    project_id: ProjectId::Research,
                    share: 0.2,
                },
            ],
        },
        (MemberId::Amara, WeekId::W45) => MemberWeek {
            days: [470, 455, 490, 245, 0, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.55,
                },
                ProjectShare {
                    project_id: ProjectId::Design,
                    share: 0.3,
                },
                ProjectShare {
                    project_id: ProjectId::Hiring,
                    share: 0.15,
                },
            ],
        },
        (MemberId::Lucas, WeekId::W43) => MemberWeek {
            days: [480, 465, 500, 440, 360, 60, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.4,
                },
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.3,
                },
                ProjectShare {
                    project_id: ProjectId::Hiring,
                    share: 0.2,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.1,
                },
            ],
        },
        (MemberId::Lucas, WeekId::W44) => MemberWeek {
            days: [500, 470, 485, 510, 390, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.45,
                },
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.3,
                },
                ProjectShare {
                    project_id: ProjectId::Hiring,
                    share: 0.15,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.1,
                },
            ],
        },
        (MemberId::Lucas, WeekId::W45) => MemberWeek {
            days: [485, 500, 470, 260, 0, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.5,
                },
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.25,
                },
                ProjectShare {
                    project_id: ProjectId::Hiring,
                    share: 0.25,
                },
            ],
        },
        (MemberId::Priya, WeekId::W43) => MemberWeek {
            days: [420, 450, 435, 480, 405, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.6,
                },
                ProjectShare {
                    project_id: ProjectId::Design,
                    share: 0.4,
                },
            ],
        },
        (MemberId::Priya, WeekId::W44) => MemberWeek {
            days: [440, 470, 455, 0, 0, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.7,
                },
                ProjectShare {
                    project_id: ProjectId::Design,
                    share: 0.3,
                },
            ],
        },
        (MemberId::Priya, WeekId::W45) => MemberWeek {
            days: [450, 465, 480, 230, 0, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.65,
                },
                ProjectShare {
                    project_id: ProjectId::Design,
                    share: 0.25,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.1,
                },
            ],
        },
        (MemberId::Mateo, WeekId::W43) => MemberWeek {
            days: [390, 410, 0, 455, 430, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.7,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.3,
                },
            ],
        },
        (MemberId::Mateo, WeekId::W44) => MemberWeek {
            days: [420, 445, 430, 460, 410, 90, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.6,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.25,
                },
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.15,
                },
            ],
        },
        (MemberId::Mateo, WeekId::W45) => MemberWeek {
            days: [430, 410, 445, 215, 0, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.75,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.25,
                },
            ],
        },
        (MemberId::Jonas, WeekId::W43) => MemberWeek {
            days: [400, 420, 410, 380, 300, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.5,
                },
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.3,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.2,
                },
            ],
        },
        (MemberId::Jonas, WeekId::W44) => MemberWeek {
            days: [380, 410, 395, 420, 280, 0, 0],
            mix: &[
                ProjectShare {
                    project_id: ProjectId::Harbor,
                    share: 0.55,
                },
                ProjectShare {
                    project_id: ProjectId::Billing,
                    share: 0.35,
                },
                ProjectShare {
                    project_id: ProjectId::Support,
                    share: 0.1,
                },
            ],
        },
        (MemberId::Jonas, WeekId::W45) => MemberWeek {
            days: [0, 0, 0, 0, 0, 0, 0],
            mix: &[],
        },
    }
}

/// A sprint the report covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SprintId {
    S21,
    S22,
    S23,
}

impl SprintId {
    /// The value of the sprint's tab.
    pub const fn value(self) -> &'static str {
        match self {
            Self::S21 => "s21",
            Self::S22 => "s22",
            Self::S23 => "s23",
        }
    }
}

/// How a workstream is doing, as its lead reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    OnTrack,
    AtRisk,
    OffTrack,
}

/// How a health reads on screen: its label and the colour of its chip.
pub struct HealthMeta {
    pub label: &'static str,
    pub color: &'static str,
}

impl Health {
    pub const fn meta(self) -> HealthMeta {
        match self {
            Self::OnTrack => HealthMeta {
                label: "On track",
                color: "var(--success)",
            },
            Self::AtRisk => HealthMeta {
                label: "At risk",
                color: "var(--warning)",
            },
            Self::OffTrack => HealthMeta {
                label: "Off track",
                color: "var(--destructive)",
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadId {
    Amara,
    Lucas,
    Priya,
    Mateo,
    Hana,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Lead {
    pub id: LeadId,
    pub name: &'static str,
}

#[derive(Debug, PartialEq)]
pub struct WorkstreamFigures {
    pub workstream_id: &'static str,
    pub done: u32,
    /// Blocked tasks are counted inside `open`.
    pub open: u32,
    pub blocked: u32,
    pub health: Health,
}

pub struct Workstream {
    pub id: &'static str,
    pub name: &'static str,
    pub lead_id: LeadId,
}

#[derive(Debug, PartialEq)]
pub struct Sprint {
    pub id: SprintId,
    pub number: u32,
    pub range_label: &'static str,
    pub goal: &'static str,
    pub working_days: u32,
    /// Working days already behind the team. Equal to `working_days` once the sprint is over.
    pub days_elapsed: u32,
    pub workstreams: &'static [WorkstreamFigures],
}

pub struct ProjectSummary {
    pub name: &'static str,
    pub release: &'static str,
    pub people_count: usize,
    pub file_slug: &'static str,
}

pub const PROJECT: ProjectSummary = ProjectSummary {
    name: "Harbor mobile app",
    release: "Release 2.4",
    people_count: 6,
    file_slug: "harbor-mobile-app",
};

pub static LEADS: [Lead; 5] = [
    Lead {
        id: LeadId::Amara,
        name: "Amara Okafor",
    },
    Lead {
        id: LeadId::Lucas,
        name: "Lucas Moreau",
    },
    Lead {
        id: LeadId::Priya,
        name: "Priya Raman",
    },
    Lead {
        id: LeadId::Mateo,
        name: "Mateo Silva",
    },
    Lead {
        id: LeadId::Hana,
        name: "Hana Kobayashi",
    },
];

pub static WORKSTREAMS: [Workstream; 5] = [
    Workstream {
        id: "offline",
        name: "Offline drafts",
        lead_id: LeadId::Priya,
    },
    Workstream {
        id: "sync",
        name: "Sync engine",
        lead_id: LeadId::Mateo,
    },
    Workstream {
        id: "push",
        name: "Push notifications",
        lead_id: LeadId::Lucas,
    },
    Workstream {
        id: "a11y",
        name: "Accessibility pass",
        lead_id: LeadId::Amara,
    },
    Workstream {
        id: "release",
        name: "Release checklist",
        lead_id: LeadId::Hana,
    },
];

pub static SPRINTS: [Sprint; 3] = [
    Sprint {
        id: SprintId::S21,
        number: 21,
        range_label: "28 September to 9 October 2026",
        goal: "Offline drafts open without a connection",
        working_days: 10,
        days_elapsed: 10,
        workstreams: &[
            WorkstreamFigures {
                workstream_id: "offline",
                done: 8,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "sync",
                done: 6,
                open: 1,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "push",
                done: 4,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "a11y",
                done: 4,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "release",
                done: 3,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
        ],
    },
    Sprint {
        id: SprintId::S22,
        number: 22,
        range_label: "12 to 23 October 2026",
        goal: "Drafts sync back when the phone reconnects",
        working_days: 10,
        days_elapsed: 10,
        workstreams: &[
            WorkstreamFigures {
                workstream_id: "offline",
                done: 9,
                open: 1,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "sync",
                done: 5,
                open: 2,
                blocked: 1,
                health: Health::AtRisk,
            },
            WorkstreamFigures {
                workstream_id: "push",
                done: 6,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "a11y",
                done: 4,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "release",
                done: 3,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
        ],
    },
    Sprint {
        id: SprintId::S23,
        number: 23,
        range_label: "26 October to 6 November 2026",
        goal: "Offline drafts reach the beta group",
        working_days: 10,
        days_elapsed: 8,
        workstreams: &[
            WorkstreamFigures {
                workstream_id: "offline",
                done: 7,
                open: 2,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "sync",
                done: 4,
                open: 4,
                blocked: 2,
                health: Health::OffTrack,
            },
            WorkstreamFigures {
                workstream_id: "push",
                done: 5,
                open: 1,
                blocked: 0,
                health: Health::OnTrack,
            },
            WorkstreamFigures {
                workstream_id: "a11y",
                done: 3,
                open: 2,
                blocked: 1,
                health: Health::AtRisk,
            },
            WorkstreamFigures {
                workstream_id: "release",
                done: 3,
                open: 0,
                blocked: 0,
                health: Health::OnTrack,
            },
        ],
    },
];
