use std::collections::BTreeMap;

use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolId {
    Gmail,
    Stripe,
    Linear,
    Notion,
    Github,
    Googledrive,
    Shopify,
    Airtable,
    Zendesk,
    Calder,
}

impl AsRef<str> for ToolId {
    fn as_ref(&self) -> &str {
        match self {
            Self::Gmail => "gmail",
            Self::Stripe => "stripe",
            Self::Linear => "linear",
            Self::Notion => "notion",
            Self::Github => "github",
            Self::Googledrive => "googledrive",
            Self::Shopify => "shopify",
            Self::Airtable => "airtable",
            Self::Zendesk => "zendesk",
            Self::Calder => "calder",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModelId {
    ClaudeHaiku,
    ClaudeSonnet,
    GptMini,
    GeminiFlash,
}

impl AsRef<str> for ModelId {
    fn as_ref(&self) -> &str {
        match self {
            Self::ClaudeHaiku => "claude-haiku",
            Self::ClaudeSonnet => "claude-sonnet",
            Self::GptMini => "gpt-mini",
            Self::GeminiFlash => "gemini-flash",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PersonId {
    Maren,
    Idris,
    Lotte,
}

impl AsRef<str> for PersonId {
    fn as_ref(&self) -> &str {
        match self {
            Self::Maren => "maren",
            Self::Idris => "idris",
            Self::Lotte => "lotte",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StepKind {
    Trigger,
    Agent,
    Branch,
    Approval,
    Tool,
    Output,
    Wait,
    Loop,
}

/// `KIND_WORD[kind]`.
pub fn kind_word_of(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Trigger => "Trigger",
        StepKind::Agent => "Agent",
        StepKind::Branch => "Branch",
        StepKind::Approval => "Approval",
        StepKind::Tool => "Tool",
        StepKind::Output => "Output",
        StepKind::Wait => "Wait",
        StepKind::Loop => "Loop",
    }
}

/// A value may name what an earlier step gave, between braces: {{order.id}}.
#[derive(Clone, PartialEq, Debug)]
pub struct ToolSetup {
    pub tool_id: ToolId,
    pub action_id: String,
    pub values: BTreeMap<String, String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Creativity {
    Precise,
    Balanced,
    Creative,
}

impl AsRef<str> for Creativity {
    fn as_ref(&self) -> &str {
        match self {
            Self::Precise => "precise",
            Self::Balanced => "balanced",
            Self::Creative => "creative",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct AgentSetup {
    pub instructions: String,
    pub model_id: ModelId,
    pub creativity: Creativity,
    pub streams: bool,
    pub remembers: bool,
    pub retries: bool,
    pub output_name: String,
    /// The parts of a structured answer, read as {{topic.order}}. Empty when the agent writes plain text.
    pub output_parts: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeoutHours {
    One,
    Four,
    TwentyFour,
}

impl AsRef<str> for TimeoutHours {
    fn as_ref(&self) -> &str {
        match self {
            Self::One => "1",
            Self::Four => "4",
            Self::TwentyFour => "24",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeoutRule {
    Deny,
    Wait,
    Escalate,
}

impl AsRef<str> for TimeoutRule {
    fn as_ref(&self) -> &str {
        match self {
            Self::Deny => "deny",
            Self::Wait => "wait",
            Self::Escalate => "escalate",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ApprovalSetup {
    pub approver_id: PersonId,
    pub timeout_hours: TimeoutHours,
    pub on_timeout: TimeoutRule,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WaitDuration {
    FiveMinutes,
    OneHour,
    OneDay,
}

impl AsRef<str> for WaitDuration {
    fn as_ref(&self) -> &str {
        match self {
            Self::FiveMinutes => "5m",
            Self::OneHour => "1h",
            Self::OneDay => "1d",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoopRounds {
    Two,
    Three,
    Five,
}

impl AsRef<str> for LoopRounds {
    fn as_ref(&self) -> &str {
        match self {
            Self::Two => "2",
            Self::Three => "3",
            Self::Five => "5",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct TriggerStep {
    pub id: String,
    pub name: String,
    pub tool: ToolSetup,
}

#[derive(Clone, PartialEq, Debug)]
pub struct ToolStep {
    pub id: String,
    pub name: String,
    pub tool: ToolSetup,
}

#[derive(Clone, PartialEq, Debug)]
pub struct OutputStep {
    pub id: String,
    pub name: String,
    pub tool: ToolSetup,
}

#[derive(Clone, PartialEq, Debug)]
pub struct AgentStep {
    pub id: String,
    pub name: String,
    /// What its picture is drawn from. It stays the same when the step is renamed.
    pub seed: String,
    pub series: SeriesSlot,
    pub agent: AgentSetup,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BranchOutput {
    pub id: String,
    pub label: String,
    pub steps: Vec<Step>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BranchStep {
    pub id: String,
    pub name: String,
    pub outputs: Vec<BranchOutput>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct ApprovalStep {
    pub id: String,
    pub name: String,
    pub approval: ApprovalSetup,
}

#[derive(Clone, PartialEq, Debug)]
pub struct WaitStep {
    pub id: String,
    pub name: String,
    pub duration: WaitDuration,
}

#[derive(Clone, PartialEq, Debug)]
pub struct LoopStep {
    pub id: String,
    pub name: String,
    pub rounds: LoopRounds,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Step {
    Trigger(TriggerStep),
    Agent(AgentStep),
    Branch(BranchStep),
    Approval(ApprovalStep),
    Tool(ToolStep),
    Output(OutputStep),
    Wait(WaitStep),
    Loop(LoopStep),
}

impl Step {
    pub fn id(&self) -> &str {
        match self {
            Self::Trigger(step) => &step.id,
            Self::Agent(step) => &step.id,
            Self::Branch(step) => &step.id,
            Self::Approval(step) => &step.id,
            Self::Tool(step) => &step.id,
            Self::Output(step) => &step.id,
            Self::Wait(step) => &step.id,
            Self::Loop(step) => &step.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Trigger(step) => &step.name,
            Self::Agent(step) => &step.name,
            Self::Branch(step) => &step.name,
            Self::Approval(step) => &step.name,
            Self::Tool(step) => &step.name,
            Self::Output(step) => &step.name,
            Self::Wait(step) => &step.name,
            Self::Loop(step) => &step.name,
        }
    }

    pub fn kind(&self) -> StepKind {
        match self {
            Self::Trigger(_) => StepKind::Trigger,
            Self::Agent(_) => StepKind::Agent,
            Self::Branch(_) => StepKind::Branch,
            Self::Approval(_) => StepKind::Approval,
            Self::Tool(_) => StepKind::Tool,
            Self::Output(_) => StepKind::Output,
            Self::Wait(_) => StepKind::Wait,
            Self::Loop(_) => StepKind::Loop,
        }
    }

    fn name_mut(&mut self) -> &mut String {
        match self {
            Self::Trigger(step) => &mut step.name,
            Self::Agent(step) => &mut step.name,
            Self::Branch(step) => &mut step.name,
            Self::Approval(step) => &mut step.name,
            Self::Tool(step) => &mut step.name,
            Self::Output(step) => &mut step.name,
            Self::Wait(step) => &mut step.name,
            Self::Loop(step) => &mut step.name,
        }
    }

    fn id_mut(&mut self) -> &mut String {
        match self {
            Self::Trigger(step) => &mut step.id,
            Self::Agent(step) => &mut step.id,
            Self::Branch(step) => &mut step.id,
            Self::Approval(step) => &mut step.id,
            Self::Tool(step) => &mut step.id,
            Self::Output(step) => &mut step.id,
            Self::Wait(step) => &mut step.id,
            Self::Loop(step) => &mut step.id,
        }
    }

    /// `{ ...step, name }`.
    pub fn with_name(&self, name: String) -> Step {
        let mut next = self.clone();
        *next.name_mut() = name;
        next
    }

    /// `{ ...step, id }`.
    pub fn with_id(&self, id: String) -> Step {
        let mut next = self.clone();
        *next.id_mut() = id;
        next
    }
}

/// A flow runs downwards. The outputs of a branch run side by side, then join at the step after it.
#[derive(Clone, PartialEq, Debug)]
pub struct Workflow {
    pub name: String,
    pub steps: Vec<Step>,
}

/// Where a new step goes: after a step of the same list, first in an output of a branch, or at the end of the flow.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InsertAt {
    After {
        step_id: String,
    },
    First {
        branch_id: String,
        output_id: String,
    },
    End,
}

pub const BRANCH_MIN_OUTPUTS: usize = 2;

/// The product setup of a trigger, a tool or an output, or None for a step without one.
pub fn tool_setup_of(step: &Step) -> Option<&ToolSetup> {
    match step {
        Step::Trigger(step) => Some(&step.tool),
        Step::Tool(step) => Some(&step.tool),
        Step::Output(step) => Some(&step.tool),
        _ => None,
    }
}
