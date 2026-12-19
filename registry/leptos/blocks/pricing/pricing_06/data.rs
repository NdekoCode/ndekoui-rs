#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlanId {
    Solo,
    Studio,
    Agency,
}

#[derive(PartialEq)]
pub struct Plan {
    pub id: PlanId,
    pub name: &'static str,
    pub price: i32,
    pub price_note: &'static str,
    pub action: &'static str,
    pub is_featured: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Cell {
    Check,
    Dash,
    Value(&'static str),
}

/// What each plan holds for a row, as React's `Record<PlanId, Cell>`.
#[derive(PartialEq)]
pub struct Cells {
    pub solo: Cell,
    pub studio: Cell,
    pub agency: Cell,
}

impl Cells {
    pub fn of(&self, plan: PlanId) -> Cell {
        match plan {
            PlanId::Solo => self.solo,
            PlanId::Studio => self.studio,
            PlanId::Agency => self.agency,
        }
    }
}

#[derive(PartialEq)]
pub struct Row {
    pub id: &'static str,
    pub feature: &'static str,
    pub cells: Cells,
}

#[derive(PartialEq)]
pub struct Group {
    #[allow(
        dead_code,
        reason = "React keys the groups with it, this flavour does not"
    )]
    pub id: &'static str,
    pub title: &'static str,
    pub rows: &'static [Row],
}

pub const PLANS: &[Plan] = &[
    Plan {
        id: PlanId::Solo,
        name: "Solo",
        price: 0,
        price_note: "for one person",
        action: "Start free",
        is_featured: false,
    },
    Plan {
        id: PlanId::Studio,
        name: "Studio",
        price: 14,
        price_note: "per seat a month",
        action: "Try Studio",
        is_featured: true,
    },
    Plan {
        id: PlanId::Agency,
        name: "Agency",
        price: 28,
        price_note: "per seat a month",
        action: "Contact sales",
        is_featured: false,
    },
];

pub const GROUPS: &[Group] = &[
    Group {
        id: "planning",
        title: "Planning",
        rows: &[
            Row {
                id: "projects",
                feature: "Projects",
                cells: Cells {
                    solo: Cell::Value("3"),
                    studio: Cell::Value("Unlimited"),
                    agency: Cell::Value("Unlimited"),
                },
            },
            Row {
                id: "views",
                feature: "Boards, lists and timelines",
                cells: Cells {
                    solo: Cell::Check,
                    studio: Cell::Check,
                    agency: Cell::Check,
                },
            },
            Row {
                id: "recurring",
                feature: "Recurring tasks",
                cells: Cells {
                    solo: Cell::Dash,
                    studio: Cell::Check,
                    agency: Cell::Check,
                },
            },
            Row {
                id: "templates",
                feature: "Project templates",
                cells: Cells {
                    solo: Cell::Value("5"),
                    studio: Cell::Value("Unlimited"),
                    agency: Cell::Value("Unlimited"),
                },
            },
        ],
    },
    Group {
        id: "basics",
        title: "Everyday basics",
        rows: &[
            Row {
                id: "mobile",
                feature: "Apps for iPhone and Android",
                cells: Cells {
                    solo: Cell::Check,
                    studio: Cell::Check,
                    agency: Cell::Check,
                },
            },
            Row {
                id: "calendar",
                feature: "Calendar sync",
                cells: Cells {
                    solo: Cell::Check,
                    studio: Cell::Check,
                    agency: Cell::Check,
                },
            },
            Row {
                id: "two-step",
                feature: "Two-step sign-in",
                cells: Cells {
                    solo: Cell::Check,
                    studio: Cell::Check,
                    agency: Cell::Check,
                },
            },
        ],
    },
    Group {
        id: "together",
        title: "Working together",
        rows: &[
            Row {
                id: "members",
                feature: "Members",
                cells: Cells {
                    solo: Cell::Value("1"),
                    studio: Cell::Value("Up to 50"),
                    agency: Cell::Value("Unlimited"),
                },
            },
            Row {
                id: "guests",
                feature: "Client guests",
                cells: Cells {
                    solo: Cell::Dash,
                    studio: Cell::Value("5 per project"),
                    agency: Cell::Value("Unlimited"),
                },
            },
            Row {
                id: "comments",
                feature: "Comments and mentions",
                cells: Cells {
                    solo: Cell::Check,
                    studio: Cell::Check,
                    agency: Cell::Check,
                },
            },
            Row {
                id: "approvals",
                feature: "Approvals with a sign-off trail",
                cells: Cells {
                    solo: Cell::Dash,
                    studio: Cell::Dash,
                    agency: Cell::Check,
                },
            },
        ],
    },
    Group {
        id: "files",
        title: "Files",
        rows: &[
            Row {
                id: "storage",
                feature: "Storage",
                cells: Cells {
                    solo: Cell::Value("2 GB"),
                    studio: Cell::Value("100 GB"),
                    agency: Cell::Value("1 TB"),
                },
            },
            Row {
                id: "versions",
                feature: "Version history",
                cells: Cells {
                    solo: Cell::Value("7 days"),
                    studio: Cell::Value("90 days"),
                    agency: Cell::Value("Forever"),
                },
            },
        ],
    },
    Group {
        id: "admin",
        title: "Admin and support",
        rows: &[
            Row {
                id: "sso",
                feature: "Single sign-on",
                cells: Cells {
                    solo: Cell::Dash,
                    studio: Cell::Dash,
                    agency: Cell::Check,
                },
            },
            Row {
                id: "audit",
                feature: "Audit log",
                cells: Cells {
                    solo: Cell::Dash,
                    studio: Cell::Dash,
                    agency: Cell::Check,
                },
            },
            Row {
                id: "support",
                feature: "Support",
                cells: Cells {
                    solo: Cell::Value("Help center"),
                    studio: Cell::Value("Email"),
                    agency: Cell::Value("A named contact"),
                },
            },
        ],
    },
];

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub footnote: &'static str,
}

pub const SECTION: Section = Section {
    title: "Compare every plan of Larchwork",
    description: "Plan projects with your studio and the clients you work for. Turn on Only differences to keep the rows where the plans part ways.",
    footnote: "Illustrative prices in US dollars for an example app, taxes added at checkout",
};
