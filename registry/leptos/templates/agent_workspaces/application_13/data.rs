use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

pub const BRAND_NAME: &str = "Wrenfield";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentId {
    Planner,
    Researcher,
    Writer,
    Coder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub fn agent_of(id: AgentId) -> Agent {
    match id {
        AgentId::Planner => Agent {
            name: "Planner",
            series: SeriesSlot::One,
        },
        AgentId::Researcher => Agent {
            name: "Researcher",
            series: SeriesSlot::Two,
        },
        AgentId::Writer => Agent {
            name: "Writer",
            series: SeriesSlot::Three,
        },
        AgentId::Coder => Agent {
            name: "Coder",
            series: SeriesSlot::Five,
        },
    }
}

/// A new session goes to the planner, which hands the work to the others.
pub const STARTING_AGENT: AgentId = AgentId::Planner;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId {
    ClaudeSonnet,
    ClaudeOpus,
    GptMini,
    GeminiPro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelOption {
    pub id: ModelId,
    /// The value of the model in its menu.
    pub key: &'static str,
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub const MODELS: [ModelOption; 4] = [
    ModelOption {
        id: ModelId::ClaudeSonnet,
        key: "claude-sonnet",
        name: "Claude Sonnet",
        brand: BrandSlug::Claude,
    },
    ModelOption {
        id: ModelId::ClaudeOpus,
        key: "claude-opus",
        name: "Claude Opus",
        brand: BrandSlug::Claude,
    },
    ModelOption {
        id: ModelId::GptMini,
        key: "gpt-mini",
        name: "GPT mini",
        brand: BrandSlug::OpenAi,
    },
    ModelOption {
        id: ModelId::GeminiPro,
        key: "gemini-pro",
        name: "Gemini Pro",
        brand: BrandSlug::Gemini,
    },
];

pub fn model_of(id: ModelId) -> ModelOption {
    let found = MODELS.iter().find(|candidate| candidate.id == id);
    found.copied().unwrap_or(MODELS[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeId {
    Ask,
    Plan,
    Act,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModeOption {
    pub id: ModeId,
    /// The value of the mode in its menu.
    pub key: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
}

pub const MODES: [ModeOption; 3] = [
    ModeOption {
        id: ModeId::Ask,
        key: "ask",
        label: "Ask first",
        hint: "Asks before every action",
    },
    ModeOption {
        id: ModeId::Plan,
        key: "plan",
        label: "Plan first",
        hint: "Writes a plan and waits for your yes",
    },
    ModeOption {
        id: ModeId::Act,
        key: "act",
        label: "Act",
        hint: "Works until done, asks before anything risky",
    },
];

pub fn mode_of(id: ModeId) -> ModeOption {
    let found = MODES.iter().find(|candidate| candidate.id == id);
    found.copied().unwrap_or(MODES[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestionKind {
    Data,
    Writing,
    Search,
    Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub id: &'static str,
    pub kind: SuggestionKind,
    pub title: &'static str,
    pub hint: &'static str,
    pub prompt: &'static str,
}

pub const SUGGESTIONS: [Suggestion; 4] = [
    Suggestion {
        id: "invoices",
        kind: SuggestionKind::Data,
        title: "Reconcile last month",
        hint: "Invoices against the bank export",
        prompt: "Reconcile the March invoices with the bank export and list what does not match.",
    },
    Suggestion {
        id: "newsletter",
        kind: SuggestionKind::Writing,
        title: "Draft the newsletter",
        hint: "From what shipped this month",
        prompt: "Draft the spring newsletter from the changelog of this month, in our usual tone.",
    },
    Suggestion {
        id: "spam",
        kind: SuggestionKind::Search,
        title: "Find a cause",
        hint: "Why our emails land in spam",
        prompt: "Find out why our checkout emails land in spam and say what to change.",
    },
    Suggestion {
        id: "rename",
        kind: SuggestionKind::Code,
        title: "Rename across the code",
        hint: "One field, every file",
        prompt: "Rename the price fields to amount across the API and update the tests.",
    },
];

pub const DEMO_SUGGESTION: Suggestion = SUGGESTIONS[0];

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub bytes: f64,
}

pub fn demo_attachment() -> Attachment {
    Attachment {
        id: "demo".to_string(),
        name: "bank-export-march.csv".to_string(),
        bytes: 48_200.0,
    }
}

pub const MAX_ATTACHMENTS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Queued,
    Running,
    Waiting,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunSeed {
    pub id: &'static str,
    pub agent_id: AgentId,
    pub title: &'static str,
    pub status: RunStatus,
    pub started_minutes_ago: f64,
    pub ended_minutes_ago: Option<f64>,
    pub cost_usd: f64,
    pub request: Option<&'static str>,
    pub failure: Option<&'static str>,
}

pub const WAITING_RUN: &str = "rename";

/// Invented tasks, times and costs. The figures are illustrative.
pub const RUNS: [RunSeed; 4] = [
    RunSeed {
        id: "couriers",
        agent_id: AgentId::Researcher,
        title: "Compare three couriers for parcels under 2 kg",
        status: RunStatus::Running,
        started_minutes_ago: 3.0,
        ended_minutes_ago: None,
        cost_usd: 0.214,
        request: None,
        failure: None,
    },
    RunSeed {
        id: WAITING_RUN,
        agent_id: AgentId::Coder,
        title: "Rename the price fields across the API",
        status: RunStatus::Waiting,
        started_minutes_ago: 9.0,
        ended_minutes_ago: Some(2.0),
        cost_usd: 0.482,
        request: Some("Asks to run the migration on staging"),
        failure: None,
    },
    RunSeed {
        id: "returns",
        agent_id: AgentId::Writer,
        title: "Draft the returns page",
        status: RunStatus::Done,
        started_minutes_ago: 26.0,
        ended_minutes_ago: Some(22.0),
        cost_usd: 0.188,
        request: None,
        failure: None,
    },
    RunSeed {
        id: "prices",
        agent_id: AgentId::Researcher,
        title: "Check our prices against the supplier sheet",
        status: RunStatus::Failed,
        started_minutes_ago: 41.0,
        ended_minutes_ago: Some(40.0),
        cost_usd: 0.061,
        request: None,
        failure: Some("The supplier sheet has no price column"),
    },
];

/// The start screen lists the latest runs only: a new one pushes the
/// oldest out.
pub const RUNS_SHOWN: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Day {
    Today,
    Yesterday,
}

pub fn day_label_of(day: Day) -> &'static str {
    match day {
        Day::Today => "Today",
        Day::Yesterday => "Yesterday",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PastSession {
    pub id: String,
    pub day: Day,
    pub title: String,
    pub prompt: String,
}

pub const DAYS: [Day; 2] = [Day::Today, Day::Yesterday];

fn past(id: &str, day: Day, title: &str, prompt: &str) -> PastSession {
    PastSession {
        id: id.to_string(),
        day,
        title: title.to_string(),
        prompt: prompt.to_string(),
    }
}

pub fn sessions() -> Vec<PastSession> {
    vec![
        past(
            "couriers",
            Day::Today,
            "Couriers under 2 kg",
            "Compare three couriers for parcels under 2 kg, by price and delay.",
        ),
        past(
            "rename",
            Day::Today,
            "Price fields in the API",
            "Rename the price fields to amount across the API and update the tests.",
        ),
        past(
            "returns",
            Day::Today,
            "Returns page",
            "Draft the returns page from the policy we agreed last week.",
        ),
        past(
            "supplier",
            Day::Yesterday,
            "Prices against the supplier",
            "Check our prices against the supplier sheet and flag the gaps.",
        ),
        past(
            "onboarding",
            Day::Yesterday,
            "Onboarding emails",
            "Rewrite the three onboarding emails so each asks for one thing.",
        ),
        past(
            "releases",
            Day::Yesterday,
            "Weekly releases",
            "Plan the move from monthly to weekly releases in six steps.",
        ),
    ]
}

pub const TITLE_WORDS: usize = 5;

pub const EMPTY_PROMPT_HINT: &str = "Say what you need, or pick one of the tasks under the field";

/// Names `MAX_ATTACHMENTS`.
pub const FULL_HINT: &str = "4 files fit in one prompt. Remove one to add another";
