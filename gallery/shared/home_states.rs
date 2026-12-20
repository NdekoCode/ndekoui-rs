//! What each tile of the home page's States section shows in each of its
//! states, as `app/_home/states/state-showcase.tsx` lists it. Both galleries
//! include this file.

use super::JsonValue;
use crate::components::lib::agent_run::{
    AgentStatus, ApprovalRequest, ApprovalScope, ApprovalStatus, CallStatus, PlanStep, RiskLevel,
    RunAgent, RunSnapshot, RunStatus, SeriesSlot, StepStatus, ToolCall,
};
use crate::components::prompt::parts::labs::LabId;
use crate::components::prompt::prompt_01::TrayKeyMode;
use crate::components::prompt::prompt_04::{Effort, EffortModel};
use crate::components::review::review_01::{
    ApprovalAgent, ApprovalEntry, ApprovalPhase, ApprovalPreview,
};
use crate::components::review::review_02::{
    PermissionAgent, PermissionDecision, PermissionEntry, PermissionResult,
};
use crate::components::run::parts::context::{
    CONTEXT_LIMIT, CONTEXT_RESERVE, Compaction, ContextBudget, ContextPart, ContextPartId,
};
use crate::components::ui::morph_button::{MorphLabels, MorphState};
use crate::components::voice::voice_01::VoiceState;

/// The states a tile plays, in order, with the name of each.
pub type States<State> = &'static [(State, &'static str)];

pub const CALL_STATES: States<CallStatus> = &[
    (CallStatus::Queued, "Queued"),
    (CallStatus::Running, "Running"),
    (CallStatus::Done, "Done"),
    (CallStatus::Failed, "Failed"),
];

const PRICE_PAGE: &str = "https://brightmoor-supply.example/prices";

const FINISHED_AFTER_MS: f64 = 1_240.0;

pub fn call_in(status: CallStatus, entered_at: f64) -> ToolCall {
    let url = JsonValue::from(PRICE_PAGE);
    let base = ToolCall {
        id: "state-call".to_string(),
        tool: "fetch_page".to_string(),
        label: "Read the Brightmoor pricing page".to_string(),
        status,
        input: Some(vec![("url".to_string(), url)]),
        ..ToolCall::default()
    };
    let started_at = entered_at - FINISHED_AFTER_MS;
    match status {
        CallStatus::Running => ToolCall {
            started_at: Some(entered_at),
            ..base
        },
        CallStatus::Done => ToolCall {
            started_at: Some(started_at),
            ended_at: Some(entered_at),
            output: Some(JsonValue::object([
                ("products", JsonValue::from(214)),
                ("currency", JsonValue::from("USD")),
            ])),
            ..base
        },
        CallStatus::Failed => ToolCall {
            started_at: Some(started_at),
            ended_at: Some(entered_at),
            error: Some("403 Forbidden: the site refused the reader".to_string()),
            ..base
        },
        CallStatus::Queued | CallStatus::Waiting => base,
    }
}

pub const APPROVAL_STATES: States<ApprovalPhase> = &[
    (ApprovalPhase::Waiting, "Waiting"),
    (ApprovalPhase::Approving, "Approving"),
    (ApprovalPhase::Approved, "Approved"),
    (ApprovalPhase::Denied, "Denied"),
];

pub fn approval_entry_in(phase: ApprovalPhase, entered_at: f64) -> ApprovalEntry {
    let mut entry = ApprovalEntry {
        request: ApprovalRequest {
            id: "state-approval".to_string(),
            title: "Send the credit request to Brightmoor accounts".to_string(),
            risk: RiskLevel::Medium,
            ..ApprovalRequest::default()
        },
        agent: ApprovalAgent {
            name: "Writer",
            series: SeriesSlot::Three,
        },
        preview: ApprovalPreview::Email {
            to: "accounts@brightmoor-supply.example",
            subject: "Q3 invoices: six lines above your list price",
            body: "Hello Dana,\nSix lines of our Q3 invoices are above your list price, $1,840.20 in total. Could you credit it on the next invoice?",
        },
        outcome: "Sent",
        phase,
        reason: String::new(),
        can_undo: false,
    };
    if phase == ApprovalPhase::Approved {
        entry.request.status = ApprovalStatus::Approved;
        entry.request.resolved_at = Some(entered_at);
    }
    if phase == ApprovalPhase::Denied {
        entry.request.status = ApprovalStatus::Denied;
        entry.request.resolved_at = Some(entered_at);
        entry.reason = "Wait for the November invoices first".to_string();
    }
    entry
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextState {
    Room,
    Filling,
    Compact,
    Compacted,
}

pub const CONTEXT_STATES: States<ContextState> = &[
    (ContextState::Room, "Roomy"),
    (ContextState::Filling, "Filling"),
    (ContextState::Compact, "Full"),
    (ContextState::Compacted, "Compacted"),
];

const SUMMARY_TOKENS: f64 = 6_400.0;

fn conversation_tokens_in(state: ContextState) -> f64 {
    match state {
        ContextState::Room => 38_000.0,
        ContextState::Filling => 96_000.0,
        ContextState::Compact => 128_000.0,
        ContextState::Compacted => 22_000.0,
    }
}

fn context_part(id: ContextPartId, label: &'static str, tokens: f64) -> ContextPart {
    ContextPart {
        id,
        label,
        tokens,
        items: Vec::new(),
    }
}

pub fn context_budget_in(state: ContextState) -> ContextBudget {
    let mut parts = vec![
        context_part(ContextPartId::System, "System", 6_200.0),
        context_part(ContextPartId::Tools, "Tools", 8_600.0),
        context_part(ContextPartId::Files, "Files", 30_000.0),
    ];
    if state == ContextState::Compacted {
        let summary = context_part(ContextPartId::Summary, "Summary", SUMMARY_TOKENS);
        parts.push(summary);
    }
    let tokens = conversation_tokens_in(state);
    let conversation = context_part(ContextPartId::Conversation, "Conversation", tokens);
    parts.push(conversation);
    ContextBudget {
        limit: CONTEXT_LIMIT,
        reserve: CONTEXT_RESERVE,
        parts,
    }
}

pub fn compaction_in(state: ContextState) -> Option<Compaction> {
    if state != ContextState::Compacted {
        return None;
    }
    Some(Compaction {
        folded_turns: 9,
        summary_tokens: SUMMARY_TOKENS,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    Asking,
    Allowed,
    Denied,
}

pub const PERMISSION_STATES: States<PermissionState> = &[
    (PermissionState::Asking, "Asking"),
    (PermissionState::Allowed, "Allowed"),
    (PermissionState::Denied, "Denied"),
];

pub fn permission_entry() -> PermissionEntry {
    PermissionEntry {
        request: ApprovalRequest {
            id: "state-permission".to_string(),
            title: "Clear the cache before the test run".to_string(),
            risk: RiskLevel::High,
            command: Some("rm -rf ./tmp/cache".to_string()),
            ..ApprovalRequest::default()
        },
        agent: PermissionAgent {
            name: "Coder",
            series: SeriesSlot::Five,
        },
        tool: "shell",
        why: "It deletes files and cannot be undone.",
    }
}

pub fn permission_result_in(state: PermissionState) -> Option<PermissionResult> {
    let decision = match state {
        PermissionState::Asking => return None,
        PermissionState::Allowed => PermissionDecision::Allowed,
        PermissionState::Denied => PermissionDecision::Denied,
    };
    Some(PermissionResult {
        decision,
        scope: ApprovalScope::Once,
    })
}

pub const SAVE_STATES: States<MorphState> = &[
    (MorphState::Idle, "Idle"),
    (MorphState::Busy, "Saving"),
    (MorphState::Done, "Saved"),
];

pub fn save_labels() -> MorphLabels {
    MorphLabels::new("Save changes", "Saving", "Saved")
}

pub const AGENT_STATES: States<AgentStatus> = &[
    (AgentStatus::Idle, "Idle"),
    (AgentStatus::Running, "Running"),
    (AgentStatus::Waiting, "Waiting"),
    (AgentStatus::Failed, "Failed"),
    (AgentStatus::Done, "Done"),
];

fn researcher_task_in(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Waits for the plan",
        AgentStatus::Running => "Reading 14 price lists",
        AgentStatus::Waiting => "Asks to open the shared drive",
        AgentStatus::Failed => "The drive refused the token",
        AgentStatus::Done => "Found 14 vendors with prices",
    }
}

fn crew_member(
    id: &str,
    name: &str,
    series: SeriesSlot,
    status: AgentStatus,
    task: &str,
) -> RunAgent {
    RunAgent {
        id: id.to_string(),
        name: name.to_string(),
        series,
        status,
        task: Some(task.to_string()),
        ..RunAgent::default()
    }
}

pub fn crew_in(status: AgentStatus) -> Vec<RunAgent> {
    vec![
        crew_member(
            "planner",
            "Planner",
            SeriesSlot::One,
            AgentStatus::Running,
            "Tracking the review",
        ),
        crew_member(
            "researcher",
            "Researcher",
            SeriesSlot::Two,
            status,
            researcher_task_in(status),
        ),
        crew_member(
            "writer",
            "Writer",
            SeriesSlot::Three,
            AgentStatus::Idle,
            "Waits for the findings",
        ),
    ]
}

pub const VOICE_STATES: States<VoiceState> = &[
    (VoiceState::Idle, "Idle"),
    (VoiceState::Listening, "Listening"),
    (VoiceState::Thinking, "Thinking"),
    (VoiceState::Speaking, "Speaking"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayState {
    Idle,
    Listening,
    Working,
    Answered,
    Failed,
}

pub const TRAY_STATES: States<TrayState> = &[
    (TrayState::Idle, "Idle"),
    (TrayState::Listening, "Listening"),
    (TrayState::Working, "Working"),
    (TrayState::Answered, "Done"),
    (TrayState::Failed, "Failed"),
];

pub fn tray_key_in(state: TrayState) -> TrayKeyMode {
    match state {
        TrayState::Idle | TrayState::Answered | TrayState::Failed => TrayKeyMode::Mic,
        TrayState::Listening => TrayKeyMode::StopListening,
        TrayState::Working => TrayKeyMode::Stop,
    }
}

const ANSWERED_AFTER_MS: f64 = 4_600.0;

pub fn tray_run_in(state: TrayState, entered_at: f64) -> RunSnapshot {
    let idle = RunSnapshot {
        id: "state-tray".to_string(),
        title: "Q3 overcharges".to_string(),
        ..RunSnapshot::default()
    };
    match state {
        TrayState::Idle | TrayState::Listening => idle,
        TrayState::Working => RunSnapshot {
            status: RunStatus::Running,
            started_at: Some(entered_at),
            plan: vec![PlanStep {
                id: "files".to_string(),
                title: "Reading 2 files".to_string(),
                status: StepStatus::Running,
                ..PlanStep::default()
            }],
            ..idle
        },
        TrayState::Answered => RunSnapshot {
            status: RunStatus::Done,
            started_at: Some(entered_at - ANSWERED_AFTER_MS),
            ended_at: Some(entered_at),
            ..idle
        },
        TrayState::Failed => RunSnapshot {
            status: RunStatus::Failed,
            plan: vec![PlanStep {
                id: "docs".to_string(),
                title: "Searching the docs".to_string(),
                status: StepStatus::Failed,
                detail: Some("The docs search timed out".to_string()),
                ..PlanStep::default()
            }],
            ..idle
        },
    }
}

pub fn listening_since_in(state: TrayState, entered_at: f64) -> Option<f64> {
    if state == TrayState::Listening {
        return Some(entered_at);
    }
    None
}

pub fn field_text_in(state: TrayState) -> &'static str {
    if state == TrayState::Listening {
        return "Which invoices are above the list price";
    }
    "Ask about this project"
}

pub fn field_class_in(state: TrayState) -> &'static str {
    if state == TrayState::Listening {
        return "px-2 py-1.5 text-sm text-foreground";
    }
    "px-2 py-1.5 text-sm text-muted-foreground"
}

pub const EFFORT_STATES: States<Effort> = &[
    (Effort::Low, "Low"),
    (Effort::Medium, "Medium"),
    (Effort::High, "High"),
    (Effort::Max, "Max"),
];

pub const EFFORT_MODEL_ID: &str = "claude-sonnet";

pub const EFFORT_MODELS: &[EffortModel] = &[
    EffortModel {
        id: "claude-haiku",
        name: "Claude Haiku",
        lab: LabId::Anthropic,
        seconds: (1.2, 6.4),
        cost: (0.001, 0.006),
    },
    EffortModel {
        id: EFFORT_MODEL_ID,
        name: "Claude Sonnet",
        lab: LabId::Anthropic,
        seconds: (2.4, 18.0),
        cost: (0.004, 0.038),
    },
    EffortModel {
        id: "gemini-pro",
        name: "Gemini Pro",
        lab: LabId::Google,
        seconds: (4.1, 37.0),
        cost: (0.011, 0.12),
    },
];
