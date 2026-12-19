use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

pub const TEAM_NAME: &str = "Solway Books";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodId {
    Today,
    Week,
}

impl PeriodId {
    /// The value its segment gives it.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Week => "week",
        }
    }
}

/// Each period with the label of its segment.
pub const PERIODS: [(PeriodId, &str); 2] = [(PeriodId::Today, "Today"), (PeriodId::Week, "7 days")];

/// The period a segment's value names.
pub fn period_of(value: &str) -> PeriodId {
    if value == PeriodId::Week.value() {
        return PeriodId::Week;
    }
    PeriodId::Today
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId {
    ClaudeSonnet,
    ClaudeHaiku,
    GptMini,
    GeminiPro,
}

impl ModelId {
    /// Where the model's figures sit in a list ordered as `MODELS`.
    pub const fn index(self) -> usize {
        self as usize
    }
}

pub const MODEL_COUNT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    pub id: ModelId,
    pub name: &'static str,
    pub brand: BrandSlug,
    /// Fixed per model, so a colour means the same model in the bar and in
    /// the fleet.
    pub series: SeriesSlot,
}

/// Families without a version number.
pub static MODELS: [Model; MODEL_COUNT] = [
    Model {
        id: ModelId::ClaudeSonnet,
        name: "Claude Sonnet",
        brand: BrandSlug::Claude,
        series: SeriesSlot::One,
    },
    Model {
        id: ModelId::ClaudeHaiku,
        name: "Claude Haiku",
        brand: BrandSlug::Claude,
        series: SeriesSlot::Two,
    },
    Model {
        id: ModelId::GptMini,
        name: "GPT mini",
        brand: BrandSlug::OpenAi,
        series: SeriesSlot::Three,
    },
    Model {
        id: ModelId::GeminiPro,
        name: "Gemini Pro",
        brand: BrandSlug::Gemini,
        series: SeriesSlot::Four,
    },
];

pub struct PeriodBase {
    pub runs: u32,
    pub failed: u32,
    /// The spend of each model, ordered as `MODELS`.
    pub spend_usd: [f64; MODEL_COUNT],
}

/// What the day held before this session. Illustrative.
static TODAY_BASE: PeriodBase = PeriodBase {
    runs: 48,
    failed: 2,
    spend_usd: [8.42, 2.16, 3.08, 4.74],
};

/// What the week held before this session. Illustrative.
static WEEK_BASE: PeriodBase = PeriodBase {
    runs: 312,
    failed: 11,
    spend_usd: [58.3, 14.9, 21.2, 32.5],
};

/// What the period held before this session. Illustrative.
pub fn period_base_of(period: PeriodId) -> &'static PeriodBase {
    match period {
        PeriodId::Today => &TODAY_BASE,
        PeriodId::Week => &WEEK_BASE,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentId {
    Planner,
    Researcher,
    RateReader,
    Writer,
    Reviewer,
    Coder,
    TestRunner,
    LogReader,
}

impl AgentId {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Planner => "planner",
            Self::Researcher => "researcher",
            Self::RateReader => "rate-reader",
            Self::Writer => "writer",
            Self::Reviewer => "reviewer",
            Self::Coder => "coder",
            Self::TestRunner => "test-runner",
            Self::LogReader => "log-reader",
        }
    }

    /// Where the agent sits in a list ordered as `AGENTS`.
    pub const fn index(self) -> usize {
        self as usize
    }
}

pub const AGENT_COUNT: usize = 8;

#[derive(Debug, PartialEq)]
pub struct Agent {
    pub id: AgentId,
    pub name: &'static str,
    pub model: ModelId,
    pub parent_id: Option<AgentId>,
}

pub static AGENTS: [Agent; AGENT_COUNT] = [
    Agent {
        id: AgentId::Planner,
        name: "Planner",
        model: ModelId::GeminiPro,
        parent_id: None,
    },
    Agent {
        id: AgentId::Researcher,
        name: "Researcher",
        model: ModelId::ClaudeSonnet,
        parent_id: None,
    },
    Agent {
        id: AgentId::RateReader,
        name: "Rate reader",
        model: ModelId::ClaudeHaiku,
        parent_id: Some(AgentId::Researcher),
    },
    Agent {
        id: AgentId::Writer,
        name: "Writer",
        model: ModelId::GptMini,
        parent_id: None,
    },
    Agent {
        id: AgentId::Reviewer,
        name: "Reviewer",
        model: ModelId::ClaudeSonnet,
        parent_id: None,
    },
    Agent {
        id: AgentId::Coder,
        name: "Coder",
        model: ModelId::ClaudeSonnet,
        parent_id: None,
    },
    Agent {
        id: AgentId::TestRunner,
        name: "Test runner",
        model: ModelId::ClaudeHaiku,
        parent_id: Some(AgentId::Coder),
    },
    Agent {
        id: AgentId::LogReader,
        name: "Log scanner",
        model: ModelId::ClaudeHaiku,
        parent_id: Some(AgentId::Coder),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ApprovalId {
    SendPolicy,
    RunMigration,
}

impl ApprovalId {
    pub const fn value(self) -> &'static str {
        match self {
            Self::SendPolicy => "send-policy",
            Self::RunMigration => "run-migration",
        }
    }
}

pub struct Approval {
    pub agent_id: AgentId,
    pub title: &'static str,
    pub detail: &'static str,
    /// What the agent's row says while it waits, once approved and once
    /// denied.
    pub waiting_task: &'static str,
    pub approved_task: &'static str,
    pub denied_task: &'static str,
}

static SEND_POLICY: Approval = Approval {
    agent_id: AgentId::Reviewer,
    title: "Send the refund policy update to 212 customers",
    detail: "One email from support@solwaybooks.example",
    waiting_task: "Waits for your yes before it sends the update",
    approved_task: "Sending the refund policy update",
    denied_task: "Stopped: you denied the send",
};

static RUN_MIGRATION: Approval = Approval {
    agent_id: AgentId::Coder,
    title: "Run the rounding migration on the staging database",
    detail: "Changes 3 columns in orders and can be rolled back",
    waiting_task: "Waits for your yes before it touches staging",
    approved_task: "Running the migration on staging",
    denied_task: "Stopped: you denied the migration",
};

pub fn approval_of(id: ApprovalId) -> &'static Approval {
    match id {
        ApprovalId::SendPolicy => &SEND_POLICY,
        ApprovalId::RunMigration => &RUN_MIGRATION,
    }
}

pub fn model_of(id: ModelId) -> &'static Model {
    let found = MODELS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&MODELS[0])
}

pub fn agent_of(id: AgentId) -> &'static Agent {
    let found = AGENTS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&AGENTS[0])
}

pub fn sub_agents_of(id: AgentId) -> Vec<&'static Agent> {
    let parent_id = Some(id);
    let found = AGENTS.iter().filter(|agent| agent.parent_id == parent_id);
    found.collect()
}

pub fn main_agents() -> Vec<&'static Agent> {
    let found = AGENTS.iter().filter(|agent| agent.parent_id.is_none());
    found.collect()
}
