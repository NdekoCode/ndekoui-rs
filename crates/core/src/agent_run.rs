//! The shape of an agent run every AI view reads: its agents, plan, tool
//! calls, approvals and usage, a small store fed the run's events from any
//! backend, and the formats of its times, tokens and costs, as
//! `registry/ndeko/lib/agent-run.ts` defines them.
//!
//! Times are milliseconds since the epoch, as `Date.now()` returns them, and
//! counts are numbers as JavaScript keeps them.

use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError, Weak};

use crate::js::{js_number, js_round, js_to_fixed};
use crate::json::{JsonObject, JsonValue};
use crate::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

/// One of the theme's five series colours, `--series-1` to `--series-5`:
/// the colour of an agent, a lane or a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SeriesSlot {
    #[default]
    One,
    Two,
    Three,
    Four,
    Five,
}

impl SeriesSlot {
    /// The slot's number, 1 to 5.
    pub const fn number(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
        }
    }
}

/// `seriesColorOf`: the CSS colour of a series slot, for dots, lanes, lines
/// and `--chip`.
pub const fn series_color_of(slot: SeriesSlot) -> &'static str {
    match slot {
        SeriesSlot::One => "var(--series-1)",
        SeriesSlot::Two => "var(--series-2)",
        SeriesSlot::Three => "var(--series-3)",
        SeriesSlot::Four => "var(--series-4)",
        SeriesSlot::Five => "var(--series-5)",
    }
}

/// Where a run stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RunStatus {
    #[default]
    Idle,
    Running,
    /// Held until someone answers an approval.
    Waiting,
    Done,
    Failed,
    Cancelled,
}

impl RunStatus {
    /// The status as ndekoui writes it: `running`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Where an agent stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AgentStatus {
    #[default]
    Idle,
    Running,
    Waiting,
    Done,
    Failed,
}

impl AgentStatus {
    /// The status as ndekoui writes it: `running`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

/// Where a step of the plan stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepStatus {
    #[default]
    Upcoming,
    Running,
    Done,
    Failed,
    Skipped,
}

impl StepStatus {
    /// The status as ndekoui writes it: `upcoming`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Upcoming => "upcoming",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }
}

/// Where a tool call stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CallStatus {
    #[default]
    Queued,
    Running,
    Waiting,
    Done,
    Failed,
}

impl CallStatus {
    /// The status as ndekoui writes it: `queued`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

/// How much an approved action could break.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RiskLevel {
    #[default]
    Low,
    Medium,
    High,
}

impl RiskLevel {
    /// The level as ndekoui writes it: `high`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

/// How long an approval holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ApprovalScope {
    /// For this action only.
    #[default]
    Once,
    /// For the rest of the session.
    Session,
    Always,
}

impl ApprovalScope {
    /// The scope as ndekoui writes it: `session`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Session => "session",
            Self::Always => "always",
        }
    }
}

/// Where an approval stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ApprovalStatus {
    #[default]
    Pending,
    Approved,
    Denied,
}

impl ApprovalStatus {
    /// The status as ndekoui writes it: `pending`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Denied => "denied",
        }
    }
}

/// The answer to an approval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ApprovalDecision {
    Approved,
    Denied,
}

impl ApprovalDecision {
    /// The status the answer gives its approval.
    pub const fn status(self) -> ApprovalStatus {
        match self {
            Self::Approved => ApprovalStatus::Approved,
            Self::Denied => ApprovalStatus::Denied,
        }
    }
}

/// How a run ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RunOutcome {
    Done,
    Failed,
    Cancelled,
}

impl RunOutcome {
    /// The status the ending gives its run.
    pub const fn status(self) -> RunStatus {
        match self {
            Self::Done => RunStatus::Done,
            Self::Failed => RunStatus::Failed,
            Self::Cancelled => RunStatus::Cancelled,
        }
    }
}

/// When something started and ended, if it did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timespan {
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

/// An agent of the run. `id`, `name`, `series` and `status` are always
/// set; the rest is optional.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunAgent {
    pub id: String,
    pub name: String,
    pub series: SeriesSlot,
    pub status: AgentStatus,
    pub role: Option<String>,
    pub model: Option<String>,
    pub task: Option<String>,
    pub parent_id: Option<String>,
    pub cost_usd: Option<f64>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

impl RunAgent {
    /// When the agent started and ended.
    pub fn timespan(&self) -> Timespan {
        Timespan {
            started_at: self.started_at,
            ended_at: self.ended_at,
        }
    }
}

/// A step of the plan, with its own steps under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanStep {
    pub id: String,
    pub title: String,
    pub status: StepStatus,
    pub detail: Option<String>,
    pub substeps: Option<Vec<PlanStep>>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

impl PlanStep {
    /// When the step started and ended.
    pub fn timespan(&self) -> Timespan {
        Timespan {
            started_at: self.started_at,
            ended_at: self.ended_at,
        }
    }
}

/// A call an agent makes to a tool: what it was given and what it gave
/// back, or the error it ended on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolCall {
    pub id: String,
    pub tool: String,
    pub label: String,
    pub status: CallStatus,
    pub agent_id: Option<String>,
    pub parent_id: Option<String>,
    pub input: Option<JsonObject>,
    pub output: Option<JsonValue>,
    pub error: Option<String>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

impl ToolCall {
    /// When the call started and ended.
    pub fn timespan(&self) -> Timespan {
        Timespan {
            started_at: self.started_at,
            ended_at: self.ended_at,
        }
    }
}

/// An action that waits for someone's approval.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApprovalRequest {
    pub id: String,
    pub title: String,
    pub risk: RiskLevel,
    pub status: ApprovalStatus,
    pub agent_id: Option<String>,
    pub detail: Option<String>,
    pub command: Option<String>,
    pub scope: Option<ApprovalScope>,
    pub requested_at: Option<f64>,
    pub resolved_at: Option<f64>,
}

/// The tokens and money a run has used, and how full its context is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunUsage {
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub cost_usd: f64,
    pub context_tokens: f64,
    pub context_limit: f64,
}

/// The context a run holds when nothing says otherwise.
const DEFAULT_CONTEXT_LIMIT: f64 = 200_000.0;

impl Default for RunUsage {
    /// Nothing used yet, in a context of 200,000 tokens.
    fn default() -> Self {
        Self {
            input_tokens: 0.0,
            output_tokens: 0.0,
            cost_usd: 0.0,
            context_tokens: 0.0,
            context_limit: DEFAULT_CONTEXT_LIMIT,
        }
    }
}

/// A run as it stands: what every agent view draws.
#[derive(Clone, Debug, PartialEq)]
pub struct RunSnapshot {
    pub id: String,
    pub title: String,
    pub status: RunStatus,
    pub agents: Vec<RunAgent>,
    pub plan: Vec<PlanStep>,
    pub calls: Vec<ToolCall>,
    pub approvals: Vec<ApprovalRequest>,
    pub usage: RunUsage,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

impl Default for RunSnapshot {
    /// `emptyRun()`: an idle run called "Run", with nothing in it yet. Set
    /// the fields `emptyRun` takes with `..RunSnapshot::default()`.
    fn default() -> Self {
        Self {
            id: "run".to_string(),
            title: "Run".to_string(),
            status: RunStatus::Idle,
            agents: Vec::new(),
            plan: Vec::new(),
            calls: Vec::new(),
            approvals: Vec::new(),
            usage: RunUsage::default(),
            started_at: None,
            ended_at: None,
        }
    }
}

impl RunSnapshot {
    /// When the run started and ended.
    pub fn timespan(&self) -> Timespan {
        Timespan {
            started_at: self.started_at,
            ended_at: self.ended_at,
        }
    }
}

/// The fields an `agent.updated` event sets; a field left at `None` keeps
/// its value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunAgentPatch {
    pub id: Option<String>,
    pub name: Option<String>,
    pub series: Option<SeriesSlot>,
    pub status: Option<AgentStatus>,
    pub role: Option<String>,
    pub model: Option<String>,
    pub task: Option<String>,
    pub parent_id: Option<String>,
    pub cost_usd: Option<f64>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

/// The fields a `step.updated` event sets; a field left at `None` keeps its
/// value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanStepPatch {
    pub id: Option<String>,
    pub title: Option<String>,
    pub status: Option<StepStatus>,
    pub detail: Option<String>,
    pub substeps: Option<Vec<PlanStep>>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

/// The fields a `call.updated` event sets; a field left at `None` keeps its
/// value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolCallPatch {
    pub id: Option<String>,
    pub tool: Option<String>,
    pub label: Option<String>,
    pub status: Option<CallStatus>,
    pub agent_id: Option<String>,
    pub parent_id: Option<String>,
    pub input: Option<JsonObject>,
    pub output: Option<JsonValue>,
    pub error: Option<String>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

/// What a `usage.added` event adds to the run's usage; a count left at
/// `None` adds nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AddedUsage {
    pub input_tokens: Option<f64>,
    pub output_tokens: Option<f64>,
    pub cost_usd: Option<f64>,
    pub context_tokens: Option<f64>,
}

/// Something that happened in a run, as a backend reports it.
#[derive(Clone, Debug, PartialEq)]
pub enum RunEvent {
    /// `run.started`, with a new title or the one the run has.
    RunStarted { title: Option<String> },
    /// `run.finished`.
    RunFinished(RunOutcome),
    /// `agent.added`.
    AgentAdded(RunAgent),
    /// `agent.updated`: the agents with this id take the patch.
    AgentUpdated { id: String, patch: RunAgentPatch },
    /// `plan.set`: the plan becomes these steps.
    PlanSet(Vec<PlanStep>),
    /// `step.updated`: the steps with this id, at any depth, take the patch.
    StepUpdated { id: String, patch: PlanStepPatch },
    /// `call.started`.
    CallStarted(ToolCall),
    /// `call.updated`: the calls with this id take the patch.
    CallUpdated { id: String, patch: ToolCallPatch },
    /// `approval.requested`: a running run waits for it.
    ApprovalRequested(ApprovalRequest),
    /// `approval.resolved`: the approvals with this id take the decision,
    /// and the scope when one is given.
    ApprovalResolved {
        id: String,
        decision: ApprovalDecision,
        scope: Option<ApprovalScope>,
    },
    /// `usage.added`.
    UsageAdded(AddedUsage),
    /// `reset`: the run becomes this snapshot.
    Reset(RunSnapshot),
}

/// `reduceRun`: the run after `event`. The times the event leaves out are
/// stamped with `now`.
pub fn reduce_run(snapshot: RunSnapshot, event: RunEvent, now: f64) -> RunSnapshot {
    let mut run = snapshot;
    match event {
        RunEvent::Reset(snapshot) => return snapshot,
        RunEvent::RunStarted { title } => start_run(&mut run, title, now),
        RunEvent::RunFinished(outcome) => finish_run(&mut run, outcome, now),
        RunEvent::AgentAdded(agent) => run.agents.push(agent),
        RunEvent::AgentUpdated { id, patch } => update_agents(&mut run, &id, patch, now),
        RunEvent::PlanSet(steps) => run.plan = steps,
        RunEvent::StepUpdated { id, patch } => {
            let stamped = stamped_step_patch(patch, now);
            update_steps(&mut run.plan, &id, &stamped);
        }
        RunEvent::CallStarted(call) => start_call(&mut run, call, now),
        RunEvent::CallUpdated { id, patch } => update_calls(&mut run, &id, patch, now),
        RunEvent::ApprovalRequested(approval) => request_approval(&mut run, approval, now),
        RunEvent::ApprovalResolved {
            id,
            decision,
            scope,
        } => resolve_approvals(&mut run, &id, decision, scope, now),
        RunEvent::UsageAdded(added) => add_usage(&mut run.usage, added),
    }
    run
}

fn start_run(run: &mut RunSnapshot, title: Option<String>, now: f64) {
    if let Some(title) = title {
        run.title = title;
    }
    run.status = RunStatus::Running;
    run.started_at = Some(now);
}

fn finish_run(run: &mut RunSnapshot, outcome: RunOutcome, now: f64) {
    run.status = outcome.status();
    run.ended_at = Some(now);
}

/// Whether a status, by its name, ends what it times: done, failed or
/// skipped.
fn is_finished_status(name: &str) -> bool {
    let is_done = name == "done";
    let is_failed = name == "failed";
    let is_skipped = name == "skipped";
    is_done || is_failed || is_skipped
}

/// Stamps the times a change leaves out: the start of one that sets its
/// item running, the end of one that finishes it.
fn stamp_times(
    status: Option<&'static str>,
    started_at: &mut Option<f64>,
    ended_at: &mut Option<f64>,
    now: f64,
) {
    let is_starting = status == Some("running");
    let needs_start = is_starting && started_at.is_none();
    if needs_start {
        *started_at = Some(now);
    }
    let status_name = status.unwrap_or_default();
    let is_ending = is_finished_status(status_name);
    let needs_end = is_ending && ended_at.is_none();
    if needs_end {
        *ended_at = Some(now);
    }
}

/// Sets `field` to `value`, when there is one.
fn set_from<T>(field: &mut T, value: Option<T>) {
    let Some(value) = value else {
        return;
    };
    *field = value;
}

/// Sets an optional `field` to `value`, when there is one.
fn set_optional_from<T>(field: &mut Option<T>, value: Option<T>) {
    let has_value = value.is_some();
    if has_value {
        *field = value;
    }
}

fn update_agents(run: &mut RunSnapshot, id: &str, patch: RunAgentPatch, now: f64) {
    let mut stamped = patch;
    let status = stamped.status.map(AgentStatus::name);
    stamp_times(status, &mut stamped.started_at, &mut stamped.ended_at, now);
    for agent in run.agents.iter_mut() {
        let is_target = agent.id == id;
        if is_target {
            patch_agent(agent, stamped.clone());
        }
    }
}

fn patch_agent(agent: &mut RunAgent, patch: RunAgentPatch) {
    set_from(&mut agent.id, patch.id);
    set_from(&mut agent.name, patch.name);
    set_from(&mut agent.series, patch.series);
    set_from(&mut agent.status, patch.status);
    set_optional_from(&mut agent.role, patch.role);
    set_optional_from(&mut agent.model, patch.model);
    set_optional_from(&mut agent.task, patch.task);
    set_optional_from(&mut agent.parent_id, patch.parent_id);
    set_optional_from(&mut agent.cost_usd, patch.cost_usd);
    set_optional_from(&mut agent.started_at, patch.started_at);
    set_optional_from(&mut agent.ended_at, patch.ended_at);
}

fn stamped_step_patch(patch: PlanStepPatch, now: f64) -> PlanStepPatch {
    let mut stamped = patch;
    let status = stamped.status.map(StepStatus::name);
    stamp_times(status, &mut stamped.started_at, &mut stamped.ended_at, now);
    stamped
}

/// Patches the steps with `id`, looking under each other step. A patched
/// step's own steps are not searched: the patch decides them.
fn update_steps(steps: &mut [PlanStep], id: &str, patch: &PlanStepPatch) {
    for step in steps.iter_mut() {
        let is_target = step.id == id;
        if is_target {
            patch_step(step, patch.clone());
            continue;
        }
        let Some(substeps) = step.substeps.as_mut() else {
            continue;
        };
        update_steps(substeps, id, patch);
    }
}

fn patch_step(step: &mut PlanStep, patch: PlanStepPatch) {
    set_from(&mut step.id, patch.id);
    set_from(&mut step.title, patch.title);
    set_from(&mut step.status, patch.status);
    set_optional_from(&mut step.detail, patch.detail);
    set_optional_from(&mut step.substeps, patch.substeps);
    set_optional_from(&mut step.started_at, patch.started_at);
    set_optional_from(&mut step.ended_at, patch.ended_at);
}

fn start_call(run: &mut RunSnapshot, call: ToolCall, now: f64) {
    let mut stamped = call;
    let status = Some(stamped.status.name());
    stamp_times(status, &mut stamped.started_at, &mut stamped.ended_at, now);
    run.calls.push(stamped);
}

fn update_calls(run: &mut RunSnapshot, id: &str, patch: ToolCallPatch, now: f64) {
    let mut stamped = patch;
    let status = stamped.status.map(CallStatus::name);
    stamp_times(status, &mut stamped.started_at, &mut stamped.ended_at, now);
    for call in run.calls.iter_mut() {
        let is_target = call.id == id;
        if is_target {
            patch_call(call, stamped.clone());
        }
    }
}

fn patch_call(call: &mut ToolCall, patch: ToolCallPatch) {
    set_from(&mut call.id, patch.id);
    set_from(&mut call.tool, patch.tool);
    set_from(&mut call.label, patch.label);
    set_from(&mut call.status, patch.status);
    set_optional_from(&mut call.agent_id, patch.agent_id);
    set_optional_from(&mut call.parent_id, patch.parent_id);
    set_optional_from(&mut call.input, patch.input);
    set_optional_from(&mut call.output, patch.output);
    set_optional_from(&mut call.error, patch.error);
    set_optional_from(&mut call.started_at, patch.started_at);
    set_optional_from(&mut call.ended_at, patch.ended_at);
}

fn request_approval(run: &mut RunSnapshot, approval: ApprovalRequest, now: f64) {
    let mut requested = approval;
    let has_request_time = requested.requested_at.is_some();
    if !has_request_time {
        requested.requested_at = Some(now);
    }
    run.approvals.push(requested);
    let is_running = run.status == RunStatus::Running;
    if is_running {
        run.status = RunStatus::Waiting;
    }
}

fn resolve_approvals(
    run: &mut RunSnapshot,
    id: &str,
    decision: ApprovalDecision,
    scope: Option<ApprovalScope>,
    now: f64,
) {
    for approval in run.approvals.iter_mut() {
        let is_target = approval.id == id;
        if !is_target {
            continue;
        }
        approval.status = decision.status();
        set_optional_from(&mut approval.scope, scope);
        approval.resolved_at = Some(now);
    }
    run.status = status_after_approval(run.status, &run.approvals);
}

fn has_pending_approval(approvals: &[ApprovalRequest]) -> bool {
    approvals
        .iter()
        .any(|approval| approval.status == ApprovalStatus::Pending)
}

/// A waiting run runs again once no approval is pending; any other run
/// keeps its status.
fn status_after_approval(status: RunStatus, approvals: &[ApprovalRequest]) -> RunStatus {
    let is_waiting = status == RunStatus::Waiting;
    if !is_waiting {
        return status;
    }
    let is_still_waiting = has_pending_approval(approvals);
    if is_still_waiting {
        return RunStatus::Waiting;
    }
    RunStatus::Running
}

fn plus(total: f64, amount: Option<f64>) -> f64 {
    let added = amount.unwrap_or_default();
    total + added
}

/// `Math.min` of two numbers: NaN when either is NaN.
fn smaller_of(first: f64, second: f64) -> f64 {
    let has_nan = first.is_nan() || second.is_nan();
    if has_nan {
        return f64::NAN;
    }
    first.min(second)
}

/// Adds `added` to `usage`, the context never filling past its limit.
fn add_usage(usage: &mut RunUsage, added: AddedUsage) {
    let context_tokens = plus(usage.context_tokens, added.context_tokens);
    let capped_context = smaller_of(context_tokens, usage.context_limit);
    usage.input_tokens = plus(usage.input_tokens, added.input_tokens);
    usage.output_tokens = plus(usage.output_tokens, added.output_tokens);
    usage.cost_usd = plus(usage.cost_usd, added.cost_usd);
    usage.context_tokens = capped_context;
}

/// Reads the time in milliseconds since the epoch, as `Date.now()` does.
pub type Clock = fn() -> f64;

type Listener = Arc<dyn Fn() + Send + Sync>;

struct StoreState {
    snapshot: RunSnapshot,
    /// Each listener under the number it was given, in the order they came.
    listeners: Vec<(u64, Listener)>,
    next_listener: u64,
}

/// The store `createRunStore` makes: one run every agent view can read, fed
/// the events of any backend. Its clones share the run.
#[derive(Clone)]
pub struct RunStore {
    shared: Arc<Mutex<StoreState>>,
    clock: Clock,
}

impl RunStore {
    /// A store that starts at `initial` and stamps each event with the time
    /// `clock` reads.
    pub fn new(initial: RunSnapshot, clock: Clock) -> Self {
        let state = StoreState {
            snapshot: initial,
            listeners: Vec::new(),
            next_listener: 0,
        };
        Self {
            shared: Arc::new(Mutex::new(state)),
            clock,
        }
    }

    /// `getSnapshot`: the run as it stands.
    pub fn snapshot(&self) -> RunSnapshot {
        let state = self.locked();
        state.snapshot.clone()
    }

    /// `subscribe`: calls `listener` after each event, until the function
    /// it returns is called.
    pub fn subscribe(
        &self,
        listener: impl Fn() + Send + Sync + 'static,
    ) -> impl FnOnce() + Send + Sync + 'static {
        let number = self.add_listener(Arc::new(listener));
        let shared = Arc::downgrade(&self.shared);
        move || remove_listener(&shared, number)
    }

    /// `dispatch`: applies `event` at the clock's time, then calls every
    /// listener.
    pub fn dispatch(&self, event: RunEvent) {
        let now = (self.clock)();
        self.apply(event, now);
        self.notify();
    }

    fn locked(&self) -> MutexGuard<'_, StoreState> {
        let lock = self.shared.lock();
        lock.unwrap_or_else(PoisonError::into_inner)
    }

    fn add_listener(&self, listener: Listener) -> u64 {
        let mut state = self.locked();
        let number = state.next_listener;
        state.next_listener += 1;
        state.listeners.push((number, listener));
        number
    }

    fn apply(&self, event: RunEvent, now: f64) {
        let mut state = self.locked();
        let current = std::mem::take(&mut state.snapshot);
        state.snapshot = reduce_run(current, event, now);
    }

    /// Calls each listener in the order they came, as a `Set` of them runs:
    /// one removed on the way is skipped, one added on the way is called.
    fn notify(&self) {
        let mut last_called = None;
        loop {
            let next = self.listener_after(last_called);
            let Some((number, listener)) = next else {
                break;
            };
            last_called = Some(number);
            listener();
        }
    }

    fn listener_after(&self, last_called: Option<u64>) -> Option<(u64, Listener)> {
        let state = self.locked();
        let next = state
            .listeners
            .iter()
            .find(|(number, _)| comes_after(*number, last_called));
        next.cloned()
    }
}

fn comes_after(number: u64, last_called: Option<u64>) -> bool {
    let Some(last_called) = last_called else {
        return true;
    };
    number > last_called
}

fn remove_listener(shared: &Weak<Mutex<StoreState>>, number: u64) {
    let Some(shared) = shared.upgrade() else {
        return;
    };
    let lock = shared.lock();
    let mut state = lock.unwrap_or_else(PoisonError::into_inner);
    state.listeners.retain(|(other, _)| *other != number);
}

/// `pendingApprovalsOf`: the approvals still waiting for an answer.
pub fn pending_approvals_of(snapshot: &RunSnapshot) -> Vec<&ApprovalRequest> {
    let pending = snapshot
        .approvals
        .iter()
        .filter(|approval| approval.status == ApprovalStatus::Pending);
    pending.collect()
}

/// `Math.max(0, value)`: never below zero, and NaN stays NaN.
fn at_least_zero(value: f64) -> f64 {
    let is_positive = value > 0.0;
    if is_positive {
        return value;
    }
    if value.is_nan() {
        return f64::NAN;
    }
    0.0
}

/// `elapsedOf`: how long `item` has run by `now`, or ran once it ended:
/// nothing before it starts, and never less than nothing.
pub fn elapsed_of(item: Timespan, now: f64) -> f64 {
    let Some(started_at) = item.started_at else {
        return 0.0;
    };
    let end = item.ended_at.unwrap_or(now);
    let elapsed = end - started_at;
    at_least_zero(elapsed)
}

/// Below ten seconds, a duration keeps a tenth: 4.2s.
const TENTHS_BELOW_SECONDS: f64 = 10.0;
const MILLISECONDS_IN_SECOND: f64 = 1000.0;
const SECONDS_IN_MINUTE: f64 = 60.0;
const MINUTES_IN_HOUR: f64 = 60.0;

/// `formatDuration`: 0.4s, 4.2s, 42s, 1m 04s, 1h 02m.
pub fn format_duration(milliseconds: f64) -> String {
    let seconds = milliseconds / MILLISECONDS_IN_SECOND;
    let keeps_tenths = seconds < TENTHS_BELOW_SECONDS;
    if keeps_tenths {
        let written = js_to_fixed(seconds, 1);
        return format!("{written}s");
    }
    let is_under_a_minute = seconds < SECONDS_IN_MINUTE;
    if is_under_a_minute {
        let whole_seconds = seconds.floor();
        let written = js_number(whole_seconds);
        return format!("{written}s");
    }
    let exact_minutes = seconds / SECONDS_IN_MINUTE;
    let minutes = exact_minutes.floor();
    let is_under_an_hour = minutes < MINUTES_IN_HOUR;
    if is_under_an_hour {
        let exact_rest = seconds % SECONDS_IN_MINUTE;
        let rest_seconds = exact_rest.floor();
        let padded_seconds = padded_to_two(rest_seconds);
        let written_minutes = js_number(minutes);
        return format!("{written_minutes}m {padded_seconds}s");
    }
    let exact_hours = minutes / MINUTES_IN_HOUR;
    let hours = exact_hours.floor();
    let rest_minutes = minutes % MINUTES_IN_HOUR;
    let padded_minutes = padded_to_two(rest_minutes);
    let written_hours = js_number(hours);
    format!("{written_hours}h {padded_minutes}m")
}

/// `String(value).padStart(2, '0')`.
fn padded_to_two(value: f64) -> String {
    let written = js_number(value);
    format!("{written:0>2}")
}

const TOKENS_IN_THOUSAND: f64 = 1000.0;
/// Below ten thousand, a count keeps a tenth of a thousand: 4.2k.
const TENTHS_BELOW_TOKENS: f64 = 10_000.0;
const TOKENS_IN_MILLION: f64 = 1_000_000.0;

/// `formatTokens`: 940, 4.2k, 42k, 1.2M.
pub fn format_tokens(count: f64) -> String {
    let is_under_a_thousand = count < TOKENS_IN_THOUSAND;
    if is_under_a_thousand {
        let rounded = js_round(count);
        return js_number(rounded);
    }
    let thousands = count / TOKENS_IN_THOUSAND;
    let keeps_tenths = count < TENTHS_BELOW_TOKENS;
    if keeps_tenths {
        let written = js_to_fixed(thousands, 1);
        return format!("{written}k");
    }
    let is_under_a_million = count < TOKENS_IN_MILLION;
    if is_under_a_million {
        let rounded = js_round(thousands);
        let written = js_number(rounded);
        return format!("{written}k");
    }
    let millions = count / TOKENS_IN_MILLION;
    let written = js_to_fixed(millions, 1);
    format!("{written}M")
}

/// A dollar amount with `fraction_digits` digits after the point.
fn cost_format_with(fraction_digits: u8) -> NumberFormat {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        minimum_fraction_digits: Some(fraction_digits),
        maximum_fraction_digits: Some(fraction_digits),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    format.expect("a cost keeps two or three fraction digits, within Intl's range")
}

static SMALL_COST: LazyLock<NumberFormat> = LazyLock::new(|| cost_format_with(3));

static LARGE_COST: LazyLock<NumberFormat> = LazyLock::new(|| cost_format_with(2));

/// `formatCost`: $0.042 under a dollar, $12.40 from a dollar on.
pub fn format_cost(usd: f64) -> String {
    let is_small = usd < 1.0;
    if is_small {
        return SMALL_COST.format(usd);
    }
    LARGE_COST.format(usd)
}
