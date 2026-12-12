use std::f64::consts::PI;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{DatabaseIcon, ImageIcon, RotateCcwIcon, TableIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::use_own_clock::{use_interval, use_is_own_clock_on};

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

fn job_in(jobs: &[JobState], id: &str) -> Option<JobState> {
    let found = jobs.iter().find(|job| job.id == id);
    found.copied()
}

fn job_glyph_of(kind: JobKind) -> AnyView {
    match kind {
        JobKind::Index => view! { <DatabaseIcon class="size-4" /> }.into_any(),
        JobKind::Export => view! { <TableIcon class="size-4" /> }.into_any(),
        JobKind::Resize => view! { <ImageIcon class="size-4" /> }.into_any(),
    }
}

/// How far the whole batch went: the ring fills as jobs run, and shows a
/// check once every job left the list.
#[component]
fn QueueRing(share: Signal<f64>, is_closed: Signal<bool>) -> impl IntoView {
    let view_box = format!("0 0 {RING_SIZE} {RING_SIZE}");
    let dash_offset = move || ring_dash_offset_of(share.get());
    let fill_class = move || cn(&[RING_FILL, ring_tone_of(is_closed.get())]);
    let center_key = Signal::derive(move || is_closed.get().to_string());
    let circumference = number_text(CIRCUMFERENCE);
    let radius = number_text(RING_RADIUS);
    let center = move || {
        if is_closed.get() {
            return view! {
                <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw label="All jobs done" />
            }
            .into_any();
        }
        let percent = ring_percent_of(share.get());
        view! { <span class="text-muted-foreground text-[10px] tabular-nums">{percent}</span> }
            .into_any()
    };
    view! {
        <span class="relative inline-flex size-8 shrink-0 items-center justify-center">
            <svg
                aria-hidden="true"
                width=RING_SIZE
                height=RING_SIZE
                viewBox=view_box
                class="absolute inset-0 -rotate-90"
            >
                <circle
                    cx=RING_CENTER
                    cy=RING_CENTER
                    r=radius.clone()
                    fill="none"
                    stroke-width=RING_STROKE
                    class="stroke-foreground/10"
                ></circle>
                <circle
                    cx=RING_CENTER
                    cy=RING_CENTER
                    r=radius
                    fill="none"
                    stroke-width=RING_STROKE
                    stroke-linecap="round"
                    stroke-dasharray=circumference
                    stroke-dashoffset=dash_offset
                    class=fill_class
                ></circle>
            </svg>
            <Swap swap_key=center_key class="relative">
                {center}
            </Swap>
        </span>
    }
}

fn job_status_line_of(job: JobState) -> AnyView {
    match job.status {
        JobStatus::Running => view! {
            <span class="text-muted-foreground text-xs tabular-nums">{time_left_of(job.seconds_left)}</span>
        }
        .into_any(),
        JobStatus::Failed => view! { <Badge variant=BadgeVariant::Destructive>"Failed"</Badge> }.into_any(),
        JobStatus::Done => view! {
            <span class="text-success-foreground flex items-center gap-1.5 text-xs">
                <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
                "Done"
            </span>
        }
        .into_any(),
    }
}

/// One job: its icon, title and detail, its state, Retry or Cancel, its
/// progress bar and, when it failed, the error.
#[component]
fn JobRow(
    item: JobState,
    jobs: Signal<Vec<JobState>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    pressed_retry_id: Signal<Option<&'static str>>,
    on_cancel: Callback<&'static str>,
    on_retry: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = item.id;
    // A row keeps the job as it last was while it leaves the list.
    let job = Memo::new(move |previous: Option<&JobState>| {
        let last = previous.copied().unwrap_or(item);
        let current = jobs.with(|jobs| job_in(jobs, id));
        current.unwrap_or(last)
    });
    let status = Signal::derive(move || job.get().status.key().to_string());
    let is_failed = Signal::derive(move || job.get().status == JobStatus::Failed);
    let can_cancel = move || job.get().status != JobStatus::Done;
    let is_error_shown = Signal::derive(move || {
        let has_error = job.get().error.is_some();
        is_failed.get() && has_error
    });
    let error = Memo::new(move |previous: Option<&&'static str>| {
        let last = previous.copied().unwrap_or("");
        job.get().error.unwrap_or(last)
    });
    let error_presence = use_presence(is_error_shown, motion);
    let retry_class = Signal::derive(move || {
        let is_pressed = pressed_retry_id.get() == Some(id);
        pressed_quiet_of(is_pressed).to_string()
    });
    let bar_class = move || cn(&[BAR_FILL, job.get().status.fill_tone()]);
    let bar_style = move || bar_style_of(job.get().progress);
    let value_now = move || job.get().progress.round() as i64;
    let retry_label = format!("Retry {}", item.title);
    let cancel_label = format!("Cancel {}", item.title);
    let progress_label = format!("{} progress", item.title);
    view! {
        <li
            data-status=move || job.get().status.key()
            class="overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="grid grid-cols-[1.75rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 py-2">
                <span class="keycap-3d text-muted-foreground inline-flex size-7 items-center justify-center rounded-md">
                    {job_glyph_of(item.kind)}
                </span>
                <span class="flex min-w-0 flex-col">
                    <span class="truncate text-[13px] font-medium">{item.title}</span>
                    <span class="text-muted-foreground truncate text-xs">{item.detail}</span>
                </span>
                <span class="flex items-center gap-1.5">
                    <Swap swap_key=status>{move || job_status_line_of(job.get())}</Swap>
                    <Show when=move || is_failed.get()>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            attr:aria-label=retry_label.clone()
                            on_click=move |_: ev::MouseEvent| on_retry.run(id)
                            class=retry_class
                        >
                            <RotateCcwIcon />
                            "Retry"
                        </Button>
                    </Show>
                    <Show when=can_cancel>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label=cancel_label.clone()
                            on_click=move |_: ev::MouseEvent| on_cancel.run(id)
                            class="text-muted-foreground"
                        >
                            <XIcon />
                        </Button>
                    </Show>
                </span>
                <span
                    role="progressbar"
                    aria-label=progress_label
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow=value_now
                    class="bg-foreground/10 col-span-full h-1 overflow-hidden rounded-full"
                >
                    <span style=bar_style class=bar_class></span>
                </span>
                <Show when=move || error_presence.is_mounted()>
                    <span
                        class="text-destructive-ink col-span-full block overflow-hidden text-xs leading-5"
                        style=move || error_presence.style()
                        node_ref=error_presence.node()
                    >
                        {move || error.get()}
                    </span>
                </Show>
            </div>
        </li>
    }
}

/// The jobs an agent runs in the background: a ring for the whole batch,
/// one row per job, and a note once every job finished.
#[component]
fn BackgroundTasks(
    jobs: Signal<Vec<JobState>>,
    finished_count: Signal<usize>,
    on_cancel: Callback<&'static str>,
    on_retry: Callback<&'static str>,
    pressed_retry_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let share =
        Signal::derive(move || jobs.with(|jobs| queue_share_of(jobs, finished_count.get())));
    let is_closed =
        Signal::derive(move || jobs.with(|jobs| is_closed_of(jobs, finished_count.get())));
    let header_line =
        Signal::derive(move || jobs.with(|jobs| header_line_of(jobs, finished_count.get())));
    let list = use_presence_list(jobs, job_key_of, PresenceMode::Sync);
    let empty_presence = use_presence(is_closed, motion);
    view! {
        <section
            aria-label="Background jobs"
            class="bg-card hairline-ring ring-border flex flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex items-center gap-3">
                <QueueRing share=share is_closed=is_closed />
                <div class="flex min-w-0 flex-col">
                    <h3 class="text-sm font-medium">"Background jobs"</h3>
                    <p class="text-muted-foreground min-w-0 truncate text-xs">
                        <WordRoll text=header_line />
                    </p>
                </div>
            </header>
            <ul aria-label="Jobs" class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <JobRow
                        item=row.item
                        jobs=jobs
                        presence=row.presence
                        motion=motion
                        pressed_retry_id=pressed_retry_id
                        on_cancel=on_cancel
                        on_retry=on_retry
                    />
                </For>
            </ul>
            <Show when=move || empty_presence.is_mounted()>
                <p
                    class="text-muted-foreground overflow-hidden text-xs leading-5"
                    style=move || empty_presence.style()
                    node_ref=empty_presence.node()
                >
                    "Every job finished. Nothing runs in the background."
                </p>
            </Show>
        </section>
    }
}

/// Background jobs that run on their own: one fails and is retried, each
/// leaves the list once done, and the ring closes on the batch.
#[component]
pub fn Run14() -> impl IntoView {
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let jobs = Signal::derive(move || state.get().jobs);
    let finished_count = Signal::derive(move || state.get().finished_count);
    let is_handled = Signal::derive(move || state.get().is_handled);
    let is_clock_on = use_is_own_clock_on(session.is_in_view, is_autoplaying, is_handled);
    let is_ticking = Signal::derive(move || {
        let is_busy = jobs.with(|jobs| is_busy_of(jobs));
        is_clock_on.get() && is_busy
    });
    let can_replay = Signal::derive(move || {
        let is_over = jobs.with(|jobs| is_closed_of(jobs, finished_count.get()));
        let is_done_playing = is_finished.get() && !is_autoplaying.get();
        is_over && is_done_playing
    });
    let spoken = Signal::derive(move || {
        let announcement = announcement_of(&state.get());
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let pressed_retry_id = Signal::derive(move || pressed_id_of(pressed.get()));
    let retry = Callback::new(move |id: &'static str| act.run(QueueAction::Retry(id)));
    let cancel = Callback::new(move |id: &'static str| act.run(QueueAction::Cancel(id)));
    use_interval(move || act.run(QueueAction::Tick), TICK_MS, is_ticking);
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[23rem] w-full max-w-[32rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <BackgroundTasks
                    jobs=jobs
                    finished_count=finished_count
                    on_cancel=cancel
                    on_retry=retry
                    pressed_retry_id=pressed_retry_id
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=session.restart />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
