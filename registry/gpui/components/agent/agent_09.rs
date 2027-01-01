use std::sync::OnceLock;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    FileTextIcon, FolderIcon, GlobeIcon, LifeBuoyIcon, PlusIcon, RefreshCwIcon, RotateCcwIcon,
    UploadIcon,
};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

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

pub struct Agent09 {
    key: Key,
}

component!(Agent09);
ndekoui_gpui::default_new!(Agent09);

#[allow(dead_code)]
impl Agent09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let sources = sources_of(&state);
        let announcement = announcement_of(&sources);
        let answer_announcement = answer_announcement_of(state.answer.as_ref(), &sources);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let spoken_answer = spoken_unless(is_autoplaying, &answer_announcement).to_string();
        let add_choices = add_choices_of(&state);
        let pressed_sync_id = pressed.map(str::to_string);
        let kept = use_kept_height(window, cx);
        let known = sources.clone();
        let sync = EventHandler::new({
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |source_id: String| {
                let found = known.iter().find(|candidate| candidate.id == source_id);
                let Some(source) = found else {
                    return;
                };
                let job_id = next_job_id_of(&source_id);
                let chunks = synced_chunks_of(source);
                let landed = KnowledgeAction::Synced {
                    job_id: job_id.clone(),
                    chunks,
                };
                session.act(KnowledgeAction::Sync { source_id, job_id });
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(landed)
                    },
                    SYNC_MS,
                );
            }
        });
        let add = EventHandler::new({
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |kind: SourceKind| {
                let Some(definition) = addable_of(kind) else {
                    return;
                };
                let job_id = next_job_id_of(definition.id);
                session.act(KnowledgeAction::Add {
                    kind,
                    job_id: job_id.clone(),
                });
                for step in 1..=INDEX_STEPS {
                    let event = index_event_of(&job_id, step);
                    timeouts.schedule(
                        {
                            let session = session.clone();
                            move || session.act(events_of(vec![event]))
                        },
                        step * INDEX_STEP_MS,
                    );
                }
            }
        });
        let start_over = {
            let session = session.clone();
            move |_: ClickEvent| {
                timeouts.clear_all();
                session.restart();
            }
        };
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(33.5))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    KnowledgeSources::new(sources, add_choices)
                        .on_sync(move |event| sync.call(event))
                        .on_add(move |event| add.call(event))
                        .when_some(state.answer.clone(), |parent, answer| parent.answer(answer))
                        .when_some(pressed_sync_id, |parent, pressed_sync_id| {
                            parent.pressed_sync_id(pressed_sync_id)
                        }),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(start_over)
                            .child(RotateCcwIcon::new())
                            .child("Start over"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(LiveRegion::new().message(spoken_answer))
            .child(session.probe())
            .child(kept.probe())
    }
}

const CONFIRM_MS: u64 = 1600;

const MINUTE_MS: f64 = 60_000.0;

const DOCS_CHUNKS: f64 = 1820.0;

const ADDED_CHUNKS: f64 = 640.0;

const DRIVE_GAIN: f64 = 16.0;

const QUESTION: &str = "Which discount applies when we order more than 500 units?";

const DRIVE_ERROR: &str = "Access to the drive expired. Retry reconnects with your account.";

const SYNC_MS: u64 = 1500;

const INDEX_STEPS: u64 = 4;

const INDEX_STEP_MS: u64 = 650;

const DRIVE_RETRY_ID: &str = "drive-2";

const DRIVE_SYNCED_CHUNKS: f64 = 2340.0 + DRIVE_GAIN;

const RETRY_AFTER_MS: f64 = 2200.0;

const LOOP_AFTER_MS: f64 = 3400.0;

fn row_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2p5()
        .transition(Moves::COLORS, 300, Curve::OutStrong)
}

fn halo_look() -> Look {
    Look::new()
        .absolute()
        .inset_neg_1()
        .rounded(px(10.0))
        .using(|look, vars| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(0.0), vars.color("lit").opacity(0.55))
                    .spread_radius(px(2.0)),
            ])
        })
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
}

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

#[derive(Clone, Debug, PartialEq)]
struct KnowledgeSource {
    id: &'static str,
    kind: SourceKind,
    name: &'static str,
    detail: &'static str,
    chunks: f64,
    last_sync_at: Option<f64>,
    job: Option<ToolCall>,
}

#[derive(Clone, Debug, PartialEq)]
struct SourceAnswer {
    agent: RunAgent,
    question: String,
    used_ids: Vec<String>,
    is_done: bool,
}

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

fn lit_style_of(color: Option<Hsla>) -> Look {
    let color = color.unwrap_or(transparent_black());
    Look::new().var("lit", color)
}

fn row_tint_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().using(|look, vars| look.bg(vars.color("lit").opacity(0.08)));
    }
    Look::new()
}

fn halo_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().scale(1.0).opacity(1.0);
    }
    Look::new().scale(1.1).opacity(0.0)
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

fn lit_color_of(answer: Option<&SourceAnswer>, source_id: &str) -> Option<Hsla> {
    let answer = answer?;
    let is_used = answer.used_ids.iter().any(|used_id| used_id == source_id);
    if !is_used {
        return None;
    }
    Some(series_color_of(answer.agent.series))
}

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

fn reducer(state: &KnowledgeState, action: &KnowledgeAction) -> KnowledgeState {
    apply_at(state, action, now_ms())
}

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

fn indexed_at(step: u64) -> f64 {
    let reached = ADDED_CHUNKS * step as f64;
    (reached / INDEX_STEPS as f64).round()
}

fn index_event_of(job_id: &str, step: u64) -> RunEvent {
    let chunks = indexed_at(step);
    let is_last = step == INDEX_STEPS;
    if is_last {
        return job_done(job_id, chunks);
    }
    job_progress(job_id, chunks, ADDED_CHUNKS)
}

fn kind_glyph_of(kind: SourceKind) -> AnyElement {
    match kind {
        SourceKind::File => FileTextIcon::new().into_any_element(),
        SourceKind::Site => GlobeIcon::new().into_any_element(),
        SourceKind::Drive => FolderIcon::new().into_any_element(),
        SourceKind::Helpdesk => LifeBuoyIcon::new().into_any_element(),
    }
}

fn add_glyph_of(kind: SourceKind) -> Option<AnyElement> {
    match kind {
        SourceKind::File => Some(UploadIcon::new().into_any_element()),
        SourceKind::Site => Some(GlobeIcon::new().into_any_element()),
        SourceKind::Drive | SourceKind::Helpdesk => None,
    }
}

fn idle_icon_of(is_failed: bool) -> AnyElement {
    if is_failed {
        return RotateCcwIcon::new().into_any_element();
    }
    RefreshCwIcon::new().into_any_element()
}

struct KnowledgeSources {
    key: Key,
    sources: Vec<KnowledgeSource>,
    on_sync: EventHandler<String>,
    add_choices: Vec<SourceKindChoice>,
    on_add: EventHandler<SourceKind>,
    answer: Option<SourceAnswer>,
    pressed_sync_id: Option<String>,
}

component!(KnowledgeSources);

impl KnowledgeSources {
    #[track_caller]
    pub fn new(sources: Vec<KnowledgeSource>, add_choices: Vec<SourceKindChoice>) -> Self {
        Self {
            key: Key::here(),
            sources,
            on_sync: Callback::new(|_| {}),
            add_choices,
            on_add: Callback::new(|_| {}),
            answer: None,
            pressed_sync_id: None,
        }
    }

    pub fn on_sync(mut self, on_sync: impl Fn(String) + 'static) -> Self {
        self.on_sync = Callback::new(on_sync);
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(SourceKind) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }

    pub fn answer(mut self, answer: SourceAnswer) -> Self {
        self.answer = Some(answer);
        self
    }

    pub fn pressed_sync_id(mut self, pressed_sync_id: impl Into<String>) -> Self {
        self.pressed_sync_id = Some(pressed_sync_id.into());
        self
    }
}

impl RenderOnce for KnowledgeSources {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sources,
            on_sync,
            add_choices,
            on_add,
            answer,
            pressed_sync_id,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let total_chunks = total_chunks_of(&sources);
        let source_count = count_of(sources.len(), "source", None);
        let rows = use_presence_list(
            window,
            cx,
            &sources,
            |source: &KnowledgeSource| source.id,
            PresenceMode::Sync,
        );
        let answer_presence = use_presence(window, cx, answer.is_some(), row_motion);
        let kept_answer = use_hook(window, cx, || CopyValue::new(None::<SourceAnswer>));
        if answer.is_some() {
            kept_answer.set(answer.clone());
        }
        let shown_answer = kept_answer.cloned().unwrap_or_else(asked);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Knowledge")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap_3()
                            .pb_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Knowledge"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(format!("{source_count}, "))
                                    .child(MotionNumber::new().value(total_chunks))
                                    .child(" chunks. Researcher searches these before it answers"),
                            ),
                    )
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(trigger_look)
                                    .child(PlusIcon::new())
                                    .child("Add source"),
                            )
                            .child(DropdownMenuContent::new().align(Align::End).children(
                                add_choices.into_iter().map(|choice| {
                                    DropdownMenuItem::new()
                                        .key(choice.label)
                                        .disabled(!choice.is_available)
                                        .on_click({
                                            let choice = choice.clone();
                                            let on_add = on_add.clone();
                                            move |_| on_add.call(choice.kind)
                                        })
                                        .children(add_glyph_of(choice.kind))
                                        .child(choice.label)
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Sources")
                    .children(rows.rows().into_iter().map(|row| {
                        let source_id = row.item.id;
                        let lit_color = lit_color_of(answer.as_ref(), source_id);
                        let is_sync_pressed = pressed_sync_id.as_deref() == Some(source_id);
                        SourceItem::new(row.item, row.presence, row_motion)
                            .key(row.key)
                            .when_some(lit_color, |parent, lit_color| parent.lit_color(lit_color))
                            .is_sync_pressed(is_sync_pressed)
                            .on_sync({
                                let on_sync = on_sync.clone();
                                move |event| on_sync.call(event)
                            })
                    })),
            )
            .when(answer_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), answer_presence.look()]))
                        .child(AnswerTrace::new(shown_answer))
                        .carried(answer_presence),
                )
            })
    }
}

struct SourceItem {
    key: Key,
    source: KnowledgeSource,
    presence: PresenceRow,
    motion: PresenceMotion,
    lit_color: Option<Hsla>,
    is_sync_pressed: bool,
    on_sync: EventHandler<String>,
}

component!(SourceItem);

impl SourceItem {
    #[track_caller]
    pub fn new(source: KnowledgeSource, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            source,
            presence,
            motion,
            lit_color: None,
            is_sync_pressed: false,
            on_sync: Callback::new(|_| {}),
        }
    }

    pub fn lit_color(mut self, lit_color: Hsla) -> Self {
        self.lit_color = Some(lit_color);
        self
    }

    pub fn is_sync_pressed(mut self, is_sync_pressed: bool) -> Self {
        self.is_sync_pressed = is_sync_pressed;
        self
    }

    pub fn on_sync(mut self, on_sync: impl Fn(String) + 'static) -> Self {
        self.on_sync = Callback::new(on_sync);
        self
    }
}

impl RenderOnce for SourceItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            source,
            presence,
            motion,
            lit_color,
            is_sync_pressed,
            on_sync,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                SourceRow::new(source)
                    .when_some(lit_color, |parent, lit_color| parent.lit_color(lit_color))
                    .is_sync_pressed(is_sync_pressed)
                    .on_sync(move |event| on_sync.call(event)),
            )
            .carried(presence)
    }
}

struct SourceRow {
    key: Key,
    source: KnowledgeSource,
    lit_color: Option<Hsla>,
    is_sync_pressed: bool,
    on_sync: EventHandler<String>,
}

component!(SourceRow);

impl SourceRow {
    #[track_caller]
    pub fn new(source: KnowledgeSource) -> Self {
        Self {
            key: Key::here(),
            source,
            lit_color: None,
            is_sync_pressed: false,
            on_sync: Callback::new(|_| {}),
        }
    }

    pub fn lit_color(mut self, lit_color: Hsla) -> Self {
        self.lit_color = Some(lit_color);
        self
    }

    pub fn is_sync_pressed(mut self, is_sync_pressed: bool) -> Self {
        self.is_sync_pressed = is_sync_pressed;
        self
    }

    pub fn on_sync(mut self, on_sync: impl Fn(String) + 'static) -> Self {
        self.on_sync = Callback::new(on_sync);
        self
    }
}

impl RenderOnce for SourceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            source,
            lit_color,
            is_sync_pressed,
            on_sync,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let state = source_state_of(&source);
        let shows_button = shows_button_in(state);
        let is_lit = lit_color.is_some();
        let button = use_presence(window, cx, shows_button, fade_presence());
        let signal_keys = vec![(signal_key_of(state), source.clone())];
        let signals = use_presence_list(
            window,
            cx,
            &signal_keys,
            |(key, _): &(String, KnowledgeSource)| key.clone(),
            PresenceMode::Sync,
        );
        let own_row_look = cn([row_look(), row_tint_of(is_lit)]);
        let own_halo_look = cn([halo_look(), halo_of(is_lit)]);
        let row_style = lit_style_of(lit_color);
        let kind_word = kind_word_of(source.kind);
        html::tag()
            .look(cn([own_row_look, row_style]))
            .child(
                div()
                    .look(Look::new().relative().flex_shrink_0())
                    .child(div().look(own_halo_look).data("aria-hidden", true))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .relative()
                                    .flex()
                                    .size_8()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg)
                                    .svg_look(|look| look.size_4()),
                            )
                            .data("aria-hidden", true)
                            .child(kind_glyph_of(source.kind)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(source.name),
                    )
                    .child(
                        html::sentence()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!("{kind_word}, ")),
                            )
                            .child(source.detail)
                            .when(is_lit, |parent| {
                                parent.child(
                                    div()
                                        .look(Look::new().sr_only())
                                        .child(", used by the answer"),
                                )
                            }),
                    )
                    .children(signals.rows().into_iter().map(|row| {
                        SignalSlot::new(row.item.1, row.presence, row_motion).key(row.key.clone())
                    })),
            )
            .when(button.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().flex_shrink_0(), button.look()]))
                        .child(
                            SyncButton::new(source.clone(), state)
                                .is_pressed(is_sync_pressed)
                                .on_sync(move |event| on_sync.call(event)),
                        )
                        .carried(button),
                )
            })
    }
}

struct SignalSlot {
    key: Key,
    source: KnowledgeSource,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SignalSlot);

impl SignalSlot {
    #[track_caller]
    pub fn new(source: KnowledgeSource, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            source,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SignalSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            source,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(SourceSignal::new(source))
            .carried(presence)
    }
}

struct SourceSignal {
    key: Key,
    source: KnowledgeSource,
}

component!(SourceSignal);

impl SourceSignal {
    #[track_caller]
    pub fn new(source: KnowledgeSource) -> Self {
        Self {
            key: Key::here(),
            source,
        }
    }
}

impl RenderOnce for SourceSignal {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { source, .. } = self;

        let state = source_state_of(&source);
        match state {
            SourceState::Indexing => IndexingSignal::new(source).into_any_element(),
            SourceState::Failed => {
                let job = source.job.as_ref();
                let error = job.and_then(|job| job.error.clone());
                let error = error.unwrap_or_default();
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(error)
                    .into_any_element()
            }
            SourceState::Queued => div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.25)),
                )
                .child("Waits its turn to be indexed")
                .into_any_element(),
            SourceState::Ready | SourceState::Syncing => {
                let chunks = chunks_of(&source);
                let last_sync = last_sync_of(&source);
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(MotionNumber::new().value(chunks))
                    .child(" chunks")
                    .when_some(last_sync, |parent, at| {
                        parent.child(", synced ").child(RelativeTime::new().at(at))
                    })
                    .into_any_element()
            }
        }
    }
}

struct IndexingSignal {
    key: Key,
    source: KnowledgeSource,
}

component!(IndexingSignal);

impl IndexingSignal {
    #[track_caller]
    pub fn new(source: KnowledgeSource) -> Self {
        Self {
            key: Key::here(),
            source,
        }
    }
}

impl RenderOnce for IndexingSignal {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { source, .. } = self;

        let progress = progress_of(source.job.as_ref());
        let chunks = progress.map(|progress| progress.chunks);
        let chunks = chunks.unwrap_or(0.0);
        let expected = progress.and_then(|progress| progress.expected);
        let value = share_of(chunks, expected);
        let chunks_text = count_text_of(chunks);
        let expected_text = expected.map(count_text_of);
        Progress::new()
            .look(Look::new().gap_1p5().pb_0p5())
            .value(value)
            .child(
                ProgressLabel::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::NORMAL),
                    )
                    .child("Indexing ")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .using(|look, vars| look.min_w(vars.em(3.0)))
                                    .text_right()
                                    .tabular(),
                            )
                            .child(chunks_text),
                    )
                    .when_some(expected_text, |parent, total| {
                        parent.child(
                            div()
                                .look(Look::new().tabular())
                                .child(format!(" of {total}")),
                        )
                    })
                    .child(" chunks"),
            )
    }
}

struct SyncButton {
    key: Key,
    source: KnowledgeSource,
    state: SourceState,
    is_pressed: bool,
    on_sync: EventHandler<String>,
}

component!(SyncButton);

impl SyncButton {
    #[track_caller]
    pub fn new(source: KnowledgeSource, state: SourceState) -> Self {
        Self {
            key: Key::here(),
            source,
            state,
            is_pressed: false,
            on_sync: Callback::new(|_| {}),
        }
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_sync(mut self, on_sync: impl Fn(String) + 'static) -> Self {
        self.on_sync = Callback::new(on_sync);
        self
    }
}

impl RenderOnce for SyncButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            source,
            state,
            is_pressed,
            on_sync,
            ..
        } = self;

        let timeouts = use_timeouts(window, cx);
        let is_syncing = state == SourceState::Syncing;
        let is_failed = state == SourceState::Failed;
        let shown_syncing = use_hook(window, cx, || CopyValue::new(is_syncing));
        let is_confirming = use_signal(window, cx, || false);
        use_reactive_effect(window, cx, (is_syncing, is_failed), {
            let is_confirming = is_confirming.clone();
            move |(is_syncing, is_failed)| {
                let has_sync_changed = *shown_syncing.peek() != is_syncing;
                if !has_sync_changed {
                    return;
                }
                shown_syncing.set(is_syncing);
                let has_finished = !is_syncing && !is_failed;
                if !has_finished {
                    return;
                }
                is_confirming.set(true);
                timeouts.schedule(
                    {
                        let is_confirming = is_confirming.clone();
                        move || is_confirming.set(false)
                    },
                    CONFIRM_MS,
                );
            }
        });
        let morph_state = morph_state_of(is_syncing, is_confirming());
        let labels = labels_of(is_failed);
        let label = accessible_label_of(morph_state, is_failed, source.name);
        let look = pressed_quiet_of(is_pressed);
        let source_id = source.id;
        MorphButton::new()
            .look(look)
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .state(morph_state)
            .labels(labels)
            .idle_icon(move || idle_icon_of(is_failed))
            .on_click(move |_| on_sync.call(source_id.to_string()))
            .aria_label(label)
    }
}

struct AnswerTrace {
    key: Key,
    answer: SourceAnswer,
}

component!(AnswerTrace);

impl AnswerTrace {
    #[track_caller]
    pub fn new(answer: SourceAnswer) -> Self {
        Self {
            key: Key::here(),
            answer,
        }
    }
}

impl RenderOnce for AnswerTrace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { answer, .. } = self;

        let line = answer_line_of(&answer);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .mt_2()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(
                        AgentTile::new(answer.agent.series)
                            .name(answer.agent.name.clone())
                            .size(AgentTileSize::Sm),
                    )
                    .child(WordRoll::new().text(line)),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                    .child(format!("“{}”", answer.question)),
            )
    }
}
