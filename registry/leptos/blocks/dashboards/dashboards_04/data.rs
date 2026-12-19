use super::cohort_model::Selection;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    Percent,
    Customers,
}

pub struct CohortSeed {
    pub id: &'static str,
    /// The Monday the cohort signed up.
    pub label: &'static str,
    pub size: u32,
}

pub struct Report {
    pub title: &'static str,
    pub workspace: &'static str,
}

pub struct DisplayModeOption {
    pub id: DisplayMode,
    /// What the tab carries as its value.
    pub value: &'static str,
    pub label: &'static str,
}

pub const REPORT: Report = Report {
    title: "Retention",
    workspace: "Tidepool Coffee subscriptions",
};

pub const WEEK_COUNT: usize = 8;

pub static DISPLAY_MODES: [DisplayModeOption; 2] = [
    DisplayModeOption {
        id: DisplayMode::Percent,
        value: "percent",
        label: "Percent",
    },
    DisplayModeOption {
        id: DisplayMode::Customers,
        value: "customers",
        label: "Customers",
    },
];

/// Share of a cohort still subscribed after each week, before each cohort's own drift.
pub const BASE_CURVE: [f64; WEEK_COUNT] = [1.0, 0.64, 0.53, 0.47, 0.43, 0.4, 0.38, 0.37];

pub static COHORTS: [CohortSeed; 8] = [
    CohortSeed {
        id: "sep-01",
        label: "Sep 1",
        size: 1180,
    },
    CohortSeed {
        id: "sep-08",
        label: "Sep 8",
        size: 1242,
    },
    CohortSeed {
        id: "sep-15",
        label: "Sep 15",
        size: 1096,
    },
    CohortSeed {
        id: "sep-22",
        label: "Sep 22",
        size: 1320,
    },
    CohortSeed {
        id: "sep-29",
        label: "Sep 29",
        size: 1275,
    },
    CohortSeed {
        id: "oct-06",
        label: "Oct 6",
        size: 1408,
    },
    CohortSeed {
        id: "oct-13",
        label: "Oct 13",
        size: 1361,
    },
    CohortSeed {
        id: "oct-20",
        label: "Oct 20",
        size: 1452,
    },
];

pub const INITIAL_SELECTION: Selection = Selection {
    cohort_index: 2,
    week: 3,
};
