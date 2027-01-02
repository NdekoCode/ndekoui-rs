use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{
    EMBED_FAILURE, EmbedModelId, LINKS, Link, NODES, NodeId, Params, initial_params, node_of,
};
use super::pipeline::{
    NodeResult, downstream_of, missing_input_of, order_of, refusal_of, result_of, signature_of,
    source_of,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    Placed,
    Dropped,
    Drawn,
}

#[derive(Clone, PartialEq)]
pub struct Wire {
    pub from: NodeId,
    pub to: NodeId,
    pub arrival: Arrival,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Idle,
    Running,
    Done,
    Cached,
    Failed,
    Skipped,
}

impl RunStatus {
    pub fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Done => "done",
            Self::Cached => "cached",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct NodeRun {
    pub status: RunStatus,
    pub result: Option<NodeResult>,
    pub signature: Option<String>,
    pub message: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Wiring {
    pub from: NodeId,
    pub to: Option<NodeId>,
}

#[derive(Clone, PartialEq)]
pub struct Refused {
    pub id: u32,
    pub from: NodeId,
    pub to: NodeId,
    pub reason: String,
}

#[derive(Clone, PartialEq)]
pub struct Run {
    order: Vec<NodeId>,
    at: usize,
    token: u32,
}

#[derive(Clone, PartialEq)]
pub struct GraphState {
    pub wires: Vec<Wire>,
    pub params: Params,
    runs: [NodeRun; 5],
    run: Option<Run>,
    run_count: u32,
    has_embed_failed: bool,
    pub wiring: Option<Wiring>,
    pub refused: Option<Refused>,
    refusal_count: u32,
    pub notice: String,
}

impl GraphState {
    pub fn run_of(&self, id: NodeId) -> &NodeRun {
        let index = id as usize;
        &self.runs[index]
    }
}

#[derive(Clone, PartialEq)]
pub enum ParamsChange {
    ChunkSize(u32),
    Model(EmbedModelId),
    TopK(u32),
    Prompt(String),
}

#[derive(Clone, PartialEq)]
pub enum GraphAction {
    WireStarted { from: NodeId },
    WireAimed { to: Option<NodeId> },
    WireDropped,
    WireCancelled,
    Connected { from: NodeId, to: NodeId },
    Disconnected { to: NodeId },
    RefusalCleared { id: u32 },
    ParamsChanged(ParamsChange),
    Ran,
    PhaseEnded { token: u32 },
    Waited,
}

type Beat = SessionStep<GraphState, GraphAction>;

const CACHED_MS: u64 = 320;

fn never_run() -> NodeRun {
    NodeRun {
        status: RunStatus::Idle,
        result: None,
        signature: None,
        message: None,
    }
}

fn placed(link: &Link) -> Wire {
    Wire {
        from: link.from,
        to: link.to,
        arrival: Arrival::Placed,
    }
}

fn initial_wires() -> Vec<Wire> {
    let wires = LINKS.iter().map(placed);
    wires.collect()
}

fn loaded(wires: &[Wire], params: &Params) -> NodeRun {
    NodeRun {
        status: RunStatus::Idle,
        result: Some(result_of(wires, params, NodeId::Load)),
        signature: Some(signature_of(wires, params, NodeId::Load)),
        message: None,
    }
}

fn initial() -> GraphState {
    let wires = initial_wires();
    let params = initial_params();
    let load = loaded(&wires, &params);
    GraphState {
        wires,
        params,
        runs: [load, never_run(), never_run(), never_run(), never_run()],
        run: None,
        run_count: 0,
        has_embed_failed: false,
        wiring: None,
        refused: None,
        refusal_count: 0,
        notice: String::new(),
    }
}

fn node_of_change(change: &ParamsChange) -> NodeId {
    match change {
        ParamsChange::ChunkSize(_) => NodeId::Split,
        ParamsChange::Model(_) => NodeId::Embed,
        ParamsChange::TopK(_) => NodeId::Search,
        ParamsChange::Prompt(_) => NodeId::Answer,
    }
}

fn changed_params(params: &Params, change: &ParamsChange) -> Params {
    let mut next = params.clone();
    match change {
        ParamsChange::ChunkSize(chunk_size) => next.chunk_size = *chunk_size,
        ParamsChange::Model(model) => next.model = *model,
        ParamsChange::TopK(top_k) => next.top_k = *top_k,
        ParamsChange::Prompt(prompt) => next.prompt = prompt.clone(),
    }
    next
}

fn is_running(state: &GraphState) -> bool {
    state.run.is_some()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Phase {
    pub id: NodeId,
    pub token: u32,
    pub ms: u64,
}

pub fn phase_of(state: &GraphState) -> Option<Phase> {
    let run = state.run.as_ref()?;
    let id = run.order[run.at];
    let is_cached = state.run_of(id).status == RunStatus::Cached;
    if is_cached {
        return Some(Phase {
            id,
            token: run.token,
            ms: CACHED_MS,
        });
    }
    Some(Phase {
        id,
        token: run.token,
        ms: node_of(id).run_ms,
    })
}

#[derive(Default, Clone)]
struct RunPatch {
    status: Option<RunStatus>,
    result: Option<NodeResult>,
    signature: Option<String>,
    message: Option<Option<String>>,
}

fn with_run(state: &GraphState, id: NodeId, patch: RunPatch) -> GraphState {
    let mut next = state.clone();
    let index = id as usize;
    let run = &mut next.runs[index];
    if let Some(status) = patch.status {
        run.status = status;
    }
    if let Some(result) = patch.result {
        run.result = Some(result);
    }
    if let Some(signature) = patch.signature {
        run.signature = Some(signature);
    }
    if let Some(message) = patch.message {
        run.message = message;
    }
    next
}

fn status_patch(status: RunStatus, message: Option<String>) -> RunPatch {
    RunPatch {
        status: Some(status),
        message: Some(message),
        ..RunPatch::default()
    }
}

fn stale_from(state: &GraphState, id: NodeId) -> GraphState {
    let mut next = state.clone();
    for reached in downstream_of(&state.wires, id) {
        let patch = status_patch(RunStatus::Idle, None);
        next = with_run(&next, reached, patch);
    }
    next
}

fn refused_with(state: &GraphState, from: NodeId, to: NodeId, reason: String) -> GraphState {
    let id = state.refusal_count + 1;
    let refused = Refused {
        id,
        from,
        to,
        reason: reason.clone(),
    };
    GraphState {
        refused: Some(refused),
        refusal_count: id,
        notice: reason,
        ..state.clone()
    }
}

fn linked(state: &GraphState, from: NodeId, to: NodeId, arrival: Arrival) -> GraphState {
    if is_running(state) {
        return state.clone();
    }
    let reason = refusal_of(&state.wires, from, to);
    if let Some(reason) = reason {
        return refused_with(state, from, to, reason);
    }
    let is_same = source_of(&state.wires, to) == Some(from);
    if is_same {
        return state.clone();
    }
    let mut wires: Vec<Wire> = state.wires.clone();
    wires.retain(|wire| wire.to != to);
    wires.push(Wire { from, to, arrival });
    let rewired = GraphState {
        wires,
        ..state.clone()
    };
    let next = stale_from(&rewired, to);
    let source = node_of(from).title;
    let target = node_of(to).title;
    GraphState {
        refused: None,
        notice: format!("{source} now feeds {target}"),
        ..next
    }
}

fn wire_started(state: &GraphState, from: NodeId) -> GraphState {
    if is_running(state) {
        return state.clone();
    }
    let wiring = Wiring { from, to: None };
    GraphState {
        wiring: Some(wiring),
        refused: None,
        ..state.clone()
    }
}

fn wire_aimed(state: &GraphState, to: Option<NodeId>) -> GraphState {
    let Some(wiring) = state.wiring else {
        return state.clone();
    };
    if wiring.to == to {
        return state.clone();
    }
    let aimed = Wiring { to, ..wiring };
    GraphState {
        wiring: Some(aimed),
        ..state.clone()
    }
}

fn wire_dropped(state: &GraphState) -> GraphState {
    let Some(wiring) = state.wiring else {
        return state.clone();
    };
    let released = GraphState {
        wiring: None,
        ..state.clone()
    };
    let Some(to) = wiring.to else {
        return released;
    };
    linked(&released, wiring.from, to, Arrival::Dropped)
}

fn disconnected(state: &GraphState, to: NodeId) -> GraphState {
    let mut wires: Vec<Wire> = state.wires.clone();
    wires.retain(|wire| wire.to != to);
    let has_changed = wires.len() != state.wires.len();
    let is_held = is_running(state) || !has_changed;
    if is_held {
        return state.clone();
    }
    let unwired = GraphState {
        wires,
        ..state.clone()
    };
    let next = stale_from(&unwired, to);
    let title = node_of(to).title;
    GraphState {
        notice: format!("Nothing feeds {title} now"),
        ..next
    }
}

fn params_changed(state: &GraphState, change: &ParamsChange) -> GraphState {
    if is_running(state) {
        return state.clone();
    }
    let params = changed_params(&state.params, change);
    let has_changed = params != state.params;
    let next = GraphState {
        params,
        notice: String::new(),
        ..state.clone()
    };
    if !has_changed {
        return next;
    }
    let node = node_of_change(change);
    stale_from(&next, node)
}

fn blocked_reason_of(state: &GraphState, id: NodeId) -> Option<String> {
    let missing = missing_input_of(&state.wires, id);
    if missing.is_some() {
        return missing;
    }
    let source = source_of(&state.wires, id)?;
    let status = state.run_of(source).status;
    let has_failed = status == RunStatus::Failed;
    let was_skipped = status == RunStatus::Skipped;
    let is_held_up = has_failed || was_skipped;
    if is_held_up {
        let title = node_of(source).title;
        return Some(format!("Waiting on {title}"));
    }
    None
}

fn start_status_of(is_cached: bool) -> RunStatus {
    if is_cached {
        return RunStatus::Cached;
    }
    RunStatus::Running
}

fn failed_node_of(state: &GraphState) -> Option<NodeId> {
    let failed = NODES
        .iter()
        .find(|node| state.run_of(node.id).status == RunStatus::Failed)?;
    Some(failed.id)
}

fn summary_of(state: &GraphState) -> String {
    let Some(failed) = failed_node_of(state) else {
        return "The run is finished".to_string();
    };
    let title = node_of(failed).title;
    let message = state.run_of(failed).message.clone();
    let message = message.unwrap_or_default();
    format!("{title} failed: {message}. Retry is available")
}

fn is_cached_now(state: &GraphState, id: NodeId, signature: &str) -> bool {
    let last = state.run_of(id);
    let has_result = last.result.is_some();
    let is_same = last.signature.as_deref() == Some(signature);
    has_result && is_same
}

fn advanced(state: &GraphState, run: &Run, from: usize) -> GraphState {
    let mut next = state.clone();
    for at in from..run.order.len() {
        let id = run.order[at];
        let reason = blocked_reason_of(&next, id);
        let Some(reason) = reason else {
            let signature = signature_of(&next.wires, &next.params, id);
            let is_cached = is_cached_now(&next, id, &signature);
            let patch = RunPatch {
                status: Some(start_status_of(is_cached)),
                ..RunPatch::default()
            };
            let started = with_run(&next, id, patch);
            let moved = Run { at, ..run.clone() };
            return GraphState {
                run: Some(moved),
                ..started
            };
        };
        let patch = status_patch(RunStatus::Skipped, Some(reason));
        next = with_run(&next, id, patch);
    }
    let notice = summary_of(&next);
    GraphState {
        run: None,
        notice,
        ..next
    }
}

fn ran(state: &GraphState) -> GraphState {
    if is_running(state) {
        return state.clone();
    }
    let mut next = GraphState {
        wiring: None,
        refused: None,
        ..state.clone()
    };
    for node in &NODES {
        let patch = status_patch(RunStatus::Idle, None);
        next = with_run(&next, node.id, patch);
    }
    let token = state.run_count + 1;
    let run = Run {
        order: order_of(&next.wires),
        at: 0,
        token,
    };
    let counted = GraphState {
        run_count: token,
        notice: "Run started".to_string(),
        ..next
    };
    advanced(&counted, &run, 0)
}

fn finished(state: &GraphState, id: NodeId) -> GraphState {
    let is_embed = id == NodeId::Embed;
    let fails_now = is_embed && !state.has_embed_failed;
    if fails_now {
        let patch = status_patch(RunStatus::Failed, Some(EMBED_FAILURE.to_string()));
        let failed = with_run(state, id, patch);
        return GraphState {
            has_embed_failed: true,
            ..failed
        };
    }
    let patch = RunPatch {
        status: Some(RunStatus::Done),
        result: Some(result_of(&state.wires, &state.params, id)),
        signature: Some(signature_of(&state.wires, &state.params, id)),
        message: Some(None),
    };
    with_run(state, id, patch)
}

fn phase_ended(state: &GraphState, token: u32) -> GraphState {
    let Some(run) = state.run.clone() else {
        return state.clone();
    };
    if run.token != token {
        return state.clone();
    }
    let id = run.order[run.at];
    let mut next = state.clone();
    let is_running_now = state.run_of(id).status == RunStatus::Running;
    if is_running_now {
        next = finished(state, id);
    }
    advanced(&next, &run, run.at + 1)
}

fn refusal_cleared(state: &GraphState, id: u32) -> GraphState {
    let refused_id = state.refused.as_ref().map(|refused| refused.id);
    if refused_id != Some(id) {
        return state.clone();
    }
    GraphState {
        refused: None,
        ..state.clone()
    }
}

fn reducer(state: &GraphState, action: &GraphAction) -> GraphState {
    match action {
        GraphAction::WireStarted { from } => wire_started(state, *from),
        GraphAction::WireAimed { to } => wire_aimed(state, *to),
        GraphAction::WireDropped => wire_dropped(state),
        GraphAction::WireCancelled => GraphState {
            wiring: None,
            ..state.clone()
        },
        GraphAction::Connected { from, to } => linked(state, *from, *to, Arrival::Drawn),
        GraphAction::Disconnected { to } => disconnected(state, *to),
        GraphAction::RefusalCleared { id } => refusal_cleared(state, *id),
        GraphAction::ParamsChanged(change) => params_changed(state, change),
        GraphAction::Ran => ran(state),
        GraphAction::PhaseEnded { token } => phase_ended(state, *token),
        GraphAction::Waited => state.clone(),
    }
}

fn has_failure(state: &GraphState) -> bool {
    failed_node_of(state).is_some()
}

fn has_no_failure(state: &GraphState) -> bool {
    !has_failure(state)
}

fn settled(state: GraphState) -> GraphState {
    let mut next = state;
    while let Some(run) = next.run.clone() {
        next = phase_ended(&next, run.token);
    }
    next
}

fn hold_out_steps(after: f64, from: NodeId, to: NodeId) -> Vec<Beat> {
    let press = node_of(from).out_press;
    vec![
        SessionStep::new(after, GraphAction::WireStarted { from })
            .by(StepBy::Demo)
            .press(press),
        SessionStep::new(520.0, GraphAction::WireAimed { to: Some(to) }).by(StepBy::Demo),
        SessionStep::new(850.0, GraphAction::WireDropped).by(StepBy::Demo),
    ]
}

fn refused_steps() -> Vec<Beat> {
    hold_out_steps(1500.0, NodeId::Split, NodeId::Search)
}

fn connected_steps() -> Vec<Beat> {
    hold_out_steps(2700.0, NodeId::Embed, NodeId::Search)
}

fn run_step() -> Beat {
    SessionStep::new(1300.0, GraphAction::Ran)
        .by(StepBy::Demo)
        .press("run")
}

fn run_over(after: f64) -> Beat {
    SessionStep::new(after, GraphAction::Waited)
}

const DECIDE_AFTER_MS: f64 = 2500.0;

fn retry_step() -> Beat {
    SessionStep::new(DECIDE_AFTER_MS, GraphAction::Ran)
        .by(StepBy::Person)
        .press("retry")
        .answered_when(has_no_failure)
}

fn script() -> Vec<Beat> {
    let mut steps = refused_steps();
    steps.extend(connected_steps());
    steps.push(run_step());
    steps.push(run_over(200.0));
    steps.push(retry_step());
    steps.push(run_over(600.0));
    steps
}

fn placed_again(wire: &Wire) -> Wire {
    Wire {
        arrival: Arrival::Placed,
        ..wire.clone()
    }
}

fn resting() -> GraphState {
    let mut state = initial();
    for beat in connected_steps() {
        state = reducer(&state, &beat.action);
    }
    let first_run = settled(ran(&state));
    let second_run = settled(ran(&first_run));
    let wires = second_run.wires.iter().map(placed_again);
    GraphState {
        wires: wires.collect(),
        notice: String::new(),
        ..second_run
    }
}

const LOOP_AFTER_MS: f64 = 3800.0;

pub fn session() -> SessionConfig<GraphState, GraphAction> {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    config.hold_while(is_running)
}
