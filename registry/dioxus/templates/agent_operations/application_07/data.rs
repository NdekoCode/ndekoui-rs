use crate::components::lib::agent_run::{
    AgentStatus, ApprovalRequest, ApprovalScope, ApprovalStatus, PlanStep, RiskLevel, RunAgent,
    SeriesSlot, StepStatus,
};
use crate::components::lib::brand_logos::BrandSlug;

pub const BRAND_NAME: &str = "Sundermere";

pub const RUN_ID: &str = "SM-0412";

pub const RUN_TITLE: &str = "March close, three depots";

pub const RUN_NOTE: &str = "Kinshasa, Lubumbashi and Goma";

/// The money the run may spend. The figure is illustrative.
pub const BUDGET_USD: f64 = 1.0;

pub const ALERT_SHARE: f64 = 0.8;

/// The time axis of the waterfall: the demonstration run ends well inside
/// it.
pub const WINDOW_MS: f64 = 30_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentId {
    Coordinator,
    Collector,
    Matcher,
    Writer,
    Reviewer,
}

impl AgentId {
    /// The id the run knows the agent by.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Coordinator => "coordinator",
            Self::Collector => "collector",
            Self::Matcher => "matcher",
            Self::Writer => "writer",
            Self::Reviewer => "reviewer",
        }
    }
}

pub const AGENT_ORDER: [AgentId; 5] = [
    AgentId::Coordinator,
    AgentId::Collector,
    AgentId::Matcher,
    AgentId::Writer,
    AgentId::Reviewer,
];

pub const LEAD: AgentId = AgentId::Coordinator;

fn worker_of(id: AgentId, name: &str, series: SeriesSlot, role: &str, model: &str) -> RunAgent {
    RunAgent {
        id: id.value().to_string(),
        name: name.to_string(),
        series,
        status: AgentStatus::Idle,
        role: Some(role.to_string()),
        model: Some(model.to_string()),
        parent_id: Some(LEAD.value().to_string()),
        cost_usd: Some(0.0),
        ..RunAgent::default()
    }
}

pub fn agents() -> Vec<RunAgent> {
    let lead = RunAgent {
        id: LEAD.value().to_string(),
        name: "Coordinator".to_string(),
        series: SeriesSlot::One,
        status: AgentStatus::Idle,
        role: Some("Leads the run".to_string()),
        model: Some("Claude Opus".to_string()),
        cost_usd: Some(0.0),
        ..RunAgent::default()
    };
    vec![
        lead,
        worker_of(
            AgentId::Collector,
            "Collector",
            SeriesSlot::Two,
            "Reads the exports",
            "Claude Haiku",
        ),
        worker_of(
            AgentId::Matcher,
            "Matcher",
            SeriesSlot::Four,
            "Matches payments",
            "Claude Sonnet",
        ),
        worker_of(
            AgentId::Writer,
            "Writer",
            SeriesSlot::Three,
            "Drafts the note",
            "Claude Sonnet",
        ),
        worker_of(
            AgentId::Reviewer,
            "Reviewer",
            SeriesSlot::Five,
            "Checks the figures",
            "Claude Opus",
        ),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepId {
    Collect,
    Match,
    Draft,
    Review,
    Post,
}

impl StepId {
    /// The id the run knows the step by.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Collect => "collect",
            Self::Match => "match",
            Self::Draft => "draft",
            Self::Review => "review",
            Self::Post => "post",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanSeed {
    pub id: StepId,
    pub title: &'static str,
    pub owner_id: AgentId,
    /// How long a step usually takes: its part of the time strip fills
    /// over this long.
    pub expected_ms: f64,
}

pub static PLAN_SEEDS: [PlanSeed; 5] = [
    PlanSeed {
        id: StepId::Collect,
        title: "Collect the depot exports",
        owner_id: AgentId::Collector,
        expected_ms: 4000.0,
    },
    PlanSeed {
        id: StepId::Match,
        title: "Match payments to invoices",
        owner_id: AgentId::Matcher,
        expected_ms: 5000.0,
    },
    PlanSeed {
        id: StepId::Draft,
        title: "Draft the close note",
        owner_id: AgentId::Writer,
        expected_ms: 3600.0,
    },
    PlanSeed {
        id: StepId::Review,
        title: "Review the figures",
        owner_id: AgentId::Reviewer,
        expected_ms: 2600.0,
    },
    PlanSeed {
        id: StepId::Post,
        title: "Post the journal entries",
        owner_id: AgentId::Coordinator,
        expected_ms: 3200.0,
    },
];

fn plan_step_of(seed: &PlanSeed) -> PlanStep {
    PlanStep {
        id: seed.id.value().to_string(),
        title: seed.title.to_string(),
        status: StepStatus::Upcoming,
        ..PlanStep::default()
    }
}

pub fn plan_steps() -> Vec<PlanStep> {
    let steps = PLAN_SEEDS.iter().map(plan_step_of);
    steps.collect()
}

pub fn plan_seed_of(id: &str) -> &'static PlanSeed {
    let seed = PLAN_SEEDS
        .iter()
        .find(|candidate| candidate.id.value() == id);
    seed.unwrap_or(&PLAN_SEEDS[0])
}

pub const fn agent_task_of(id: AgentId) -> &'static str {
    match id {
        AgentId::Coordinator => "Planning the close",
        AgentId::Collector => "Reading the three depot exports",
        AgentId::Matcher => "Matching 412 payments to invoices",
        AgentId::Writer => "Drafting the close note",
        AgentId::Reviewer => "Checking totals against the checklist",
    }
}

pub const POSTING_TASK: &str = "Posting the journal entries";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolId {
    Drive,
    Postgres,
    Notion,
    Linear,
    Ledger,
}

impl ToolId {
    /// The id the run knows the tool by.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Drive => "drive",
            Self::Postgres => "postgres",
            Self::Notion => "notion",
            Self::Linear => "linear",
            Self::Ledger => "ledger",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolMeta {
    pub id: ToolId,
    pub name: &'static str,
    /// A tool with no known mark wears a plain key cap.
    pub brand: Option<BrandSlug>,
}

pub static TOOL_META: [ToolMeta; 5] = [
    ToolMeta {
        id: ToolId::Drive,
        name: "Google Drive",
        brand: Some(BrandSlug::GoogleDrive),
    },
    ToolMeta {
        id: ToolId::Postgres,
        name: "PostgreSQL",
        brand: Some(BrandSlug::PostgreSql),
    },
    ToolMeta {
        id: ToolId::Notion,
        name: "Notion",
        brand: Some(BrandSlug::Notion),
    },
    ToolMeta {
        id: ToolId::Linear,
        name: "Linear",
        brand: Some(BrandSlug::Linear),
    },
    ToolMeta {
        id: ToolId::Ledger,
        name: "Ledger",
        brand: None,
    },
];

pub fn tool_meta_of(id: &str) -> &'static ToolMeta {
    let tool = TOOL_META
        .iter()
        .find(|candidate| candidate.id.value() == id);
    tool.unwrap_or(&TOOL_META[0])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallSeed {
    pub id: &'static str,
    pub tool_id: ToolId,
    pub label: &'static str,
    pub agent_id: AgentId,
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub cost_usd: f64,
}

/// Invented exports, counts and costs. The figures are illustrative.
pub static CALLS: [CallSeed; 7] = [
    CallSeed {
        id: "c1",
        tool_id: ToolId::Drive,
        label: "Read the Kinshasa export",
        agent_id: AgentId::Collector,
        input_tokens: 9800.0,
        output_tokens: 700.0,
        cost_usd: 0.021,
    },
    CallSeed {
        id: "c2",
        tool_id: ToolId::Drive,
        label: "Read the Lubumbashi export",
        agent_id: AgentId::Collector,
        input_tokens: 8900.0,
        output_tokens: 650.0,
        cost_usd: 0.019,
    },
    CallSeed {
        id: "c3",
        tool_id: ToolId::Drive,
        label: "Read the Goma export",
        agent_id: AgentId::Collector,
        input_tokens: 8100.0,
        output_tokens: 600.0,
        cost_usd: 0.017,
    },
    CallSeed {
        id: "c4",
        tool_id: ToolId::Postgres,
        label: "Match 412 payments",
        agent_id: AgentId::Matcher,
        input_tokens: 21500.0,
        output_tokens: 2200.0,
        cost_usd: 0.214,
    },
    CallSeed {
        id: "c5",
        tool_id: ToolId::Notion,
        label: "Write the close note",
        agent_id: AgentId::Writer,
        input_tokens: 12400.0,
        output_tokens: 3100.0,
        cost_usd: 0.131,
    },
    CallSeed {
        id: "c6",
        tool_id: ToolId::Linear,
        label: "Read the close checklist",
        agent_id: AgentId::Reviewer,
        input_tokens: 15200.0,
        output_tokens: 1200.0,
        cost_usd: 0.158,
    },
    CallSeed {
        id: "c7",
        tool_id: ToolId::Ledger,
        label: "Post 3 journal entries",
        agent_id: AgentId::Coordinator,
        input_tokens: 6800.0,
        output_tokens: 900.0,
        cost_usd: 0.152,
    },
];

pub fn call_seed_of(id: &str) -> &'static CallSeed {
    let seed = CALLS.iter().find(|candidate| candidate.id == id);
    seed.unwrap_or(&CALLS[0])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanUsage {
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub cost_usd: f64,
}

pub const PLAN_USAGE: PlanUsage = PlanUsage {
    input_tokens: 5400.0,
    output_tokens: 1100.0,
    cost_usd: 0.118,
};

/// What an agent had spent before its first call: the lead spent the plan.
fn spent_before_calls(agent: AgentId) -> f64 {
    if agent == LEAD {
        return PLAN_USAGE.cost_usd;
    }
    0.0
}

/// What an agent has spent once the call `id` of the run ends: the running
/// sum of its calls up to that one.
pub fn agent_cost_after(id: &str) -> f64 {
    let seed = call_seed_of(id);
    let mut spent = spent_before_calls(seed.agent_id);
    for call in &CALLS {
        let is_same_agent = call.agent_id == seed.agent_id;
        if is_same_agent {
            spent += call.cost_usd;
        }
        if call.id == seed.id {
            break;
        }
    }
    spent
}

pub fn journal_request() -> ApprovalRequest {
    ApprovalRequest {
        id: "journal".to_string(),
        title: "Post 3 journal entries to the ledger".to_string(),
        risk: RiskLevel::Medium,
        status: ApprovalStatus::Pending,
        agent_id: Some(LEAD.value().to_string()),
        detail: Some(
            "Changes the books of March in all three depots. A credit entry can reverse it."
                .to_string(),
        ),
        command: Some("ledger post --period 2026-03 --depots kin,lub,goma --entries 3".to_string()),
        scope: Some(ApprovalScope::Once),
        ..ApprovalRequest::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodePlace {
    pub x: f64,
    pub y: f64,
}

/// Places on the graph, as a share of its width and of its height.
pub const fn agent_place_of(id: AgentId) -> NodePlace {
    match id {
        AgentId::Coordinator => NodePlace { x: 50.0, y: 14.0 },
        AgentId::Collector => NodePlace { x: 14.0, y: 52.0 },
        AgentId::Matcher => NodePlace { x: 38.0, y: 52.0 },
        AgentId::Writer => NodePlace { x: 62.0, y: 52.0 },
        AgentId::Reviewer => NodePlace { x: 86.0, y: 52.0 },
    }
}

pub const fn tool_place_of(id: ToolId) -> NodePlace {
    match id {
        ToolId::Drive => NodePlace { x: 14.0, y: 85.0 },
        ToolId::Postgres => NodePlace { x: 38.0, y: 85.0 },
        ToolId::Notion => NodePlace { x: 62.0, y: 85.0 },
        ToolId::Linear => NodePlace { x: 86.0, y: 85.0 },
        ToolId::Ledger => NodePlace { x: 86.0, y: 14.0 },
    }
}

/// The agent each tool belongs to on the graph: the edge to it starts
/// there.
pub const fn tool_owner_of(id: ToolId) -> AgentId {
    match id {
        ToolId::Drive => AgentId::Collector,
        ToolId::Postgres => AgentId::Matcher,
        ToolId::Notion => AgentId::Writer,
        ToolId::Linear => AgentId::Reviewer,
        ToolId::Ledger => AgentId::Coordinator,
    }
}

pub const BUS_Y: f64 = 33.0;

pub const DECLINED_LINE: &str = "Not posted. The entries stay in draft and the run stopped here";

pub const POSTED_LINE: &str = "3 journal entries posted to the ledger";
