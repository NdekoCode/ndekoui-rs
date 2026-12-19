use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{
    AgentConfig, DEMO_INSTRUCTIONS, DEMO_QUESTION, FIRST_FILES, INSTRUCTIONS_LIMIT, KnowledgeFile,
    LIVE_INSTRUCTIONS, LIVE_VERSION, ModelId, REPLY_WITH_REFUND, REPLY_WITHOUT_ORDERS,
    REPLY_WITHOUT_REFUND, SAMPLE_COUNT, SAMPLE_FILES, SAMPLES, Sample, TOOLS, ToolId, ToolSwitches,
    live_config, model_of,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Configure,
    Test,
}

impl View {
    /// The value the view switch gives this view.
    pub fn value(self) -> &'static str {
        match self {
            View::Configure => "configure",
            View::Test => "test",
        }
    }
}

/// The view the switch value `value` names.
pub fn view_of(value: &str) -> Option<View> {
    match value {
        "configure" => Some(View::Configure),
        "test" => Some(View::Test),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveFile {
    pub id: &'static str,
    pub name: &'static str,
    pub size: &'static str,
    /// From 0 to 100 while it uploads; 100 once it is indexed.
    pub progress: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnRole {
    Person,
    Agent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatTurn {
    pub id: usize,
    pub role: TurnRole,
    pub text: String,
    /// The tool the agent used before it answered.
    pub tool: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleStatus {
    Queued,
    Running,
    Pass,
    Fail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublishStatus {
    Idle,
    Pending,
    Failed,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuilderState {
    /// What the live version runs with: the draft is compared with it.
    live: AgentConfig,
    pub live_version: u32,
    pub name: String,
    pub view: View,
    pub model_id: ModelId,
    pub instructions: String,
    pub tools: ToolSwitches,
    pub files: Vec<LiveFile>,
    pub draft: String,
    pub turns: Vec<ChatTurn>,
    pub is_answering: bool,
    pub is_review_open: bool,
    pub samples: [SampleStatus; SAMPLE_COUNT],
    pub publish: PublishStatus,
    attempts: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuilderAction {
    Named(String),
    View(View),
    Model(ModelId),
    Instructed(String),
    ToolSet { id: ToolId, is_on: bool },
    FileAdded,
    FileProgress { id: &'static str, progress: u32 },
    FileRemoved(&'static str),
    ChatTyped(String),
    ChatSent,
    Answered,
    ReviewOpened,
    ReviewClosed,
    SampleRan,
    Publish,
    PublishSettled,
}

type Step = SessionStep<BuilderState, BuilderAction>;

const QUEUED: [SampleStatus; SAMPLE_COUNT] = [SampleStatus::Queued; SAMPLE_COUNT];

fn live_file_of(file: &KnowledgeFile, progress: u32) -> LiveFile {
    LiveFile {
        id: file.id,
        name: file.name,
        size: file.size,
        progress,
    }
}

fn indexed_of(file: &KnowledgeFile) -> LiveFile {
    live_file_of(file, 100)
}

fn initial() -> BuilderState {
    let live = live_config();
    let files = FIRST_FILES.iter().map(indexed_of).collect();
    BuilderState {
        live_version: LIVE_VERSION,
        name: live.name.clone(),
        view: View::Configure,
        model_id: live.model_id,
        instructions: live.instructions.clone(),
        tools: live.tools,
        files,
        draft: String::new(),
        turns: Vec::new(),
        is_answering: false,
        is_review_open: false,
        samples: QUEUED,
        publish: PublishStatus::Idle,
        attempts: 0,
        live,
    }
}

pub fn is_indexed(file: &LiveFile) -> bool {
    file.progress >= 100
}

fn is_added(state: &BuilderState, sample: &KnowledgeFile) -> bool {
    state.files.iter().any(|file| file.id == sample.id)
}

/// The next sample file Add a file brings in, none once both are in.
pub fn next_sample_file_of(state: &BuilderState) -> Option<KnowledgeFile> {
    let next = SAMPLE_FILES.iter().find(|sample| !is_added(state, sample));
    next.copied()
}

fn on_off_of(is_on: bool) -> &'static str {
    if is_on {
        return "on";
    }
    "off"
}

fn files_word_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 file");
    }
    format!("{count} files")
}

fn instruction_change_of(before: &str, after: &str) -> String {
    let before_count = before.chars().count();
    let after_count = after.chars().count();
    if after_count > before_count {
        let added = after_count - before_count;
        return format!("Instructions: {added} characters added");
    }
    if after_count < before_count {
        let removed = before_count - after_count;
        return format!("Instructions: {removed} characters removed");
    }
    String::from("Instructions: reworded")
}

fn file_changes_of(before: &[&'static str], files: &[LiveFile]) -> Vec<String> {
    let after: Vec<&'static str> = files.iter().map(|file| file.id).collect();
    let added = after.iter().filter(|&&id| !before.contains(&id)).count();
    let removed = before.iter().filter(|&&id| !after.contains(&id)).count();
    let mut changes = Vec::new();
    if added > 0 {
        let word = files_word_of(added);
        changes.push(format!("Knowledge: {word} added"));
    }
    if removed > 0 {
        let word = files_word_of(removed);
        changes.push(format!("Knowledge: {word} removed"));
    }
    changes
}

/// What the draft changes against the live version, one short line per
/// change.
pub fn changes_of(state: &BuilderState) -> Vec<String> {
    let live = &state.live;
    let mut changes = Vec::new();
    let name = state.name.trim();
    if name != live.name {
        changes.push(format!("Name: {name}"));
    }
    if state.model_id != live.model_id {
        let before = model_of(live.model_id).name;
        let after = model_of(state.model_id).name;
        changes.push(format!("Model: {before} to {after}"));
    }
    if state.instructions != live.instructions {
        let change = instruction_change_of(&live.instructions, &state.instructions);
        changes.push(change);
    }
    for tool in &TOOLS {
        let is_on = state.tools.is_on(tool.id);
        let was_on = live.tools.is_on(tool.id);
        if is_on != was_on {
            let word = on_off_of(is_on);
            changes.push(format!("{}: switched {word}", tool.name));
        }
    }
    let file_changes = file_changes_of(&live.file_ids, &state.files);
    changes.extend(file_changes);
    changes
}

/// A sample without a needed tool always has what it needs.
fn has_tool_for(sample: &Sample, tools: ToolSwitches) -> bool {
    let Some(needed) = sample.needs else {
        return true;
    };
    tools.is_on(needed)
}

/// A sample passes when the agent has the tool the prompt needs.
fn result_of(sample: &Sample, tools: ToolSwitches) -> SampleStatus {
    if has_tool_for(sample, tools) {
        return SampleStatus::Pass;
    }
    SampleStatus::Fail
}

fn has_settled(status: &SampleStatus) -> bool {
    let has_passed = *status == SampleStatus::Pass;
    let has_failed = *status == SampleStatus::Fail;
    has_passed || has_failed
}

fn have_samples_run(state: &BuilderState) -> bool {
    state.samples.iter().all(has_settled)
}

/// One tick of the sample run: the running sample gets its result and the
/// next one starts.
fn sample_ran(state: &BuilderState) -> BuilderState {
    if !state.is_review_open {
        return state.clone();
    }
    let mut samples = state.samples;
    let running = samples
        .iter()
        .position(|status| *status == SampleStatus::Running);
    if let Some(index) = running {
        samples[index] = result_of(&SAMPLES[index], state.tools);
    }
    let next = samples
        .iter()
        .position(|status| *status == SampleStatus::Queued);
    if let Some(index) = next {
        samples[index] = SampleStatus::Running;
    }
    BuilderState {
        samples,
        ..state.clone()
    }
}

fn agent_turn(id: usize, text: &str, tool: Option<&'static str>) -> ChatTurn {
    ChatTurn {
        id,
        role: TurnRole::Agent,
        text: text.to_string(),
        tool,
    }
}

fn reply_of(tools: ToolSwitches, id: usize) -> ChatTurn {
    if !tools.is_on(ToolId::Orders) {
        return agent_turn(id, REPLY_WITHOUT_ORDERS, None);
    }
    if !tools.is_on(ToolId::Refunds) {
        let tool = Some("Looked up order SB-20418");
        return agent_turn(id, REPLY_WITHOUT_REFUND, tool);
    }
    let tool = Some("Looked up order SB-20418, refunded $18.90");
    agent_turn(id, REPLY_WITH_REFUND, tool)
}

fn chat_sent(state: &BuilderState) -> BuilderState {
    let text = state.draft.trim();
    let has_text = !text.is_empty();
    let can_send = has_text && !state.is_answering;
    if !can_send {
        return state.clone();
    }
    let turn = ChatTurn {
        id: state.turns.len(),
        role: TurnRole::Person,
        text: text.to_string(),
        tool: None,
    };
    let mut next = state.clone();
    next.draft = String::new();
    next.turns.push(turn);
    next.is_answering = true;
    next
}

fn answered(state: &BuilderState) -> BuilderState {
    if !state.is_answering {
        return state.clone();
    }
    let turn = reply_of(state.tools, state.turns.len());
    let mut next = state.clone();
    next.turns.push(turn);
    next.is_answering = false;
    next
}

fn instructed(state: &BuilderState, text: &str) -> BuilderState {
    let kept = text.chars().take(INSTRUCTIONS_LIMIT).collect();
    BuilderState {
        instructions: kept,
        ..state.clone()
    }
}

fn file_added(state: &BuilderState) -> BuilderState {
    let Some(sample) = next_sample_file_of(state) else {
        return state.clone();
    };
    let mut next = state.clone();
    next.files.push(live_file_of(&sample, 0));
    next
}

fn file_progress(state: &BuilderState, id: &str, progress: u32) -> BuilderState {
    let mut next = state.clone();
    for file in &mut next.files {
        let is_file = file.id == id;
        let is_ahead = progress > file.progress;
        if is_file && is_ahead {
            file.progress = progress;
        }
    }
    next
}

fn file_removed(state: &BuilderState, id: &str) -> BuilderState {
    let mut next = state.clone();
    next.files.retain(|file| file.id != id);
    next
}

/// Publish waits for a change, an open review and every sample's result.
pub fn can_publish(state: &BuilderState) -> bool {
    let has_changes = !changes_of(state).is_empty();
    let has_run = have_samples_run(state);
    let is_ready = state.is_review_open && has_run;
    has_changes && is_ready
}

fn publish(state: &BuilderState) -> BuilderState {
    let is_idle = state.publish == PublishStatus::Idle;
    let has_failed = state.publish == PublishStatus::Failed;
    let can_start = is_idle || has_failed;
    if !can_start {
        return state.clone();
    }
    if !can_publish(state) {
        return state.clone();
    }
    let mut next = state.clone();
    next.publish = PublishStatus::Pending;
    next.attempts += 1;
    next
}

fn live_config_of(state: &BuilderState) -> AgentConfig {
    let file_ids = state.files.iter().map(|file| file.id).collect();
    AgentConfig {
        name: state.name.trim().to_string(),
        model_id: state.model_id,
        instructions: state.instructions.clone(),
        tools: state.tools,
        file_ids,
    }
}

/// The first attempt of a session fails, so the retry can be seen; the
/// next one goes through.
fn publish_settled(state: &BuilderState) -> BuilderState {
    if state.publish != PublishStatus::Pending {
        return state.clone();
    }
    let mut next = state.clone();
    if state.attempts == 1 {
        next.publish = PublishStatus::Failed;
        return next;
    }
    next.publish = PublishStatus::Done;
    next.live = live_config_of(state);
    next.live_version += 1;
    next
}

fn review_opened(state: &BuilderState) -> BuilderState {
    let is_busy = state.publish == PublishStatus::Pending;
    let is_open = state.is_review_open;
    if is_open || is_busy {
        return state.clone();
    }
    let mut next = state.clone();
    next.is_review_open = true;
    next.samples = QUEUED;
    next.publish = PublishStatus::Idle;
    next
}

fn review_closed(state: &BuilderState) -> BuilderState {
    if state.publish == PublishStatus::Pending {
        return state.clone();
    }
    let mut next = state.clone();
    next.is_review_open = false;
    next
}

fn reducer(state: &BuilderState, action: &BuilderAction) -> BuilderState {
    match action {
        BuilderAction::Named(text) => BuilderState {
            name: text.clone(),
            ..state.clone()
        },
        BuilderAction::View(view) => BuilderState {
            view: *view,
            ..state.clone()
        },
        BuilderAction::Model(id) => BuilderState {
            model_id: *id,
            ..state.clone()
        },
        BuilderAction::Instructed(text) => instructed(state, text),
        BuilderAction::ToolSet { id, is_on } => BuilderState {
            tools: state.tools.with(*id, *is_on),
            ..state.clone()
        },
        BuilderAction::FileAdded => file_added(state),
        BuilderAction::FileProgress { id, progress } => file_progress(state, id, *progress),
        BuilderAction::FileRemoved(id) => file_removed(state, id),
        BuilderAction::ChatTyped(text) => BuilderState {
            draft: text.clone(),
            ..state.clone()
        },
        BuilderAction::ChatSent => chat_sent(state),
        BuilderAction::Answered => answered(state),
        BuilderAction::ReviewOpened => review_opened(state),
        BuilderAction::ReviewClosed => review_closed(state),
        BuilderAction::SampleRan => sample_ran(state),
        BuilderAction::Publish => publish(state),
        BuilderAction::PublishSettled => publish_settled(state),
    }
}

const CHUNK: usize = 4;

fn delay_of_chunk(index: usize, start_after: f64) -> f64 {
    if index == 0 {
        return start_after;
    }
    60.0
}

/// The demonstration types from what the field holds to the full text, a
/// few characters at a time.
fn typing_steps(
    from: &str,
    to: &str,
    start_after: f64,
    write: fn(String) -> BuilderAction,
) -> Vec<Step> {
    let mut steps = Vec::new();
    let first = from.len() + CHUNK;
    let last = to.len() + CHUNK;
    for end in (first..last).step_by(CHUNK) {
        let kept = end.min(to.len());
        let text = to[..kept].to_string();
        let after = delay_of_chunk(steps.len(), start_after);
        let step = SessionStep::new(after, write(text)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

/// The steps an upload goes through, in percent.
pub const UPLOAD_STEPS: [u32; 3] = [35, 80, 100];

pub const UPLOAD_STEP_MS: u32 = 600;

pub const SAMPLE_MS: u32 = 800;

/// One tick starts the first sample, then one tick per result.
pub const SAMPLE_TICKS: usize = SAMPLE_COUNT + 1;

pub const ANSWER_MS: u32 = 1100;

pub const PUBLISH_MS: u32 = 1500;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 4200.0;

fn demo_step(after: f64, action: BuilderAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

fn person_step(after: f64, action: BuilderAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Person)
}

fn upload_step(progress: u32) -> Step {
    let demo_file = SAMPLE_FILES[0].id;
    let action = BuilderAction::FileProgress {
        id: demo_file,
        progress,
    };
    SessionStep::new(f64::from(UPLOAD_STEP_MS), action)
}

fn sample_tick(_tick: usize) -> Step {
    SessionStep::new(f64::from(SAMPLE_MS), BuilderAction::SampleRan)
}

fn sample_run() -> Vec<Step> {
    let ticks = (0..SAMPLE_TICKS).map(sample_tick);
    ticks.collect()
}

fn is_reviewing(state: &BuilderState) -> bool {
    state.is_review_open
}

fn has_published_once(state: &BuilderState) -> bool {
    state.attempts >= 1
}

fn has_retried(state: &BuilderState) -> bool {
    state.attempts >= 2
}

/// The instructions get a sentence, refunds switch on, the model moves up
/// and a sample file uploads.
fn editing() -> Vec<Step> {
    let mut steps = typing_steps(
        LIVE_INSTRUCTIONS,
        DEMO_INSTRUCTIONS,
        1200.0,
        BuilderAction::Instructed,
    );
    let refunds_on = BuilderAction::ToolSet {
        id: ToolId::Refunds,
        is_on: true,
    };
    steps.push(demo_step(900.0, refunds_on));
    steps.push(demo_step(
        900.0,
        BuilderAction::Model(ModelId::ClaudeSonnet),
    ));
    steps.push(demo_step(1000.0, BuilderAction::FileAdded).press("add-file"));
    for progress in UPLOAD_STEPS {
        steps.push(upload_step(progress));
    }
    steps
}

/// The draft is edited and tested in the chat, then the review runs its
/// samples and the first publish fails before the retry goes through.
fn script() -> Vec<Step> {
    let mut steps = editing();
    steps.push(demo_step(1200.0, BuilderAction::View(View::Test)));
    steps.extend(typing_steps(
        "",
        DEMO_QUESTION,
        800.0,
        BuilderAction::ChatTyped,
    ));
    steps.push(demo_step(500.0, BuilderAction::ChatSent).press("send"));
    steps.push(SessionStep::new(
        f64::from(ANSWER_MS),
        BuilderAction::Answered,
    ));
    let open_review = person_step(3600.0, BuilderAction::ReviewOpened)
        .press("review")
        .answered_when(is_reviewing);
    steps.push(open_review);
    steps.extend(sample_run());
    let first_publish = person_step(DECIDE_AFTER_MS, BuilderAction::Publish)
        .press("publish")
        .answered_when(has_published_once);
    steps.push(first_publish);
    steps.push(SessionStep::new(
        f64::from(PUBLISH_MS),
        BuilderAction::PublishSettled,
    ));
    let retry = person_step(DECIDE_AFTER_MS, BuilderAction::Publish)
        .press("publish")
        .answered_when(has_retried);
    steps.push(retry);
    steps.push(SessionStep::new(
        f64::from(PUBLISH_MS),
        BuilderAction::PublishSettled,
    ));
    steps
}

/// Under reduced motion the draft is edited and the review is open, its
/// samples run, ready to publish.
fn resting() -> BuilderState {
    let mut state = initial();
    for step in editing() {
        state = reducer(&state, &step.action);
    }
    state = reducer(&state, &BuilderAction::ReviewOpened);
    for step in sample_run() {
        state = reducer(&state, &step.action);
    }
    state
}

/// The agent builder's session.
pub fn session() -> SessionConfig<BuilderState, BuilderAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
