use std::f64::consts::PI;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{DatabaseIcon, ImageIcon, RotateCcwIcon, TableIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::motion_presets::row_presence_of;
use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::use_own_clock::{use_interval, use_is_own_clock_on};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JobKind {
    Index,
    Export,
    Resize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JobStatus {
    Running,
    Failed,
    Done,
}

impl JobStatus {
    const fn key(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Failed => "failed",
            Self::Done => "done",
        }
    }

    const fn fill_tone(self) -> &'static str {
        match self {
            Self::Running => "bg-primary",
            Self::Failed => "bg-destructive",
            Self::Done => "bg-success",
        }
    }
}

const RING_SIZE: f64 = 32.0;

const RING_STROKE: f64 = 3.0;

const RING_RADIUS: f64 = (RING_SIZE - RING_STROKE) / 2.0;

const RING_CENTER: f64 = RING_SIZE / 2.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RING_RADIUS;

const RING_FILL: &str = "transition-[stroke-dashoffset,stroke] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none";

const BAR_FILL: &str = "block h-full w-full origin-left rounded-full transition-[transform,background-color] duration-[400ms] ease-linear motion-reduce:transition-none";

const TICK_MS: u64 = 400;

const SECONDS_PER_TICK: f64 = TICK_MS as f64 / 1000.0;

/// A finished job shows its check for this many ticks, then leaves.
const LEAVE_TICKS: i32 = 4;

const TICKS_BEFORE_RETRY: usize = 12;

const TICKS_AFTER_RETRY: usize = 19;

const RESTING_TICKS: usize = 9;

const LOOP_AFTER_MS: f64 = 3000.0;

/// A job the queue starts with.
struct JobSpec {
    id: &'static str,
    kind: JobKind,
    title: &'static str,
    detail: &'static str,
    /// Percent of the job done each second.
    rate: f64,
    /// The first attempt stops here, with this error.
    fails_at: Option<f64>,
    error: Option<&'static str>,
}

const SPECS: [JobSpec; 3] = [
    JobSpec {
        id: "index",
        kind: JobKind::Index,
        title: "Index the support docs",
        detail: "1,820 pages",
        rate: 14.0,
        fails_at: None,
        error: None,
    },
    JobSpec {
        id: "export",
        kind: JobKind::Export,
        title: "Export Q3 invoices",
        detail: "12,400 rows to CSV",
        rate: 20.0,
        fails_at: Some(60.0),
        error: Some("The export host closed the connection"),
    },
    JobSpec {
        id: "resize",
        kind: JobKind::Resize,
        title: "Resize product photos",
        detail: "240 photos to 1600 px",
        rate: 11.0,
        fails_at: None,
        error: None,
    },
];

/// A background job as the queue runs it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct JobState {
    id: &'static str,
    kind: JobKind,
    title: &'static str,
    detail: &'static str,
    status: JobStatus,
    /// From 0 to 100.
    progress: f64,
    seconds_left: Option<u32>,
    error: Option<&'static str>,
    rate: f64,
    fails_at: Option<f64>,
    attempts: u32,
    /// Ticks left before a finished job leaves the list.
    leave_in: Option<i32>,
}

#[derive(Clone, Debug, PartialEq)]
struct QueueState {
    jobs: Vec<JobState>,
    finished_count: usize,
    is_handled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum QueueAction {
    Tick,
    Retry(&'static str),
    Cancel(&'static str),
    Hold,
}

type QueueStep = SessionStep<QueueState, QueueAction>;

fn queue_share_of(jobs: &[JobState], finished_count: usize) -> f64 {
    let batch_size = jobs.len() + finished_count;
    if batch_size == 0 {
        return 0.0;
    }
    let finished_progress = finished_count as f64 * 100.0;
    let job_progress: f64 = jobs.iter().map(|job| job.progress).sum();
    let progressed = finished_progress + job_progress;
    progressed / (batch_size as f64 * 100.0)
}

fn bar_style_of(progress: f64) -> String {
    let share = (progress / 100.0).clamp(0.0, 1.0);
    let share_text = number_text(share);
    format!("transform:scaleX({share_text})")
}

fn time_left_of(seconds: Option<u32>) -> String {
    let Some(seconds) = seconds else {
        return String::new();
    };
    if seconds < 60 {
        return format!("{seconds}s left");
    }
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}m {rest}s left")
}

fn ring_tone_of(is_closed: bool) -> &'static str {
    if is_closed {
        return "stroke-success";
    }
    "stroke-info"
}

fn ring_dash_offset_of(share: f64) -> String {
    let offset = CIRCUMFERENCE * (1.0 - share);
    number_text(offset)
}

fn ring_percent_of(share: f64) -> i64 {
    let percent = (share * 100.0).round();
    percent as i64
}

fn status_count_of(jobs: &[JobState], status: JobStatus) -> usize {
    let matching = jobs.iter().filter(|job| job.status == status);
    matching.count()
}

fn header_line_of(jobs: &[JobState], finished_count: usize) -> String {
    let has_no_jobs = jobs.is_empty();
    let has_nothing = has_no_jobs && finished_count == 0;
    if has_nothing {
        return "No background jobs".to_string();
    }
    if has_no_jobs {
        return "All jobs are done".to_string();
    }
    let running_count = status_count_of(jobs, JobStatus::Running);
    let failed_count = status_count_of(jobs, JobStatus::Failed);
    if running_count == 0 {
        let failed = count_of(failed_count, "job", None);
        return format!("{failed} failed");
    }
    let running = count_of(running_count, "job", None);
    let running_words = format!("{running} running");
    if failed_count == 0 {
        return running_words;
    }
    format!("{running_words}, {failed_count} failed")
}

fn is_closed_of(jobs: &[JobState], finished_count: usize) -> bool {
    let is_empty = jobs.is_empty();
    is_empty && finished_count > 0
}

fn seconds_left_of(progress: f64, rate: f64) -> u32 {
    let remaining = 100.0 - progress;
    let seconds = (remaining / rate).ceil();
    seconds as u32
}

fn started_job(spec: &JobSpec) -> JobState {
    JobState {
        id: spec.id,
        kind: spec.kind,
        title: spec.title,
        detail: spec.detail,
        status: JobStatus::Running,
        progress: 0.0,
        seconds_left: Some(seconds_left_of(0.0, spec.rate)),
        error: None,
        rate: spec.rate,
        fails_at: spec.fails_at,
        attempts: 0,
        leave_in: None,
    }
}

fn initial_state() -> QueueState {
    let jobs = SPECS.iter().map(started_job).collect();
    QueueState {
        jobs,
        finished_count: 0,
        is_handled: false,
    }
}

fn has_failure_ahead(job: &JobState) -> bool {
    let is_first_attempt = job.attempts == 0;
    let can_fail = job.fails_at.is_some();
    is_first_attempt && can_fail
}

fn spec_error_of(id: &str) -> &'static str {
    let spec = SPECS.iter().find(|candidate| candidate.id == id);
    let error = spec.and_then(|spec| spec.error);
    error.unwrap_or("")
}

fn ran_job(job: JobState) -> JobState {
    let progress = (job.progress + job.rate * SECONDS_PER_TICK).min(100.0);
    let fails_at = job.fails_at.unwrap_or(100.0);
    let has_reached_failure = progress >= fails_at;
    let stops_to_fail = has_failure_ahead(&job) && has_reached_failure;
    if stops_to_fail {
        return JobState {
            status: JobStatus::Failed,
            progress: fails_at,
            seconds_left: None,
            error: Some(spec_error_of(job.id)),
            ..job
        };
    }
    if progress >= 100.0 {
        return JobState {
            status: JobStatus::Done,
            progress: 100.0,
            seconds_left: None,
            leave_in: Some(LEAVE_TICKS),
            ..job
        };
    }
    let seconds_left = seconds_left_of(progress, job.rate);
    JobState {
        progress,
        seconds_left: Some(seconds_left),
        ..job
    }
}

fn aged_job(job: JobState) -> JobState {
    let leave_in = job.leave_in.unwrap_or(0) - 1;
    JobState {
        leave_in: Some(leave_in),
        ..job
    }
}

fn has_left(job: &JobState) -> bool {
    let is_done = job.status == JobStatus::Done;
    let has_time_run_out = job.leave_in.unwrap_or(1) <= 0;
    is_done && has_time_run_out
}

fn advanced_job(job: &JobState) -> JobState {
    match job.status {
        JobStatus::Running => ran_job(*job),
        JobStatus::Done => aged_job(*job),
        JobStatus::Failed => *job,
    }
}

fn ticked(state: &QueueState) -> QueueState {
    let advanced: Vec<JobState> = state.jobs.iter().map(advanced_job).collect();
    let leaver_count = advanced.iter().filter(|job| has_left(job)).count();
    let jobs = advanced.into_iter().filter(|job| !has_left(job)).collect();
    let finished_count = state.finished_count + leaver_count;
    QueueState {
        jobs,
        finished_count,
        ..state.clone()
    }
}

fn retried_job(job: &JobState, id: &str) -> JobState {
    let is_target = job.id == id;
    let is_failed = job.status == JobStatus::Failed;
    let is_retried = is_target && is_failed;
    if !is_retried {
        return *job;
    }
    JobState {
        status: JobStatus::Running,
        progress: 0.0,
        seconds_left: Some(seconds_left_of(0.0, job.rate)),
        error: None,
        attempts: job.attempts + 1,
        ..*job
    }
}

fn retried(state: &QueueState, id: &str) -> QueueState {
    let jobs = state.jobs.iter().map(|job| retried_job(job, id)).collect();
    QueueState {
        jobs,
        finished_count: state.finished_count,
        is_handled: true,
    }
}

fn cancelled(state: &QueueState, id: &str) -> QueueState {
    let jobs = state
        .jobs
        .iter()
        .filter(|job| job.id != id)
        .copied()
        .collect();
    QueueState {
        jobs,
        finished_count: state.finished_count,
        is_handled: true,
    }
}

fn reducer(state: &QueueState, action: &QueueAction) -> QueueState {
    match action {
        QueueAction::Tick => ticked(state),
        QueueAction::Retry(id) => retried(state, id),
        QueueAction::Cancel(id) => cancelled(state, id),
        QueueAction::Hold => state.clone(),
    }
}

fn tick_step(after: f64) -> QueueStep {
    let step = SessionStep::new(after, QueueAction::Tick);
    step.by(StepBy::Demo)
}

fn tick_steps(count: usize) -> Vec<QueueStep> {
    let steps = (0..count).map(|_| tick_step(TICK_MS as f64));
    steps.collect()
}

fn script() -> Vec<QueueStep> {
    let retry = SessionStep::new(700.0, QueueAction::Retry("export"))
        .by(StepBy::Demo)
        .press("retry");
    let mut steps = vec![tick_step(900.0)];
    steps.extend(tick_steps(TICKS_BEFORE_RETRY));
    steps.push(retry);
    steps.extend(tick_steps(TICKS_AFTER_RETRY));
    steps.push(SessionStep::new(4000.0, QueueAction::Hold).by(StepBy::Demo));
    steps
}

fn resting_state() -> QueueState {
    let mut state = initial_state();
    for _ in 0..RESTING_TICKS {
        state = ticked(&state);
    }
    state
}

fn session_config() -> SessionConfig<QueueState, QueueAction> {
    SessionConfig::new(
        reducer,
        initial_state(),
        resting_state(),
        script(),
        LOOP_AFTER_MS,
    )
}

fn announcement_of(state: &QueueState) -> String {
    let failed = state
        .jobs
        .iter()
        .find(|job| job.status == JobStatus::Failed);
    if let Some(failed) = failed {
        let error = failed.error.unwrap_or("");
        return format!("{} failed. {error}", failed.title);
    }
    let has_finished_all = is_closed_of(&state.jobs, state.finished_count);
    if has_finished_all {
        return "Every job finished".to_string();
    }
    let running_count = status_count_of(&state.jobs, JobStatus::Running);
    let running = count_of(running_count, "job", None);
    format!("{running} running")
}

fn pressed_id_of(pressed: Option<&'static str>) -> Option<&'static str> {
    if pressed == Some("retry") {
        return Some("export");
    }
    None
}

fn is_busy_of(jobs: &[JobState]) -> bool {
    jobs.iter().any(|job| job.status != JobStatus::Failed)
}

fn job_key_of(job: &JobState) -> &'static str {
    job.id
}

#[component]
fn JobGlyph(kind: JobKind) -> Element {
    match kind {
        JobKind::Index => rsx! {
            DatabaseIcon { class: "size-4" }
        },
        JobKind::Export => rsx! {
            TableIcon { class: "size-4" }
        },
        JobKind::Resize => rsx! {
            ImageIcon { class: "size-4" }
        },
    }
}

/// What sits in the ring: the batch's percent, or a check once it closed.
#[component]
fn RingCenter(share: f64, is_closed: bool) -> Element {
    if is_closed {
        return rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
                label: "All jobs done",
            }
        };
    }
    let percent = ring_percent_of(share);
    rsx! {
        span { class: "text-muted-foreground text-[10px] tabular-nums", "{percent}" }
    }
}

/// How far the whole batch went: the ring fills as jobs run, and shows a
/// check once every job left the list.
#[component]
fn QueueRing(share: f64, is_closed: bool) -> Element {
    let dash_offset = ring_dash_offset_of(share);
    let fill_class = cn(&[RING_FILL, ring_tone_of(is_closed)]);
    let circumference = number_text(CIRCUMFERENCE);
    let radius = number_text(RING_RADIUS);
    rsx! {
        span { class: "relative inline-flex size-8 shrink-0 items-center justify-center",
            svg {
                "aria-hidden": "true",
                width: "{RING_SIZE}",
                height: "{RING_SIZE}",
                "viewBox": "0 0 {RING_SIZE} {RING_SIZE}",
                class: "absolute inset-0 -rotate-90",
                circle {
                    "cx": "{RING_CENTER}",
                    "cy": "{RING_CENTER}",
                    "r": "{radius}",
                    "fill": "none",
                    "stroke-width": "{RING_STROKE}",
                    class: "stroke-foreground/10",
                }
                circle {
                    "cx": "{RING_CENTER}",
                    "cy": "{RING_CENTER}",
                    "r": "{radius}",
                    "fill": "none",
                    "stroke-width": "{RING_STROKE}",
                    "stroke-linecap": "round",
                    "stroke-dasharray": circumference,
                    "stroke-dashoffset": dash_offset,
                    class: fill_class,
                }
            }
            Swap { swap_key: "{is_closed}", class: "relative",
                RingCenter { share, is_closed }
            }
        }
    }
}

#[component]
fn JobStatusLine(job: JobState) -> Element {
    match job.status {
        JobStatus::Running => rsx! {
            span { class: "text-muted-foreground text-xs tabular-nums",
                {time_left_of(job.seconds_left)}
            }
        },
        JobStatus::Failed => rsx! {
            Badge { variant: BadgeVariant::Destructive, "Failed" }
        },
        JobStatus::Done => rsx! {
            span { class: "text-success-foreground flex items-center gap-1.5 text-xs",
                DrawnCheck {
                    tone: DrawnCheckTone::Success,
                    entrance: DrawnCheckEntrance::Draw,
                }
                "Done"
            }
        },
    }
}

/// One job: its icon, title and detail, its state, Retry or Cancel, its
/// progress bar and, when it failed, the error.
#[component]
fn JobRow(
    job: JobState,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_retry_pressed: bool,
    on_cancel: EventHandler<&'static str>,
    on_retry: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_failed = job.status == JobStatus::Failed;
    let can_cancel = job.status != JobStatus::Done;
    let has_error = job.error.is_some();
    let is_error_shown = is_failed && has_error;
    let error_presence = use_presence(is_error_shown, motion);
    // The error stays written while its line folds away.
    let mut last_error = use_hook(|| CopyValue::new(""));
    if let Some(error) = job.error {
        last_error.set(error);
    }
    let id = job.id;
    let bar_class = cn(&[BAR_FILL, job.status.fill_tone()]);
    let value_now = job.progress.round() as i64;
    rsx! {
        li {
            "data-status": job.status.key(),
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "grid grid-cols-[1.75rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 py-2",
                span { class: "keycap-3d text-muted-foreground inline-flex size-7 items-center justify-center rounded-md",
                    JobGlyph { kind: job.kind }
                }
                span { class: "flex min-w-0 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{job.title}" }
                    span { class: "text-muted-foreground truncate text-xs", "{job.detail}" }
                }
                span { class: "flex items-center gap-1.5",
                    Swap { swap_key: job.status.key(),
                        JobStatusLine { job }
                    }
                    if is_failed {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            "aria-label": "Retry {job.title}",
                            onclick: move |_: MouseEvent| on_retry.call(id),
                            class: pressed_quiet_of(is_retry_pressed),
                            RotateCcwIcon {}
                            "Retry"
                        }
                    }
                    if can_cancel {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            "aria-label": "Cancel {job.title}",
                            onclick: move |_: MouseEvent| on_cancel.call(id),
                            class: "text-muted-foreground",
                            XIcon {}
                        }
                    }
                }
                span {
                    role: "progressbar",
                    "aria-label": "{job.title} progress",
                    "aria-valuemin": "0",
                    "aria-valuemax": "100",
                    "aria-valuenow": "{value_now}",
                    class: "bg-foreground/10 col-span-full h-1 overflow-hidden rounded-full",
                    span { style: bar_style_of(job.progress), class: bar_class }
                }
                if error_presence.is_mounted() {
                    span {
                        class: "text-destructive-ink col-span-full block overflow-hidden text-xs leading-5",
                        style: error_presence.style(),
                        "data-ndekoui-presence": error_presence.mark(),
                        onmounted: move |event| error_presence.on_mounted(event),
                        {last_error.cloned()}
                    }
                }
            }
        }
    }
}

/// The jobs an agent runs in the background: a ring for the whole batch,
/// one row per job, and a note once every job finished.
#[component]
fn BackgroundTasks(
    jobs: Vec<JobState>,
    finished_count: usize,
    on_cancel: EventHandler<&'static str>,
    on_retry: EventHandler<&'static str>,
    pressed_retry_id: Option<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let share = queue_share_of(&jobs, finished_count);
    let is_closed = is_closed_of(&jobs, finished_count);
    let header_line = header_line_of(&jobs, finished_count);
    let list = use_presence_list(&jobs, job_key_of, PresenceMode::Sync);
    let empty_presence = use_presence(is_closed, motion);
    rsx! {
        section {
            "aria-label": "Background jobs",
            class: "bg-card hairline-ring ring-border flex flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-center gap-3",
                QueueRing { share, is_closed }
                div { class: "flex min-w-0 flex-col",
                    h3 { class: "text-sm font-medium", "Background jobs" }
                    p { class: "text-muted-foreground min-w-0 truncate text-xs",
                        WordRoll { text: header_line }
                    }
                }
            }
            ul { "aria-label": "Jobs", class: "flex flex-col",
                for row in list.rows() {
                    JobRow {
                        key: "{row.key}",
                        job: row.item,
                        presence: row.presence,
                        motion,
                        is_retry_pressed: pressed_retry_id == Some(row.key),
                        on_cancel,
                        on_retry,
                    }
                }
            }
            if empty_presence.is_mounted() {
                p {
                    class: "text-muted-foreground overflow-hidden text-xs leading-5",
                    style: empty_presence.style(),
                    "data-ndekoui-presence": empty_presence.mark(),
                    onmounted: move |event| empty_presence.on_mounted(event),
                    "Every job finished. Nothing runs in the background."
                }
            }
        }
    }
}

/// Background jobs that run on their own: one fails and is retried, each
/// leaves the list once done, and the ring closes on the batch.
#[component]
pub fn Run14() -> Element {
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_clock_on = use_is_own_clock_on(session.is_in_view(), is_autoplaying, state.is_handled);
    let is_ticking = is_clock_on && is_busy_of(&state.jobs);
    let is_over = is_closed_of(&state.jobs, state.finished_count);
    let is_done_playing = session.is_finished() && !is_autoplaying;
    let can_replay = is_over && is_done_playing;
    let announcement = announcement_of(&state);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let tick = use_callback(move |()| session.act(QueueAction::Tick));
    use_interval(tick, TICK_MS, is_ticking);
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[23rem] w-full max-w-[32rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                BackgroundTasks {
                    jobs: state.jobs.clone(),
                    finished_count: state.finished_count,
                    on_cancel: move |id: &'static str| session.act(QueueAction::Cancel(id)),
                    on_retry: move |id: &'static str| session.act(QueueAction::Retry(id)),
                    pressed_retry_id: pressed_id_of(session.pressed()),
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |()| session.restart(),
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
