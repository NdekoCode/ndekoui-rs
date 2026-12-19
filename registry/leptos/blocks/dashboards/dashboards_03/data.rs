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

pub struct Project {
    pub name: &'static str,
    pub release: &'static str,
    pub people_count: usize,
    pub file_slug: &'static str,
}

pub const PROJECT: Project = Project {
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
