use std::sync::LazyLock;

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

pub const TEAM_NAME: &str = "Product team";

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
