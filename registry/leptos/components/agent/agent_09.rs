use std::sync::OnceLock;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    FileTextIcon, FolderIcon, GlobeIcon, LifeBuoyIcon, PlusIcon, RefreshCwIcon, RotateCcwIcon,
    UploadIcon,
};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunAgent, RunEvent, RunSnapshot, ToolCall, ToolCallPatch, reduce_run,
    series_color_of,
};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::progress::{Progress, ProgressLabel};

use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::researcher;
use super::parts::relative_time::RelativeTime;

/// The sources an agent answers from, each with its sync: indexing, ready,
/// failed and retried. A source lights in the agent's colour while the
/// answer reads it.
#[component]
pub fn Agent09() -> impl IntoView {
    let timeouts = use_timeouts();
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let restart = session.restart;
    let sources = Signal::derive(move || state.with(sources_of));
    let answer = Signal::derive(move || state.with(|current| current.answer.clone()));
    let add_choices = Signal::derive(move || state.with(add_choices_of));
    let pressed_sync_id = Signal::derive(move || pressed.get().map(str::to_string));
    let spoken = Signal::derive(move || {
        let said = sources.with(|all| announcement_of(all));
        spoken_unless(is_autoplaying.get(), &said).to_string()
    });
    let spoken_answer = Signal::derive(move || {
        let all = sources.get();
        let said = answer.with(|current| answer_announcement_of(current.as_ref(), &all));
        spoken_unless(is_autoplaying.get(), &said).to_string()
    });
    let sync = Callback::new(move |source_id: String| {
        let found = sources.with_untracked(|all| {
            all.iter()
                .find(|candidate| candidate.id == source_id)
                .cloned()
        });
        let Some(source) = found else {
            return;
        };
        let job_id = next_job_id_of(&source_id);
        let chunks = synced_chunks_of(&source);
        let landed = KnowledgeAction::Synced {
            job_id: job_id.clone(),
            chunks,
        };
        act.run(KnowledgeAction::Sync { source_id, job_id });
        timeouts.schedule(move || act.run(landed), SYNC_MS);
    });
    let add = Callback::new(move |kind: SourceKind| {
        let Some(definition) = addable_of(kind) else {
            return;
        };
        let job_id = next_job_id_of(definition.id);
        act.run(KnowledgeAction::Add {
            kind,
            job_id: job_id.clone(),
        });
        for step in 1..=INDEX_STEPS {
            let event = index_event_of(&job_id, step);
            timeouts.schedule(
                move || act.run(events_of(vec![event])),
                step * INDEX_STEP_MS,
            );
        }
    });
    let start_over = Callback::new(move |_: leptos::ev::MouseEvent| {
        timeouts.clear_all();
        restart.run(());
    });
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[33.5rem] w-full max-w-[30rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <KnowledgeSources
                    sources=sources
                    on_sync=sync
                    add_choices=add_choices
                    on_add=add
                    answer=answer
                    pressed_sync_id=pressed_sync_id
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=start_over
                    class="text-muted-foreground"
                >
                    <RotateCcwIcon />
                    "Start over"
                </Button>
            </div>
            <LiveRegion message=spoken />
            <LiveRegion message=spoken_answer />
        </div>
    }
}

const CONFIRM_MS: u64 = 1600;

const MINUTE_MS: f64 = 60_000.0;

const DOCS_CHUNKS: f64 = 1820.0;

const ADDED_CHUNKS: f64 = 640.0;

/// What a re-sync of the drive finds: sixteen chunks more than before.
const DRIVE_GAIN: f64 = 16.0;

const QUESTION: &str = "Which discount applies when we order more than 500 units?";

const DRIVE_ERROR: &str = "Access to the drive expired. Retry reconnects with your account.";

const SYNC_MS: u64 = 1500;

const INDEX_STEPS: u64 = 4;

const INDEX_STEP_MS: u64 = 650;

const DRIVE_RETRY_ID: &str = "drive-2";

const DRIVE_SYNCED_CHUNKS: f64 = 2340.0 + DRIVE_GAIN;

/// The failed drive is retried by the demonstration after this long; a
/// person who took over finds it waiting.
const RETRY_AFTER_MS: f64 = 2200.0;

const LOOP_AFTER_MS: f64 = 3400.0;

const ROW_CLASS: &str = "flex items-start gap-3 rounded-lg px-2 py-2.5 transition-colors duration-300 ease-(--ease-out-strong)";

const HALO_CLASS: &str = "absolute -inset-1 rounded-[10px] shadow-[0_0_0_2px_color-mix(in_oklab,var(--lit)_55%,transparent)] transition-[opacity,scale] duration-300 ease-(--ease-out-strong)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceKind {
    File,
    Site,
    Drive,
    Helpdesk,
}

const fn kind_word_of(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::File => "Uploaded file",
        SourceKind::Site => "Docs site",
        SourceKind::Drive => "Shared drive folder",
        SourceKind::Helpdesk => "Help center",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceState {
    Queued,
    Indexing,
    Ready,
    Syncing,
    Failed,
}

/// A source the answers draw on, and its latest sync job. The job's output
/// carries `{ chunks, expected }` while it indexes.
#[derive(Clone, Debug, PartialEq)]
struct KnowledgeSource {
    id: &'static str,
    kind: SourceKind,
    name: &'static str,
    /// What it is, in a few words: "PDF, 2.4 MB", "312 pages".
    detail: &'static str,
    /// Chunks indexed at the last finished sync.
    chunks: f64,
    last_sync_at: Option<f64>,
    job: Option<ToolCall>,
}

/// An answer being written, and the sources it has read so far.
#[derive(Clone, Debug, PartialEq)]
struct SourceAnswer {
    agent: RunAgent,
    question: String,
    /// The sources the answer draws on, in the order it reached them.
    used_ids: Vec<String>,
    is_done: bool,
}

/// A way to add a source, in the Add source menu.
#[derive(Clone, Debug, PartialEq)]
struct SourceKindChoice {
    kind: SourceKind,
    label: &'static str,
    is_available: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct KnowledgeState {
    run: RunSnapshot,
    added: Vec<KnowledgeSource>,
    answer: Option<SourceAnswer>,
}

#[derive(Clone, Debug, PartialEq)]
enum KnowledgeAction {
    Events(RunBatch),
    Sync { source_id: String, job_id: String },
    Synced { job_id: String, chunks: f64 },
    Add { kind: SourceKind, job_id: String },
    Ask,
    Use(String),
    Answered,
}

type KnowledgeStep = SessionStep<KnowledgeState, KnowledgeAction>;

fn resync_labels() -> MorphLabels {
    MorphLabels::new("Re-sync", "Syncing", "Synced")
}

fn retry_labels() -> MorphLabels {
    MorphLabels::new("Retry", "Retrying", "Synced")
}

fn labels_of(is_failed: bool) -> MorphLabels {
    if is_failed {
        return retry_labels();
    }
    resync_labels()
}

fn word_of(labels: &MorphLabels, state: MorphState) -> String {
    match state {
        MorphState::Idle => labels.idle.clone(),
        MorphState::Busy => labels.busy.clone(),
        MorphState::Done => labels.done.clone(),
    }
}

fn accessible_label_of(morph_state: MorphState, is_failed: bool, name: &str) -> String {
    let labels = labels_of(is_failed);
    let word = word_of(&labels, morph_state);
    format!("{word} {name}")
}

fn morph_state_of(is_syncing: bool, is_confirming: bool) -> MorphState {
    if is_syncing {
        return MorphState::Busy;
    }
    if is_confirming {
        return MorphState::Done;
    }
    MorphState::Idle
}

/// A count as `Intl.NumberFormat('en-US')` writes it: `1,820`.
fn count_text_of(value: f64) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct JobProgress {
    chunks: f64,
    expected: Option<f64>,
}

fn number_at(members: &[(String, JsonValue)], key: &str) -> Option<f64> {
    let found = members.iter().find(|(name, _)| name == key);
    let (_, value) = found?;
    let JsonValue::Number(number) = value else {
        return None;
    };
    Some(*number)
}

fn progress_of(job: Option<&ToolCall>) -> Option<JobProgress> {
    let output = job?.output.as_ref()?;
    let JsonValue::Object(members) = output else {
        return None;
    };
    let chunks = number_at(members, "chunks")?;
    let expected = number_at(members, "expected");
    Some(JobProgress { chunks, expected })
}

fn job_status_of(source: &KnowledgeSource) -> Option<CallStatus> {
    let job = source.job.as_ref();
    job.map(|job| job.status)
}

fn source_state_of(source: &KnowledgeSource) -> SourceState {
    let has_synced = source.last_sync_at.is_some();
    let Some(status) = job_status_of(source) else {
        if has_synced {
            return SourceState::Ready;
        }
        return SourceState::Queued;
    };
    if status == CallStatus::Failed {
        return SourceState::Failed;
    }
    if status == CallStatus::Running {
        if has_synced {
            return SourceState::Syncing;
        }
        return SourceState::Indexing;
    }
    if status == CallStatus::Done {
        return SourceState::Ready;
    }
    SourceState::Queued
}

fn chunks_of(source: &KnowledgeSource) -> f64 {
    let progress = progress_of(source.job.as_ref());
    let chunks = progress.map(|progress| progress.chunks);
    chunks.unwrap_or(source.chunks)
}

fn is_job_done(source: &KnowledgeSource) -> bool {
    job_status_of(source) == Some(CallStatus::Done)
}

/// What a source holds for good: the count of its last finished sync. A
/// sync under way does not count yet, so the total of the header moves
/// once, when the sync ends.
fn settled_chunks_of(source: &KnowledgeSource) -> f64 {
    if is_job_done(source) {
        return chunks_of(source);
    }
    source.chunks
}

fn share_of(part: f64, total: Option<f64>) -> f64 {
    let total = total.unwrap_or(0.0);
    if total == 0.0 {
        return 0.0;
    }
    let ratio = part / total;
    let share = ratio * 100.0;
    share.min(100.0)
}

fn last_sync_of(source: &KnowledgeSource) -> Option<f64> {
    if is_job_done(source) {
        let job = source.job.as_ref();
        return job.and_then(|job| job.ended_at);
    }
    source.last_sync_at
}

fn signal_key_of(state: SourceState) -> String {
    if state == SourceState::Syncing {
        return format!("{:?}", SourceState::Ready);
    }
    format!("{state:?}")
}

fn shows_button_in(state: SourceState) -> bool {
    let is_ready = state == SourceState::Ready;
    let is_syncing = state == SourceState::Syncing;
    let is_failed = state == SourceState::Failed;
    is_ready || is_syncing || is_failed
}

fn lit_style_of(color: Option<&str>) -> String {
    let color = color.unwrap_or("transparent");
    format!("--lit:{color}")
}

fn row_tint_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "bg-(--lit)/8";
    }
    ""
}

/// The ring settles around the tile from a little larger, once, when the
/// source lights.
fn halo_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "scale-100 opacity-100";
    }
    "scale-110 opacity-0"
}

fn answer_line_of(answer: &SourceAnswer) -> String {
    let name = &answer.agent.name;
    let used_count = answer.used_ids.len();
    if !answer.is_done {
        return format!("{name} is answering");
    }
    if used_count == 0 {
        return format!("{name} answered without a source");
    }
    let sources = count_of(used_count, "source", None);
    format!("{name} answered from {sources}")
}

fn total_chunks_of(sources: &[KnowledgeSource]) -> f64 {
    let mut total = 0.0;
    for source in sources {
        total += settled_chunks_of(source);
    }
    total
}

fn lit_color_of(answer: Option<&SourceAnswer>, source_id: &str) -> Option<&'static str> {
    let answer = answer?;
    let is_used = answer.used_ids.iter().any(|used_id| used_id == source_id);
    if !is_used {
        return None;
    }
    Some(series_color_of(answer.agent.series))
}

/// When the page loaded: the sources were synced minutes or days before.
fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn minutes_ago(minutes: f64) -> f64 {
    let since = minutes * MINUTE_MS;
    loaded_at() - since
}

fn source_of(
    id: &'static str,
    kind: SourceKind,
    name: &'static str,
    detail: &'static str,
    chunks: f64,
    last_sync_at: Option<f64>,
) -> KnowledgeSource {
    KnowledgeSource {
        id,
        kind,
        name,
        detail,
        chunks,
        last_sync_at,
        job: None,
    }
}

fn sources() -> Vec<KnowledgeSource> {
    let two_days = 2.0 * 24.0 * 60.0;
    vec![
        source_of(
            "contract",
            SourceKind::File,
            "Brightmoor supply contract.pdf",
            "PDF, 2.4 MB, 38 pages",
            412.0,
            Some(minutes_ago(two_days)),
        ),
        source_of(
            "docs",
            SourceKind::Site,
            "docs.fernhill.example",
            "Docs site, 312 pages",
            0.0,
            None,
        ),
        source_of(
            "drive",
            SourceKind::Drive,
            "Finance drive / Vendors",
            "Shared folder, 86 files",
            2340.0,
            Some(minutes_ago(64.0)),
        ),
        source_of(
            "help",
            SourceKind::Helpdesk,
            "Brightmoor help center",
            "Help center, 140 articles",
            968.0,
            Some(minutes_ago(12.0)),
        ),
    ]
}

/// The source each way of adding brings in, for the ways the demonstration
/// offers.
fn addable_of(kind: SourceKind) -> Option<KnowledgeSource> {
    match kind {
        SourceKind::File => Some(source_of(
            "price-list",
            SourceKind::File,
            "Larkfield price list 2026.pdf",
            "PDF, 860 KB, 9 pages",
            0.0,
            None,
        )),
        SourceKind::Site => Some(source_of(
            "larkfield-site",
            SourceKind::Site,
            "help.larkfield.example",
            "Docs site, 74 pages",
            0.0,
            None,
        )),
        SourceKind::Drive | SourceKind::Helpdesk => None,
    }
}

fn source_input_of(source_id: &str) -> Vec<(String, JsonValue)> {
    let value = JsonValue::String(source_id.to_string());
    vec![("sourceId".to_string(), value)]
}

fn progress_output_of(chunks: f64, expected: f64) -> JsonValue {
    JsonValue::object([
        ("chunks", JsonValue::Number(chunks)),
        ("expected", JsonValue::Number(expected)),
    ])
}

fn job_started(id: &str, source_id: &str, expected: f64) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        tool: "index".to_string(),
        label: format!("Index {source_id}"),
        status: CallStatus::Running,
        input: Some(source_input_of(source_id)),
        output: Some(progress_output_of(0.0, expected)),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn sync_started(id: &str, source_id: &str) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        tool: "index".to_string(),
        label: format!("Sync {source_id}"),
        status: CallStatus::Running,
        input: Some(source_input_of(source_id)),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn job_progress(id: &str, chunks: f64, expected: f64) -> RunEvent {
    let patch = ToolCallPatch {
        output: Some(progress_output_of(chunks, expected)),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn job_done(id: &str, chunks: f64) -> RunEvent {
    let output = JsonValue::object([("chunks", JsonValue::Number(chunks))]);
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        output: Some(output),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn job_failed(id: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Failed),
        error: Some(DRIVE_ERROR.to_string()),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn initial() -> KnowledgeState {
    let run = RunSnapshot {
        id: "knowledge".to_string(),
        ..RunSnapshot::default()
    };
    KnowledgeState {
        run,
        added: Vec::new(),
        answer: None,
    }
}

fn source_id_of(call: &ToolCall) -> &str {
    let input = call.input.as_deref().unwrap_or_default();
    let found = input.iter().find(|(name, _)| name == "sourceId");
    let Some((_, JsonValue::String(source_id))) = found else {
        return "";
    };
    source_id
}

fn latest_job_of(calls: &[ToolCall], source_id: &str) -> Option<ToolCall> {
    let mut jobs = calls.iter().filter(|call| source_id_of(call) == source_id);
    let latest = jobs.next_back();
    latest.cloned()
}

fn with_jobs(definitions: Vec<KnowledgeSource>, calls: &[ToolCall]) -> Vec<KnowledgeSource> {
    let joined = definitions.into_iter().map(|definition| {
        let job = latest_job_of(calls, definition.id);
        KnowledgeSource { job, ..definition }
    });
    joined.collect()
}

fn sources_of(state: &KnowledgeState) -> Vec<KnowledgeSource> {
    let mut definitions = sources();
    definitions.extend(state.added.iter().cloned());
    with_jobs(definitions, &state.run.calls)
}

fn with_run(state: &KnowledgeState, run: RunSnapshot) -> KnowledgeState {
    KnowledgeState {
        run,
        ..state.clone()
    }
}

fn with_sync(state: &KnowledgeState, source_id: &str, job_id: &str, now: f64) -> KnowledgeState {
    let job = latest_job_of(&state.run.calls, source_id);
    let is_busy = job.is_some_and(|job| job.status == CallStatus::Running);
    if is_busy {
        return state.clone();
    }
    let started = sync_started(job_id, source_id);
    let run = reduce_run(state.run.clone(), started, now);
    with_run(state, run)
}

/// The script and the timer a person's click starts may both land the
/// same sync: only the first one counts.
fn with_sync_landed(state: &KnowledgeState, job_id: &str, chunks: f64, now: f64) -> KnowledgeState {
    let job = state.run.calls.iter().find(|call| call.id == job_id);
    let is_running = job.is_some_and(|job| job.status == CallStatus::Running);
    if !is_running {
        return state.clone();
    }
    let landed = job_done(job_id, chunks);
    let run = reduce_run(state.run.clone(), landed, now);
    with_run(state, run)
}

fn with_added(state: &KnowledgeState, kind: SourceKind, job_id: &str, now: f64) -> KnowledgeState {
    let Some(definition) = addable_of(kind) else {
        return state.clone();
    };
    let is_known = state.added.iter().any(|source| source.id == definition.id);
    if is_known {
        return state.clone();
    }
    let started = job_started(job_id, definition.id, ADDED_CHUNKS);
    let mut added = state.added.clone();
    added.push(definition);
    let run = reduce_run(state.run.clone(), started, now);
    KnowledgeState {
        run,
        added,
        answer: state.answer.clone(),
    }
}

fn with_answer(state: &KnowledgeState, answer: SourceAnswer) -> KnowledgeState {
    KnowledgeState {
        answer: Some(answer),
        ..state.clone()
    }
}

fn with_use(state: &KnowledgeState, source_id: &str) -> KnowledgeState {
    let Some(answer) = state.answer.clone() else {
        return state.clone();
    };
    let is_used = answer.used_ids.iter().any(|used_id| used_id == source_id);
    if is_used {
        return state.clone();
    }
    let mut used_ids = answer.used_ids.clone();
    used_ids.push(source_id.to_string());
    let answer = SourceAnswer { used_ids, ..answer };
    with_answer(state, answer)
}

fn with_answered(state: &KnowledgeState) -> KnowledgeState {
    let Some(answer) = state.answer.clone() else {
        return state.clone();
    };
    let answer = SourceAnswer {
        is_done: true,
        ..answer
    };
    with_answer(state, answer)
}

fn asked() -> SourceAnswer {
    SourceAnswer {
        agent: researcher(),
        question: QUESTION.to_string(),
        used_ids: Vec::new(),
        is_done: false,
    }
}

fn apply_at(state: &KnowledgeState, action: &KnowledgeAction, now: f64) -> KnowledgeState {
    match action {
        KnowledgeAction::Sync { source_id, job_id } => with_sync(state, source_id, job_id, now),
        KnowledgeAction::Synced { job_id, chunks } => with_sync_landed(state, job_id, *chunks, now),
        KnowledgeAction::Add { kind, job_id } => with_added(state, *kind, job_id, now),
        KnowledgeAction::Ask => with_answer(state, asked()),
        KnowledgeAction::Use(source_id) => with_use(state, source_id),
        KnowledgeAction::Answered => with_answered(state),
        KnowledgeAction::Events(events) => {
            let run = apply_batch_at(&state.run, events, now);
            with_run(state, run)
        }
    }
}

/// Times are stamped when an action lands, as a backend would stream it.
fn reducer(state: &KnowledgeState, action: &KnowledgeAction) -> KnowledgeState {
    apply_at(state, action, now_ms())
}

/// The sources were synced minutes or days ago, so the resting state is
/// stamped on the same clock.
fn apply_after_loading(
    state: &KnowledgeState,
    action: &KnowledgeAction,
    since_start: f64,
) -> KnowledgeState {
    let at = loaded_at() + since_start;
    apply_at(state, action, at)
}

fn events_of(events: Vec<RunEvent>) -> KnowledgeAction {
    KnowledgeAction::Events(batch_of(events))
}

fn landing(after: f64, event: RunEvent) -> KnowledgeStep {
    SessionStep::new(after, events_of(vec![event]))
}

fn script() -> Vec<KnowledgeStep> {
    let retry = KnowledgeAction::Sync {
        source_id: "drive".to_string(),
        job_id: DRIVE_RETRY_ID.to_string(),
    };
    let retried = KnowledgeAction::Synced {
        job_id: DRIVE_RETRY_ID.to_string(),
        chunks: DRIVE_SYNCED_CHUNKS,
    };
    vec![
        landing(700.0, job_started("docs-1", "docs", DOCS_CHUNKS)),
        landing(700.0, job_progress("docs-1", 240.0, DOCS_CHUNKS)),
        landing(700.0, job_progress("docs-1", 610.0, DOCS_CHUNKS)),
        landing(300.0, sync_started("drive-1", "drive")),
        landing(400.0, job_progress("docs-1", 980.0, DOCS_CHUNKS)),
        landing(700.0, job_progress("docs-1", 1340.0, DOCS_CHUNKS)),
        landing(500.0, job_failed("drive-1")),
        landing(300.0, job_progress("docs-1", 1620.0, DOCS_CHUNKS)),
        landing(700.0, job_done("docs-1", DOCS_CHUNKS)),
        SessionStep::new(RETRY_AFTER_MS, retry)
            .by(StepBy::Demo)
            .press("drive"),
        SessionStep::new(SYNC_MS as f64, retried),
        SessionStep::new(1400.0, KnowledgeAction::Ask),
        SessionStep::new(1100.0, KnowledgeAction::Use("contract".to_string())),
        SessionStep::new(1000.0, KnowledgeAction::Use("help".to_string())),
        SessionStep::new(1200.0, KnowledgeAction::Answered),
    ]
}

fn session_config() -> SessionConfig<KnowledgeState, KnowledgeAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_after_loading);
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn last_change_of(job: Option<&ToolCall>) -> f64 {
    let Some(job) = job else {
        return f64::NEG_INFINITY;
    };
    let changed_at = job.ended_at.or(job.started_at);
    changed_at.unwrap_or(f64::NEG_INFINITY)
}

fn announcement_of(sources: &[KnowledgeSource]) -> String {
    let mut latest: Option<&KnowledgeSource> = None;
    let mut latest_time = f64::NEG_INFINITY;
    for source in sources {
        let time = last_change_of(source.job.as_ref());
        if time >= latest_time {
            latest = Some(source);
            latest_time = time;
        }
    }
    let Some(latest) = latest else {
        return String::new();
    };
    let Some(job) = latest.job.as_ref() else {
        return String::new();
    };
    let state = source_state_of(latest);
    let chunks = chunks_of(latest);
    if state == SourceState::Failed {
        let error = job.error.clone().unwrap_or_default();
        return format!("{} failed to sync: {error}", latest.name);
    }
    if state == SourceState::Ready {
        return format!("{} is up to date, {chunks} chunks", latest.name);
    }
    format!("{} is syncing", latest.name)
}

fn answer_announcement_of(answer: Option<&SourceAnswer>, sources: &[KnowledgeSource]) -> String {
    let Some(answer) = answer else {
        return String::new();
    };
    if answer.is_done {
        return answer_line_of(answer);
    }
    let last_id = answer.used_ids.last();
    let last =
        last_id.and_then(|last_id| sources.iter().find(|source| source.id == last_id.as_str()));
    let Some(last) = last else {
        return format!("{} is answering: {}", answer.agent.name, answer.question);
    };
    format!("{} reads {}", answer.agent.name, last.name)
}

fn synced_chunks_of(source: &KnowledgeSource) -> f64 {
    let chunks = chunks_of(source);
    if source.id == "drive" {
        return chunks + DRIVE_GAIN;
    }
    chunks
}

/// A job started by a click is named after the moment of the click, so two
/// syncs of one source never share an id.
fn next_job_id_of(source_id: &str) -> String {
    let moment = now_ms().floor();
    format!("{source_id}-job-{moment}")
}

fn add_choices_of(state: &KnowledgeState) -> Vec<SourceKindChoice> {
    let has_added_file = state
        .added
        .iter()
        .any(|source| source.kind == SourceKind::File);
    let has_added_site = state
        .added
        .iter()
        .any(|source| source.kind == SourceKind::Site);
    vec![
        SourceKindChoice {
            kind: SourceKind::File,
            label: "Upload files",
            is_available: !has_added_file,
        },
        SourceKindChoice {
            kind: SourceKind::Site,
            label: "Connect a site",
            is_available: !has_added_site,
        },
    ]
}

/// The chunks indexed at one step of an added source.
fn indexed_at(step: u64) -> f64 {
    let reached = ADDED_CHUNKS * step as f64;
    (reached / INDEX_STEPS as f64).round()
}

/// The event of one indexing step of an added source: progress, then done
/// at the last step.
fn index_event_of(job_id: &str, step: u64) -> RunEvent {
    let chunks = indexed_at(step);
    let is_last = step == INDEX_STEPS;
    if is_last {
        return job_done(job_id, chunks);
    }
    job_progress(job_id, chunks, ADDED_CHUNKS)
}

fn kind_glyph_of(kind: SourceKind) -> AnyView {
    match kind {
        SourceKind::File => view! { <FileTextIcon /> }.into_any(),
        SourceKind::Site => view! { <GlobeIcon /> }.into_any(),
        SourceKind::Drive => view! { <FolderIcon /> }.into_any(),
        SourceKind::Helpdesk => view! { <LifeBuoyIcon /> }.into_any(),
    }
}

fn add_glyph_of(kind: SourceKind) -> Option<AnyView> {
    match kind {
        SourceKind::File => Some(view! { <UploadIcon /> }.into_any()),
        SourceKind::Site => Some(view! { <GlobeIcon /> }.into_any()),
        SourceKind::Drive | SourceKind::Helpdesk => None,
    }
}

fn idle_icon_of(is_failed: bool) -> AnyView {
    if is_failed {
        return view! { <RotateCcwIcon /> }.into_any();
    }
    view! { <RefreshCwIcon /> }.into_any()
}

/// The sources, the total they hold, the Add source menu, and the answer
/// that reads them.
#[component]
fn KnowledgeSources(
    sources: Signal<Vec<KnowledgeSource>>,
    on_sync: Callback<String>,
    add_choices: Signal<Vec<SourceKindChoice>>,
    on_add: Callback<SourceKind>,
    answer: Signal<Option<SourceAnswer>>,
    pressed_sync_id: Signal<Option<String>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let total_chunks = Signal::derive(move || sources.with(|all| total_chunks_of(all)));
    let source_count = move || sources.with(|all| count_of(all.len(), "source", None));
    let rows = use_presence_list(
        sources,
        |source: &KnowledgeSource| source.id,
        PresenceMode::Sync,
    );
    let has_answer = Signal::derive(move || answer.with(Option::is_some));
    let answer_presence = use_presence(has_answer, row_motion);
    let kept_answer = Memo::new(move |previous: Option<&Option<SourceAnswer>>| {
        let current = answer.get();
        let kept = previous.cloned().flatten();
        current.or(kept)
    });
    let shown_answer = Signal::derive(move || kept_answer.get().unwrap_or_else(asked));
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let choices = move || {
        let all = add_choices.get();
        let items = all.into_iter().map(|choice| {
            let kind = choice.kind;
            let is_disabled = !choice.is_available;
            let choose = Callback::new(move |_: leptos::ev::MouseEvent| on_add.run(kind));
            view! {
                <DropdownMenuItem disabled=is_disabled on_click=choose>
                    {add_glyph_of(kind)}
                    {choice.label}
                </DropdownMenuItem>
            }
        });
        items.collect_view()
    };
    view! {
        <section
            aria-label="Knowledge"
            class="bg-card hairline-ring ring-border flex flex-col gap-1 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex items-start justify-between gap-3 pb-1">
                <div class="min-w-0">
                    <h3 class="text-sm font-medium">"Knowledge"</h3>
                    <p class="text-muted-foreground text-xs leading-5">
                        {source_count}
                        ", "
                        <MotionNumber value=total_chunks />
                        " chunks. Researcher searches these before it answers"
                    </p>
                </div>
                <DropdownMenu>
                    <DropdownMenuTrigger class=trigger_class>
                        <PlusIcon />
                        "Add source"
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End>{choices}</DropdownMenuContent>
                </DropdownMenu>
            </header>
            <ul aria-label="Sources" class="-mx-2 flex flex-col">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <SourceItem
                        first=row.item
                        presence=row.presence
                        motion=row_motion
                        sources=sources
                        answer=answer
                        pressed_sync_id=pressed_sync_id
                        on_sync=on_sync
                    />
                </For>
            </ul>
            <Show when=move || answer_presence.is_mounted()>
                <div class="overflow-hidden" style=move || answer_presence.style() node_ref=answer_presence.node()>
                    <AnswerTrace answer=shown_answer />
                </div>
            </Show>
        </section>
    }
    .into_any()
}

/// One source in the list, entering and leaving it, following its latest
/// sync while it is there.
#[component]
fn SourceItem(
    first: KnowledgeSource,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    sources: Signal<Vec<KnowledgeSource>>,
    answer: Signal<Option<SourceAnswer>>,
    pressed_sync_id: Signal<Option<String>>,
    on_sync: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let source_id = first.id;
    let source = Signal::derive(move || {
        let found = sources.with(|all| {
            all.iter()
                .find(|candidate| candidate.id == source_id)
                .cloned()
        });
        found.unwrap_or_else(|| first.clone())
    });
    let lit_color =
        Signal::derive(move || answer.with(|current| lit_color_of(current.as_ref(), source_id)));
    let is_sync_pressed = Signal::derive(move || {
        pressed_sync_id.with(|pressed| pressed.as_deref() == Some(source_id))
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <SourceRow source=source lit_color=lit_color is_sync_pressed=is_sync_pressed on_sync=on_sync />
        </li>
    }
}

/// A source: its kind, name and detail, where its sync stands, and its
/// sync button. It lights in the colour of the agent whose answer uses it.
#[component]
fn SourceRow(
    source: Signal<KnowledgeSource>,
    lit_color: Signal<Option<&'static str>>,
    is_sync_pressed: Signal<bool>,
    on_sync: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let state = Memo::new(move |_| source.with(source_state_of));
    let shows_button = Signal::derive(move || shows_button_in(state.get()));
    let is_lit = Signal::derive(move || lit_color.with(Option::is_some));
    let button = use_presence(shows_button, fade_presence());
    let signal_key = Memo::new(move |_| signal_key_of(state.get()));
    let signal_keys = Signal::derive(move || vec![signal_key.get()]);
    let signals = use_presence_list(signal_keys, String::clone, PresenceMode::Sync);
    let row_class = move || cn(&[ROW_CLASS, row_tint_of(is_lit.get())]);
    let halo_class = move || cn(&[HALO_CLASS, halo_of(is_lit.get())]);
    let row_style = move || lit_style_of(lit_color.get());
    let kind = source.with_untracked(|current| current.kind);
    let name = move || source.with(|current| current.name);
    let detail = move || source.with(|current| current.detail);
    let lit_word = move || {
        let is_shown = is_lit.get();
        is_shown.then(|| view! { <span class="sr-only">", used by the answer"</span> })
    };
    view! {
        <div data-lit=move || is_lit.get().to_string() class=row_class style=row_style>
            <span class="relative shrink-0">
                <span aria-hidden="true" class=halo_class></span>
                <span
                    aria-hidden="true"
                    class="keycap-3d text-muted-foreground relative flex size-8 items-center justify-center rounded-lg [&_svg]:size-4"
                >
                    {kind_glyph_of(kind)}
                </span>
            </span>
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] leading-5 font-medium">{name}</p>
                <p class="text-muted-foreground truncate text-xs leading-5">
                    <span class="sr-only">{kind_word_of(kind)} ", "</span>
                    {detail}
                    {lit_word}
                </p>
                <For each=move || signals.rows() key=|row| row.key.clone() let:row>
                    <SignalSlot
                        row_key=row.key
                        presence=row.presence
                        motion=row_motion
                        source=source
                        signal_key=signal_key
                    />
                </For>
            </div>
            <Show when=move || button.is_mounted()>
                <span class="shrink-0" style=move || button.style() node_ref=button.node()>
                    <SyncButton source=source state=state is_pressed=is_sync_pressed on_sync=on_sync />
                </span>
            </Show>
        </div>
    }
    .into_any()
}

/// Where a sync stands, swapped as it moves on. The leaving one keeps what
/// it showed.
#[component]
fn SignalSlot(
    row_key: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    source: Signal<KnowledgeSource>,
    signal_key: Memo<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shown = Memo::new(move |previous: Option<&KnowledgeSource>| {
        let is_current = signal_key.get() == row_key;
        if is_current {
            return source.get();
        }
        let last = previous.cloned();
        last.unwrap_or_else(|| source.get_untracked())
    });
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <SourceSignal source=Signal::from(shown) />
        </div>
    }
}

/// Where a source's sync stands, in a line.
#[component]
fn SourceSignal(source: Signal<KnowledgeSource>) -> impl IntoView {
    let state = source.with_untracked(source_state_of);
    match state {
        SourceState::Indexing => view! { <IndexingSignal source=source /> }.into_any(),
        SourceState::Failed => {
            let error = move || source.with(|current| current.job.as_ref().and_then(|job| job.error.clone()));
            view! { <p class="text-destructive-ink text-xs leading-5">{error}</p> }.into_any()
        }
        SourceState::Queued => {
            view! { <p class="text-muted-foreground text-xs leading-5">"Waits its turn to be indexed"</p> }.into_any()
        }
        SourceState::Ready | SourceState::Syncing => view! { <SyncedSignal source=source /> }.into_any(),
    }
}

/// The chunks a source holds, and when it was last synced.
#[component]
fn SyncedSignal(source: Signal<KnowledgeSource>) -> impl IntoView {
    let chunks = Signal::derive(move || source.with(chunks_of));
    let last_sync = Memo::new(move |_| source.with(last_sync_of));
    let synced = move || {
        let at = last_sync.get();
        at.map(|at| view! { ", synced " <RelativeTime at=at /> })
    };
    view! {
        <p class="text-muted-foreground text-xs leading-5">
            <MotionNumber value=chunks />
            " chunks"
            {synced}
        </p>
    }
}

/// A count that climbs while a source is indexed is plain text in a box of
/// fixed width: it changes too often for digits that roll, and nothing
/// beside it moves when it gains a digit.
#[component]
fn IndexingSignal(source: Signal<KnowledgeSource>) -> impl IntoView {
    let progress = Signal::derive(move || source.with(|current| progress_of(current.job.as_ref())));
    let chunks = move || {
        let current = progress.get();
        let chunks = current.map(|current| current.chunks);
        chunks.unwrap_or(0.0)
    };
    let expected = move || {
        let current = progress.get();
        current.and_then(|current| current.expected)
    };
    let value = Signal::derive(move || share_of(chunks(), expected()));
    let chunks_text = move || count_text_of(chunks());
    let expected_text = move || {
        let total = expected();
        total.map(|total| view! { <span class="tabular-nums">" of " {count_text_of(total)}</span> })
    };
    view! {
        <Progress value=value class="gap-1.5 pb-0.5">
            <ProgressLabel class="text-muted-foreground text-xs leading-5 font-normal">
                "Indexing "
                <span class="inline-block min-w-[5ch] text-end tabular-nums">{chunks_text}</span>
                {expected_text}
                " chunks"
            </ProgressLabel>
        </Progress>
    }
}

/// Re-sync for a ready source, Retry for a failed one. It says Synced for
/// a moment once a sync ends.
#[component]
fn SyncButton(
    source: Signal<KnowledgeSource>,
    state: Memo<SourceState>,
    is_pressed: Signal<bool>,
    on_sync: Callback<String>,
) -> impl IntoView {
    let timeouts = use_timeouts();
    let is_syncing = Signal::derive(move || state.get() == SourceState::Syncing);
    let is_failed = Signal::derive(move || state.get() == SourceState::Failed);
    let is_confirming = RwSignal::new(false);
    Effect::new(move |was_syncing: Option<bool>| {
        let syncing = is_syncing.get();
        let has_changed = was_syncing.is_some_and(|was| was != syncing);
        let has_finished = !syncing && !is_failed.get_untracked();
        let starts_confirming = has_changed && has_finished;
        if starts_confirming {
            is_confirming.set(true);
            timeouts.schedule(move || is_confirming.set(false), CONFIRM_MS);
        }
        syncing
    });
    let morph_state = Signal::derive(move || morph_state_of(is_syncing.get(), is_confirming.get()));
    let labels = Signal::derive(move || labels_of(is_failed.get()));
    let idle_icon = move || idle_icon_of(is_failed.get());
    let label = move || {
        source.with(|current| accessible_label_of(morph_state.get(), is_failed.get(), current.name))
    };
    let class = Signal::derive(move || pressed_quiet_of(is_pressed.get()).to_string());
    let source_id = source.with_untracked(|current| current.id);
    let sync = Callback::new(move |_: leptos::ev::MouseEvent| on_sync.run(source_id.to_string()));
    view! {
        <MorphButton
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            state=morph_state
            labels=labels
            idle_icon=idle_icon
            on_click=sync
            class=class
            attr:aria-label=label
        />
    }
}

/// The answer being written: who writes it, what it was asked, and how
/// many sources it drew on.
#[component]
fn AnswerTrace(answer: Signal<SourceAnswer>) -> impl IntoView {
    let name = answer.with_untracked(|current| current.agent.name.clone());
    let series = answer.with_untracked(|current| current.agent.series);
    let line = Signal::derive(move || answer.with(answer_line_of));
    let question = move || answer.with(|current| current.question.clone());
    view! {
        <div class="bg-foreground/[0.04] mt-2 flex flex-col gap-1 rounded-lg p-3">
            <p class="text-muted-foreground flex items-center gap-2 text-xs leading-5">
                <AgentTile name=name series=series size=AgentTileSize::Sm />
                <WordRoll text=line />
            </p>
            <p class="text-[13px] leading-5 text-pretty">"\u{201c}" {question} "\u{201d}"</p>
        </div>
    }
}
