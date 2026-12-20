use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

/// An invented workspace on its first day.
pub const WORKSPACE_NAME: &str = "Solway Books";

pub type PhaseId = &'static str;

#[derive(PartialEq)]
pub struct Phase {
    pub id: PhaseId,
    /// The name of the step in its summary row.
    pub label: &'static str,
    /// The heading of the step, which takes the focus when the step opens.
    pub title: &'static str,
    pub lead: &'static str,
}

pub const PHASES: &[Phase] = &[
    Phase {
        id: "tools",
        label: "Tools",
        title: "Connect your tools",
        lead: "An agent only reads what you connect. One tool is enough to start",
    },
    Phase {
        id: "team",
        label: "Team",
        title: "Invite your team",
        lead: "They see what the agent does and can approve what it asks for",
    },
    Phase {
        id: "agent",
        label: "Agent",
        title: "Create your first agent",
        lead: "A name, a model and one job, said in a sentence",
    },
    Phase {
        id: "watch",
        label: "First run",
        title: "Watch it do its first job",
        lead: "It works with the tools you connected. Nothing is changed in them",
    },
];

const FALLBACK_PHASE: &Phase = &PHASES[0];

pub fn phase_of(id: PhaseId) -> &'static Phase {
    let phase = PHASES.iter().find(|candidate| candidate.id == id);
    phase.unwrap_or(FALLBACK_PHASE)
}

pub fn index_of_phase(id: PhaseId) -> usize {
    let index = PHASES.iter().position(|candidate| candidate.id == id);
    index.unwrap_or_default()
}

pub type ToolId = &'static str;

/// What an agent does in a tool, said in plain words, and what it finds in
/// this invented workspace.
#[derive(PartialEq)]
pub struct ToolTask {
    pub label: &'static str,
    pub finding: &'static str,
}

#[derive(PartialEq)]
pub struct Tool {
    pub id: ToolId,
    pub name: &'static str,
    pub brand: BrandSlug,
    pub shares: &'static str,
    /// The first task is the one a run starts with. The second is used when
    /// no other tool is connected.
    pub tasks: [ToolTask; 2],
}

/// Known products, under their own name and mark. The findings are invented
/// and belong to the sample workspace.
pub const TOOLS: &[Tool] = &[
    Tool {
        id: "notion",
        name: "Notion",
        brand: BrandSlug::Notion,
        shares: "Pages and databases",
        tasks: [
            ToolTask {
                label: "Find the pages edited since yesterday",
                finding: "3 pages were edited since yesterday",
            },
            ToolTask {
                label: "Read the launch notes",
                finding: "The launch notes gained 2 open questions",
            },
        ],
    },
    Tool {
        id: "linear",
        name: "Linear",
        brand: BrandSlug::Linear,
        shares: "Issues and projects",
        tasks: [
            ToolTask {
                label: "List the open issues",
                finding: "12 issues are open, 3 of them due this week",
            },
            ToolTask {
                label: "Read the issues due this week",
                finding: "2 of the 3 issues due this week have no owner",
            },
        ],
    },
    Tool {
        id: "github",
        name: "GitHub",
        brand: BrandSlug::GitHub,
        shares: "Repositories and pull requests",
        tasks: [
            ToolTask {
                label: "List the pull requests waiting for review",
                finding: "4 pull requests wait for a review",
            },
            ToolTask {
                label: "Read the oldest pull request",
                finding: "The oldest one has been open for 6 days",
            },
        ],
    },
    Tool {
        id: "googledrive",
        name: "Google Drive",
        brand: BrandSlug::GoogleDrive,
        shares: "Files and folders",
        tasks: [
            ToolTask {
                label: "Find the files changed since yesterday",
                finding: "5 files changed since yesterday",
            },
            ToolTask {
                label: "Read the planning sheet",
                finding: "The planning sheet has 14 new rows",
            },
        ],
    },
];

const FALLBACK_TOOL: &Tool = &TOOLS[0];

pub fn tool_of(id: ToolId) -> &'static Tool {
    let tool = TOOLS.iter().find(|candidate| candidate.id == id);
    tool.unwrap_or(FALLBACK_TOOL)
}

pub type ModelId = &'static str;

pub struct Model {
    pub id: ModelId,
    /// The name of the model family, without a version.
    pub name: &'static str,
    pub maker: &'static str,
    pub brand: BrandSlug,
}

pub const MODELS: &[Model] = &[
    Model {
        id: "claude",
        name: "Claude",
        maker: "Anthropic",
        brand: BrandSlug::Claude,
    },
    Model {
        id: "gpt",
        name: "GPT",
        maker: "OpenAI",
        brand: BrandSlug::OpenAi,
    },
    Model {
        id: "gemini",
        name: "Gemini",
        maker: "Google",
        brand: BrandSlug::Gemini,
    },
];

const FALLBACK_MODEL: &Model = &MODELS[0];

pub fn model_of(id: ModelId) -> &'static Model {
    let model = MODELS.iter().find(|candidate| candidate.id == id);
    model.unwrap_or(FALLBACK_MODEL)
}

/// The picture of the first agent is drawn from this, not from its name,
/// which a person can change.
pub const AGENT_SEED: &str = "first-agent";

pub const AGENT_SERIES: SeriesSlot = SeriesSlot::One;

pub const JOB_MAX_LENGTH: usize = 120;
