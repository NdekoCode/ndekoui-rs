use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::run_session::resting_of;

use super::data::{
    ModelId, PHASES, PhaseId, TOOLS, ToolId, index_of_phase, model_of, phase_of, tool_of,
};
use super::invites::committed_invites;
use super::run::{RUN_MS, Run, TICK_DELAYS_MS, is_run_done, new_run, result_of, ticked_run};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ConnectStatus {
    #[default]
    Idle,
    Connecting,
    Connected,
}

/// What a hint is about, which is also where the focus goes when an entry
/// is refused.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HintField {
    Tools,
    Invites,
    AgentName,
    Job,
}

impl HintField {
    /// The mark of the field in the page: `data-field="agentName"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tools => "tools",
            Self::Invites => "invites",
            Self::AgentName => "agentName",
            Self::Job => "job",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Hint {
    pub field: HintField,
    pub message: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextField {
    InviteDraft,
    AgentName,
    Job,
}

#[derive(Clone, PartialEq)]
pub struct WorkspaceState {
    pub phase: PhaseId,
    /// How each tool stands, in the order of `TOOLS`.
    pub tools: Vec<ConnectStatus>,
    pub invites: Vec<String>,
    /// What the address box holds before it becomes a chip.
    pub invite_draft: String,
    pub agent_name: String,
    pub model: ModelId,
    pub job: String,
    pub hint: Option<Hint>,
    /// Counts the refused entries, so a hint that comes back arrives again.
    pub attempts: u32,
    /// Counts the changes of step. The first step is there when the page
    /// loads; the next ones fade in.
    pub moves: u32,
    pub run: Option<Run>,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum WorkspaceAction {
    ConnectPressed(ToolId),
    Connected(ToolId),
    Disconnected(ToolId),
    Typed(TextField, String),
    InviteCommitted,
    InviteRemoved(String),
    ModelPicked(ModelId),
    Continued,
    Edited(PhaseId),
    RunTicked,
    RanAgain,
}

type Step = SessionStep<WorkspaceState, WorkspaceAction>;

pub const TOTAL: usize = PHASES.len();

pub fn initial() -> WorkspaceState {
    WorkspaceState {
        phase: "tools",
        tools: vec![ConnectStatus::Idle; TOOLS.len()],
        invites: Vec::new(),
        invite_draft: String::new(),
        agent_name: String::new(),
        model: "claude",
        job: String::new(),
        hint: None,
        attempts: 0,
        moves: 0,
        run: None,
        spoken: String::new(),
    }
}

fn index_of_tool(tool: ToolId) -> usize {
    let index = TOOLS.iter().position(|candidate| candidate.id == tool);
    index.unwrap_or_default()
}

pub fn status_of(state: &WorkspaceState, tool: ToolId) -> ConnectStatus {
    let index = index_of_tool(tool);
    let status = state.tools.get(index);
    status.copied().unwrap_or_default()
}

pub fn connected_tools_of(state: &WorkspaceState) -> Vec<ToolId> {
    let connected = TOOLS
        .iter()
        .filter(|tool| status_of(state, tool.id) == ConnectStatus::Connected);
    connected.map(|tool| tool.id).collect()
}

fn is_connecting(state: &WorkspaceState) -> bool {
    let mut tools = TOOLS.iter();
    tools.any(|tool| status_of(state, tool.id) == ConnectStatus::Connecting)
}

fn with_tool(state: &WorkspaceState, tool: ToolId, status: ConnectStatus) -> WorkspaceState {
    let index = index_of_tool(tool);
    let mut next = state.clone();
    if let Some(slot) = next.tools.get_mut(index) {
        *slot = status;
    }
    next
}

fn hint_cleared(state: WorkspaceState, field: HintField) -> WorkspaceState {
    let is_about_field = is_hint_about(&state, field);
    if !is_about_field {
        return state;
    }
    WorkspaceState {
        hint: None,
        ..state
    }
}

fn connect_pressed(state: &WorkspaceState, tool: ToolId) -> WorkspaceState {
    if status_of(state, tool) != ConnectStatus::Idle {
        return state.clone();
    }
    let next = with_tool(state, tool, ConnectStatus::Connecting);
    hint_cleared(next, HintField::Tools)
}

fn connected(state: &WorkspaceState, tool: ToolId) -> WorkspaceState {
    if status_of(state, tool) != ConnectStatus::Connecting {
        return state.clone();
    }
    let next = with_tool(state, tool, ConnectStatus::Connected);
    let cleared = hint_cleared(next, HintField::Tools);
    let name = tool_of(tool).name;
    WorkspaceState {
        spoken: format!("{name} connected"),
        ..cleared
    }
}

fn disconnected(state: &WorkspaceState, tool: ToolId) -> WorkspaceState {
    if status_of(state, tool) != ConnectStatus::Connected {
        return state.clone();
    }
    let next = with_tool(state, tool, ConnectStatus::Idle);
    let name = tool_of(tool).name;
    WorkspaceState {
        spoken: format!("{name} disconnected"),
        ..next
    }
}

const fn hint_of_field(field: TextField) -> HintField {
    match field {
        TextField::InviteDraft => HintField::Invites,
        TextField::AgentName => HintField::AgentName,
        TextField::Job => HintField::Job,
    }
}

fn typed(state: &WorkspaceState, field: TextField, value: &str) -> WorkspaceState {
    let mut next = state.clone();
    let text = value.to_string();
    match field {
        TextField::InviteDraft => next.invite_draft = text,
        TextField::AgentName => next.agent_name = text,
        TextField::Job => next.job = text,
    }
    hint_cleared(next, hint_of_field(field))
}

fn refused(state: WorkspaceState, hint: Hint) -> WorkspaceState {
    let spoken = hint.message.clone();
    let attempts = state.attempts + 1;
    WorkspaceState {
        hint: Some(hint),
        attempts,
        spoken,
        ..state
    }
}

fn hint_of(field: HintField, message: &str) -> Hint {
    Hint {
        field,
        message: message.to_string(),
    }
}

/// What the address box holds becomes addresses. What cannot be one stays
/// in the box, with the reason.
fn invite_committed(state: &WorkspaceState) -> WorkspaceState {
    let committed = committed_invites(&state.invites, &state.invite_draft);
    let next = WorkspaceState {
        invites: committed.invites,
        invite_draft: committed.draft,
        ..state.clone()
    };
    if let Some(message) = committed.error {
        let hint = Hint {
            field: HintField::Invites,
            message,
        };
        return refused(next, hint);
    }
    hint_cleared(next, HintField::Invites)
}

fn invite_removed(state: &WorkspaceState, address: &str) -> WorkspaceState {
    let mut next = state.clone();
    next.invites.retain(|candidate| candidate != address);
    next
}

fn entered(state: WorkspaceState, phase: PhaseId) -> WorkspaceState {
    let index = index_of_phase(phase);
    let number = index + 1;
    let title = phase_of(phase).title;
    let moves = state.moves + 1;
    WorkspaceState {
        phase,
        hint: None,
        moves,
        spoken: format!("Step {number} of {TOTAL}: {title}"),
        ..state
    }
}

fn tools_continued(state: &WorkspaceState) -> WorkspaceState {
    if is_connecting(state) {
        let hint = hint_of(HintField::Tools, "Wait for the connection to finish");
        return refused(state.clone(), hint);
    }
    let connected_tools = connected_tools_of(state);
    if connected_tools.is_empty() {
        let hint = hint_of(HintField::Tools, "Connect at least one tool to continue");
        return refused(state.clone(), hint);
    }
    entered(state.clone(), "team")
}

fn is_hint_about(state: &WorkspaceState, field: HintField) -> bool {
    let hint = state.hint.as_ref();
    hint.is_some_and(|hint| hint.field == field)
}

/// An address still in the box is read first, so nobody has to press Add
/// before Continue.
fn team_continued(state: &WorkspaceState) -> WorkspaceState {
    let committed = invite_committed(state);
    let has_bad_address = is_hint_about(&committed, HintField::Invites);
    if has_bad_address {
        return committed;
    }
    if committed.invites.is_empty() {
        let hint = hint_of(HintField::Invites, "Add at least one address to continue");
        return refused(committed, hint);
    }
    entered(committed, "agent")
}

/// The agent is created and starts its first job at once, with the first
/// two tools that are connected.
fn agent_continued(state: &WorkspaceState, now: f64) -> WorkspaceState {
    let name = state.agent_name.trim();
    if name.is_empty() {
        let hint = hint_of(HintField::AgentName, "Give the agent a name");
        return refused(state.clone(), hint);
    }
    let job = state.job.trim();
    if job.is_empty() {
        let hint = hint_of(HintField::Job, "Say what its job is, in one sentence");
        return refused(state.clone(), hint);
    }
    let mut tools = connected_tools_of(state);
    tools.truncate(2);
    let next = entered(state.clone(), "watch");
    let model = model_of(state.model).name;
    let spoken = format!("{name} is created on {model} and starts its first job");
    WorkspaceState {
        run: Some(new_run(tools, now)),
        spoken,
        ..next
    }
}

fn continued(state: &WorkspaceState, now: f64) -> WorkspaceState {
    match state.phase {
        "tools" => tools_continued(state),
        "team" => team_continued(state),
        "agent" => agent_continued(state, now),
        _ => state.clone(),
    }
}

/// Edit goes back to a step that is done. The first run belongs to the
/// agent as it was: it leaves.
fn edited(state: &WorkspaceState, phase: PhaseId) -> WorkspaceState {
    let is_behind = index_of_phase(phase) < index_of_phase(state.phase);
    if !is_behind {
        return state.clone();
    }
    let without_run = WorkspaceState {
        run: None,
        ..state.clone()
    };
    entered(without_run, phase)
}

fn run_ticked(state: &WorkspaceState, now: f64) -> WorkspaceState {
    let Some(run) = &state.run else {
        return state.clone();
    };
    if is_run_done(run) {
        return state.clone();
    }
    let next = ticked_run(run, now);
    if !is_run_done(&next) {
        return WorkspaceState {
            run: Some(next),
            ..state.clone()
        };
    }
    let result = result_of(&next);
    WorkspaceState {
        run: Some(next),
        spoken: format!("First run done. {result}"),
        ..state.clone()
    }
}

fn ran_again(state: &WorkspaceState, now: f64) -> WorkspaceState {
    let Some(run) = &state.run else {
        return state.clone();
    };
    if !is_run_done(run) {
        return state.clone();
    }
    let again = new_run(run.tools.clone(), now);
    WorkspaceState {
        run: Some(again),
        spoken: String::from("The run starts again"),
        ..state.clone()
    }
}

fn model_picked(state: &WorkspaceState, model: ModelId) -> WorkspaceState {
    WorkspaceState {
        model,
        ..state.clone()
    }
}

fn apply_at(state: &WorkspaceState, action: &WorkspaceAction, now: f64) -> WorkspaceState {
    match action {
        WorkspaceAction::ConnectPressed(tool) => connect_pressed(state, tool),
        WorkspaceAction::Connected(tool) => connected(state, tool),
        WorkspaceAction::Disconnected(tool) => disconnected(state, tool),
        WorkspaceAction::Typed(field, value) => typed(state, *field, value),
        WorkspaceAction::InviteCommitted => invite_committed(state),
        WorkspaceAction::InviteRemoved(address) => invite_removed(state, address),
        WorkspaceAction::ModelPicked(model) => model_picked(state, model),
        WorkspaceAction::Continued => continued(state, now),
        WorkspaceAction::Edited(phase) => edited(state, phase),
        WorkspaceAction::RunTicked => run_ticked(state, now),
        WorkspaceAction::RanAgain => ran_again(state, now),
    }
}

/// Times are stamped when an action lands, as a backend would stream them.
pub fn reducer(state: &WorkspaceState, action: &WorkspaceAction) -> WorkspaceState {
    apply_at(state, action, now_ms())
}

/// How long a tool takes to connect.
pub const CONNECT_MS: u64 = 1100;

const KEY_MS: u64 = 34;

const FIRST_ADDRESS: &str = "ines@solwaybooks.example";

const SECOND_ADDRESS: &str = "tomas@solwaybooks.example";

const AGENT_NAME: &str = "Morning digest";

const JOB: &str = "Tell the team what changed overnight";

fn typing_steps(field: TextField, text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, value) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, start_after, KEY_MS);
        let action = WorkspaceAction::Typed(field, value);
        let step = SessionStep::new(after as f64, action).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn demo(after: f64, action: WorkspaceAction, press: &'static str) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(press)
}

/// The demonstration presses Connect; the tool then connects on its own,
/// whoever pressed.
fn connects(after: f64, tool: ToolId, press: &'static str) -> [Step; 2] {
    let pressed = demo(after, WorkspaceAction::ConnectPressed(tool), press);
    let answered = SessionStep::new(CONNECT_MS as f64, WorkspaceAction::Connected(tool));
    [pressed, answered]
}

fn continues(after: f64) -> Step {
    demo(after, WorkspaceAction::Continued, "continue")
}

fn adds(after: f64) -> Step {
    demo(after, WorkspaceAction::InviteCommitted, "add-invite")
}

/// A person does every step, so they are the demonstration's: two tools
/// are connected, two people are invited, the agent gets its name and its
/// job and is created. The first run that follows is not in the script: it
/// plays from its own clock, for the demonstration and for a person alike.
pub fn script() -> Vec<Step> {
    let mut steps = Vec::new();
    steps.extend(connects(1300.0, "linear", "connect-linear"));
    steps.extend(connects(700.0, "github", "connect-github"));
    steps.push(continues(900.0));
    steps.extend(typing_steps(TextField::InviteDraft, FIRST_ADDRESS, 900));
    steps.push(adds(350.0));
    steps.extend(typing_steps(TextField::InviteDraft, SECOND_ADDRESS, 500));
    steps.push(adds(350.0));
    steps.push(continues(800.0));
    steps.extend(typing_steps(TextField::AgentName, AGENT_NAME, 900));
    steps.extend(typing_steps(TextField::Job, JOB, 600));
    steps.push(continues(800.0));
    steps
}

fn started_at_of(state: &WorkspaceState) -> f64 {
    let run = state.run.as_ref();
    run.map_or(0.0, |run| run.started_at)
}

/// The script ends as the first run starts. The run is then taken through
/// its five moments.
fn finished_of(state: WorkspaceState) -> WorkspaceState {
    let mut now = started_at_of(&state);
    let mut finished = state;
    for delay in TICK_DELAYS_MS {
        now += delay as f64;
        finished = apply_at(&finished, &WorkspaceAction::RunTicked, now);
    }
    finished
}

/// Under reduced motion the three steps are done and the first run has
/// ended on its result.
pub fn resting() -> WorkspaceState {
    let created = resting_of(initial(), &script(), apply_at);
    let finished = finished_of(created);
    WorkspaceState {
        spoken: String::new(),
        ..finished
    }
}

/// A round ends once the first run has played and its result has been left
/// to read.
pub const LOOP_AFTER_MS: f64 = (RUN_MS + 4200) as f64;
