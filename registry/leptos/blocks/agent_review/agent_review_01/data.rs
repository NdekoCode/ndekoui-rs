use crate::components::lib::agent_run::SeriesSlot;

/// The task, laid out like an issue.
pub struct Issue {
    pub id: &'static str,
    pub title: &'static str,
    pub request: &'static str,
    pub branch: &'static str,
    pub pull_request: &'static str,
}

pub const ISSUE: Issue = Issue {
    id: "TAL-128",
    title: "Export invoices as CSV",
    request: "Finance exports invoices by hand every month. Add an Export button to the invoices table that downloads what the current filters show, with dates in ISO format and amounts in the invoice currency.",
    branch: "tal-128-csv-export",
    pull_request: "Add CSV export to the invoices table",
};

/// The agent the task is assigned to.
pub struct Coder {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const CODER: Coder = Coder {
    name: "Coder",
    series: SeriesSlot::Five,
};

pub const REVIEWER_NAME: &str = "Lena Brandt";

pub const PLAN_STEPS: [&str; 3] = [
    "Add an export endpoint that streams the filtered rows",
    "Add the Export button to the invoices table",
    "Cover dates and currencies with tests",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    Plan,
    Approved,
    Changes,
    Commit,
    PullRequest,
    CheckFailed,
    Merged,
    Branch,
    Restored,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    Coder,
    Reviewer,
}

/// An entry of the activity.
#[derive(PartialEq)]
pub struct Activity {
    pub id: &'static str,
    pub kind: ActivityKind,
    pub actor: Actor,
    pub text: &'static str,
    /// A commit hash, shown in mono before the text.
    pub hash: Option<&'static str>,
}

pub static ACTIVITY: [Activity; 11] = [
    Activity {
        id: "plan",
        kind: ActivityKind::Plan,
        actor: Actor::Coder,
        text: "proposed a plan",
        hash: None,
    },
    Activity {
        id: "approved",
        kind: ActivityKind::Approved,
        actor: Actor::Reviewer,
        text: "approved the plan",
        hash: None,
    },
    Activity {
        id: "changes",
        kind: ActivityKind::Changes,
        actor: Actor::Reviewer,
        text: "asked for changes to the plan. Coder waits for a new brief",
        hash: None,
    },
    Activity {
        id: "commit1",
        kind: ActivityKind::Commit,
        actor: Actor::Coder,
        text: "Add a streaming CSV endpoint",
        hash: Some("4f2a91c"),
    },
    Activity {
        id: "commit2",
        kind: ActivityKind::Commit,
        actor: Actor::Coder,
        text: "Add Export to the invoices table",
        hash: Some("b07d3e2"),
    },
    Activity {
        id: "pr",
        kind: ActivityKind::PullRequest,
        actor: Actor::Coder,
        text: "opened a pull request",
        hash: None,
    },
    Activity {
        id: "failed",
        kind: ActivityKind::CheckFailed,
        actor: Actor::Coder,
        text: "saw Unit tests fail on a date and is fixing it",
        hash: None,
    },
    Activity {
        id: "commit3",
        kind: ActivityKind::Commit,
        actor: Actor::Coder,
        text: "Make the date test independent of today",
        hash: Some("9c1e5aa"),
    },
    Activity {
        id: "merged",
        kind: ActivityKind::Merged,
        actor: Actor::Reviewer,
        text: "merged the pull request",
        hash: None,
    },
    Activity {
        id: "branch",
        kind: ActivityKind::Branch,
        actor: Actor::Coder,
        text: "deleted the branch",
        hash: None,
    },
    Activity {
        id: "restored",
        kind: ActivityKind::Restored,
        actor: Actor::Reviewer,
        text: "restored the branch",
        hash: None,
    },
];

/// The entry of the activity known by `id`: the plan's entry for an id the
/// list does not hold, which never happens.
pub fn activity_of(id: &str) -> &'static Activity {
    let found = ACTIVITY.iter().find(|activity| activity.id == id);
    let Some(activity) = found else {
        return &ACTIVITY[0];
    };
    activity
}

/// What the pull request changes.
pub struct DiffStats {
    pub additions: u32,
    pub deletions: u32,
    pub files: u32,
}

pub const DIFF_STATS: DiffStats = DiffStats {
    additions: 84,
    deletions: 12,
    files: 4,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckId {
    Lint,
    Build,
    Tests,
}

impl CheckId {
    /// Where the check sits among the task's checks.
    pub const fn slot(self) -> usize {
        match self {
            Self::Lint => 0,
            Self::Build => 1,
            Self::Tests => 2,
        }
    }
}

/// A check the pull request runs.
pub struct CheckInfo {
    pub id: CheckId,
    pub name: &'static str,
}

pub const CHECK_COUNT: usize = 3;

pub static CHECKS: [CheckInfo; CHECK_COUNT] = [
    CheckInfo {
        id: CheckId::Lint,
        name: "Lint",
    },
    CheckInfo {
        id: CheckId::Build,
        name: "Build",
    },
    CheckInfo {
        id: CheckId::Tests,
        name: "Unit tests",
    },
];
