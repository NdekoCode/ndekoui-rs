use ndekoui_dioxus::icons::{
    BotIcon, GaugeIcon, Icon, LayoutGridIcon, PlugIcon, RouteIcon, ShieldCheckIcon, UsersIcon,
};

use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Overview,
    Agents,
    Runs,
    Approvals,
    Connections,
    Usage,
    Members,
}

pub struct NavItem {
    pub id: PageId,
    pub label: &'static str,
    pub icon: Icon,
}

pub struct NavGroup {
    pub id: &'static str,
    pub label: Option<&'static str>,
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
pub struct Workspace {
    pub id: &'static str,
    pub name: &'static str,
    pub member_count: usize,
}

#[derive(PartialEq)]
pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
}

pub const WORKSPACES: &[Workspace] = &[
    Workspace {
        id: "kivuline",
        name: "Kivuline Roasters",
        member_count: 12,
    },
    Workspace {
        id: "lukala",
        name: "Lukala Freight",
        member_count: 34,
    },
    Workspace {
        id: "personal",
        name: "Personal",
        member_count: 1,
    },
];

pub const CURRENT_PERSON: Person = Person {
    name: "Nadine Kabongo",
    role: "Operations lead",
};

pub const NAV_GROUPS: &[NavGroup] = &[
    NavGroup {
        id: "work",
        label: None,
        items: &[
            NavItem {
                id: PageId::Overview,
                label: "Overview",
                icon: LayoutGridIcon,
            },
            NavItem {
                id: PageId::Agents,
                label: "Agents",
                icon: BotIcon,
            },
            NavItem {
                id: PageId::Runs,
                label: "Runs",
                icon: RouteIcon,
            },
            NavItem {
                id: PageId::Approvals,
                label: "Approvals",
                icon: ShieldCheckIcon,
            },
        ],
    },
    NavGroup {
        id: "workspace",
        label: Some("Workspace"),
        items: &[
            NavItem {
                id: PageId::Connections,
                label: "Connections",
                icon: PlugIcon,
            },
            NavItem {
                id: PageId::Usage,
                label: "Usage",
                icon: GaugeIcon,
            },
            NavItem {
                id: PageId::Members,
                label: "Members",
                icon: UsersIcon,
            },
        ],
    },
];

#[derive(Clone, Copy, PartialEq)]
pub struct EmptyPage {
    pub title: &'static str,
    pub line: &'static str,
}

/// The template draws the overview: every other page of the sidebar says
/// what belongs on it.
pub fn empty_page_of(page_id: PageId) -> Option<EmptyPage> {
    let page = match page_id {
        PageId::Overview => return None,
        PageId::Agents => EmptyPage {
            title: "Every agent, with its tools",
            line: "A list of the agents of this workspace, the tools each one can reach and its last run, goes on this page.",
        },
        PageId::Runs => EmptyPage {
            title: "Every run, newest first",
            line: "The full history of runs, with the plan and the calls of each one, goes on this page.",
        },
        PageId::Approvals => EmptyPage {
            title: "Every request, answered or not",
            line: "Requests that wait and the ones already answered, with who answered, go on this page.",
        },
        PageId::Connections => EmptyPage {
            title: "Tools your agents can reach",
            line: "The accounts connected to this workspace and what each agent may do with them go on this page.",
        },
        PageId::Usage => EmptyPage {
            title: "Spend, by agent and by day",
            line: "The month in detail, with the budget and the agents that use it, goes on this page.",
        },
        PageId::Members => EmptyPage {
            title: "The people of this workspace",
            line: "Members, their roles and the requests each one answers go on this page.",
        },
    };
    Some(page)
}

/// The agents, in `AGENT_ORDER`: the index is the agent's place in
/// `AGENTS` and in a spend list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgentId {
    Reconciler,
    Writer,
    Researcher,
    Reviewer,
    Planner,
}

impl AgentId {
    pub const fn index(self) -> usize {
        self as usize
    }
}

pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const AGENT_COUNT: usize = 5;

pub const AGENTS: [Agent; AGENT_COUNT] = [
    Agent {
        name: "Reconciler",
        series: SeriesSlot::One,
    },
    Agent {
        name: "Writer",
        series: SeriesSlot::Two,
    },
    Agent {
        name: "Researcher",
        series: SeriesSlot::Three,
    },
    Agent {
        name: "Reviewer",
        series: SeriesSlot::Four,
    },
    Agent {
        name: "Planner",
        series: SeriesSlot::Five,
    },
];

pub const AGENT_ORDER: [AgentId; AGENT_COUNT] = [
    AgentId::Reconciler,
    AgentId::Writer,
    AgentId::Researcher,
    AgentId::Reviewer,
    AgentId::Planner,
];

pub fn agent_of(id: AgentId) -> &'static Agent {
    &AGENTS[id.index()]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Risk {
    Low,
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestId {
    Entries,
    Refund,
    Booking,
    Digest,
}

impl RequestId {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Entries => "entries",
            Self::Refund => "refund",
            Self::Booking => "booking",
            Self::Digest => "digest",
        }
    }
}

#[derive(PartialEq)]
pub struct RequestSeed {
    pub id: RequestId,
    pub agent_id: AgentId,
    pub title: &'static str,
    pub detail: &'static str,
    pub risk: Risk,
    pub waiting: &'static str,
}

/// Invented requests and amounts. The figures are illustrative.
const ENTRIES: RequestSeed = RequestSeed {
    id: RequestId::Entries,
    agent_id: AgentId::Reconciler,
    title: "Post 14 journal entries",
    detail: "March green coffee purchases, matched to 14 supplier invoices",
    risk: Risk::Medium,
    waiting: "Waiting for 6 min",
};

const REFUND: RequestSeed = RequestSeed {
    id: RequestId::Refund,
    agent_id: AgentId::Reviewer,
    title: "Refund $240 to Grace Ilunga",
    detail: "A wholesale order that arrived a week late, over the $150 limit",
    risk: Risk::High,
    waiting: "Waiting for 14 min",
};

const BOOKING: RequestSeed = RequestSeed {
    id: RequestId::Booking,
    agent_id: AgentId::Planner,
    title: "Book the Friday freight slot",
    detail: "8 pallets from Lubumbashi to Kinshasa, $420 deposit",
    risk: Risk::Medium,
    waiting: "Waiting for 22 min",
};

const DIGEST_REQUEST: RequestSeed = RequestSeed {
    id: RequestId::Digest,
    agent_id: AgentId::Writer,
    title: "Send the supplier digest to 12 people",
    detail: "The draft is ready and goes out from your address",
    risk: Risk::Low,
    waiting: "Just arrived",
};

pub fn request_of(id: RequestId) -> &'static RequestSeed {
    match id {
        RequestId::Entries => &ENTRIES,
        RequestId::Refund => &REFUND,
        RequestId::Booking => &BOOKING,
        RequestId::Digest => &DIGEST_REQUEST,
    }
}

pub const INITIAL_PENDING: [RequestId; 3] =
    [RequestId::Entries, RequestId::Refund, RequestId::Booking];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RunId {
    Digest,
    Posting,
    Bank,
    Vendors,
    Forecast,
    Count,
}

impl RunId {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Digest => "digest",
            Self::Posting => "posting",
            Self::Bank => "bank",
            Self::Vendors => "vendors",
            Self::Forecast => "forecast",
            Self::Count => "count",
        }
    }
}

pub struct RunSeed {
    pub id: RunId,
    pub agent_id: AgentId,
    pub running_text: &'static str,
    pub done_text: &'static str,
    pub running_detail: &'static str,
    pub done_detail: &'static str,
    pub hours_saved: f64,
    pub cost_usd: f64,
    /// The run starts only if this request was allowed.
    pub after_approval: Option<RequestId>,
}

const DIGEST_RUN: RunSeed = RunSeed {
    id: RunId::Digest,
    agent_id: AgentId::Writer,
    running_text: "Writer is drafting the supplier digest",
    done_text: "Writer finished the supplier digest",
    running_detail: "Started 3 min ago",
    done_detail: "Took 4 min, $0.38",
    hours_saved: 0.6,
    cost_usd: 0.38,
    after_approval: None,
};

const POSTING_RUN: RunSeed = RunSeed {
    id: RunId::Posting,
    agent_id: AgentId::Reconciler,
    running_text: "Reconciler is posting the journal entries",
    done_text: "Reconciler posted 14 journal entries",
    running_detail: "Started just now",
    done_detail: "Took 1 min, $1.12",
    hours_saved: 1.2,
    cost_usd: 1.12,
    after_approval: Some(RequestId::Entries),
};

const BANK_RUN: RunSeed = RunSeed {
    id: RunId::Bank,
    agent_id: AgentId::Reconciler,
    running_text: "Reconciler is matching the bank lines",
    done_text: "Reconciler matched 398 of 412 bank lines",
    running_detail: "Started 20 min ago",
    done_detail: "26 min ago, 14 lines left for you",
    hours_saved: 0.0,
    cost_usd: 0.0,
    after_approval: None,
};

const VENDORS_RUN: RunSeed = RunSeed {
    id: RunId::Vendors,
    agent_id: AgentId::Researcher,
    running_text: "Researcher is checking the new suppliers",
    done_text: "Researcher checked 6 new suppliers against the vendor list",
    running_detail: "Started 50 min ago",
    done_detail: "1 h ago, none flagged",
    hours_saved: 0.0,
    cost_usd: 0.0,
    after_approval: None,
};

const FORECAST_RUN: RunSeed = RunSeed {
    id: RunId::Forecast,
    agent_id: AgentId::Reviewer,
    running_text: "Reviewer is reading the cash forecast",
    done_text: "Reviewer finished the cash forecast review",
    running_detail: "Started 2 h ago",
    done_detail: "2 h ago, 3 comments",
    hours_saved: 0.0,
    cost_usd: 0.0,
    after_approval: None,
};

const COUNT_RUN: RunSeed = RunSeed {
    id: RunId::Count,
    agent_id: AgentId::Planner,
    running_text: "Planner is scheduling the stock count",
    done_text: "Planner scheduled the stock count for Friday",
    running_detail: "Started 3 h ago",
    done_detail: "3 h ago, 4 people notified",
    hours_saved: 0.0,
    cost_usd: 0.0,
    after_approval: None,
};

pub fn run_of(id: RunId) -> &'static RunSeed {
    match id {
        RunId::Digest => &DIGEST_RUN,
        RunId::Posting => &POSTING_RUN,
        RunId::Bank => &BANK_RUN,
        RunId::Vendors => &VENDORS_RUN,
        RunId::Forecast => &FORECAST_RUN,
        RunId::Count => &COUNT_RUN,
    }
}

pub const INITIAL_RUNS: [RunId; 5] = [
    RunId::Digest,
    RunId::Bank,
    RunId::Vendors,
    RunId::Forecast,
    RunId::Count,
];

pub struct BaseFigures {
    pub runs_today: u32,
    pub hours_saved: f64,
}

pub const BASE_FIGURES: BaseFigures = BaseFigures {
    runs_today: 42,
    hours_saved: 18.5,
};

pub const BUDGET_USD: f64 = 120.0;

pub const BUDGET_LABEL: &str = "$120";

/// What each agent spent this month, in `AGENT_ORDER`.
pub const BASE_SPEND: [f64; AGENT_COUNT] = [14.6, 9.8, 8.4, 3.9, 1.5];

pub struct Page {
    pub title: &'static str,
    pub meta: &'static str,
    pub note: &'static str,
}

pub const PAGE: Page = Page {
    title: "Overview",
    meta: "This week",
    note: "Illustrative figures",
};

pub struct FigureLabels {
    pub runs: &'static str,
    pub waiting: &'static str,
    pub hours: &'static str,
    pub spend: &'static str,
}

pub const FIGURE_LABELS: FigureLabels = FigureLabels {
    runs: "Runs today",
    waiting: "Need you",
    hours: "Hours saved this week",
    spend: "Spend this month",
};
