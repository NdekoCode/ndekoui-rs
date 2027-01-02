use std::f64::consts::PI;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{DatabaseIcon, ImageIcon, RotateCcwIcon, TableIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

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

    fn fill_tone(self) -> Look {
        match self {
            Self::Running => Look::new().bg(theme().primary),
            Self::Failed => Look::new().bg(theme().destructive),
            Self::Done => Look::new().bg(theme().success),
        }
    }
}

const RING_SIZE: f64 = 32.0;

const RING_STROKE: f64 = 3.0;

const RING_RADIUS: f64 = (RING_SIZE - RING_STROKE) / 2.0;

const RING_CENTER: f64 = RING_SIZE / 2.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RING_RADIUS;

fn ring_fill_look() -> Look {
    Look::new()
        .transition(Moves::SIZE | Moves::COLORS, 500, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn bar_fill_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .w_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 400, Curve::Linear)
        .motion_reduce(|look| look.no_transition())
}

const TICK_MS: u64 = 400;

const SECONDS_PER_TICK: f64 = TICK_MS as f64 / 1000.0;

const LEAVE_TICKS: i32 = 4;

const TICKS_BEFORE_RETRY: usize = 12;

const TICKS_AFTER_RETRY: usize = 19;

const RESTING_TICKS: usize = 9;

const LOOP_AFTER_MS: f64 = 3000.0;

#[derive(Clone)]
struct JobSpec {
    id: &'static str,
    kind: JobKind,
    title: &'static str,
    detail: &'static str,
    rate: f64,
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct JobState {
    id: &'static str,
    kind: JobKind,
    title: &'static str,
    detail: &'static str,
    status: JobStatus,
    progress: f64,
    seconds_left: Option<u32>,
    error: Option<&'static str>,
    rate: f64,
    fails_at: Option<f64>,
    attempts: u32,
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

fn bar_style_of(progress: f64) -> Look {
    let share = (progress / 100.0).clamp(0.0, 1.0);
    Look::new().scale_x(share as f32)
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

fn ring_tone_of(is_closed: bool) -> Look {
    if is_closed {
        return Look::new().stroke(theme().success);
    }
    Look::new().stroke(theme().info)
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

struct JobGlyph {
    key: Key,
    kind: JobKind,
}

component!(JobGlyph);

impl JobGlyph {
    #[track_caller]
    pub fn new(kind: JobKind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for JobGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        match kind {
            JobKind::Index => DatabaseIcon::new()
                .look(Look::new().size_4())
                .into_any_element(),
            JobKind::Export => TableIcon::new()
                .look(Look::new().size_4())
                .into_any_element(),
            JobKind::Resize => ImageIcon::new()
                .look(Look::new().size_4())
                .into_any_element(),
        }
    }
}

struct RingCenter {
    key: Key,
    share: f64,
    is_closed: bool,
}

component!(RingCenter);

impl RingCenter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
            is_closed: false,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn is_closed(mut self, is_closed: bool) -> Self {
        self.is_closed = is_closed;
        self
    }
}

impl RenderOnce for RingCenter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            share, is_closed, ..
        } = self;

        if is_closed {
            return DrawnCheck::new()
                .tone(DrawnCheckTone::Success)
                .entrance(DrawnCheckEntrance::Draw)
                .label("All jobs done")
                .into_any_element();
        }
        let percent = ring_percent_of(share);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_size(px(10.0))
                    .tabular(),
            )
            .child(percent.to_string())
            .into_any_element()
    }
}

struct QueueRing {
    key: Key,
    share: f64,
    is_closed: bool,
}

component!(QueueRing);

impl QueueRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
            is_closed: false,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn is_closed(mut self, is_closed: bool) -> Self {
        self.is_closed = is_closed;
        self
    }
}

impl RenderOnce for QueueRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            share, is_closed, ..
        } = self;

        let dash_offset = ring_dash_offset_of(share);
        let fill_look = cn([ring_fill_look(), ring_tone_of(is_closed)]);
        let circumference = number_text(CIRCUMFERENCE);
        let radius = number_text(RING_RADIUS);
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .size_8()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center(),
            )
            .child(
                paint::vector(RING_SIZE as f32, RING_SIZE as f32)
                    .look(cn([
                        Look::new().h(px(RING_SIZE as f32)),
                        Look::new().w(px(RING_SIZE as f32)),
                        Look::new().absolute().inset_0().rotate(-90.0),
                    ]))
                    .data("aria-hidden", true)
                    .shape(
                        paint::circle(
                            RING_CENTER as f32,
                            RING_CENTER as f32,
                            paint::number(&radius),
                        )
                        .look(Look::new().stroke(theme().foreground.opacity(0.1)))
                        .attribute("fill", "none")
                        .attribute("stroke-width", RING_STROKE),
                    )
                    .shape(
                        paint::circle(
                            RING_CENTER as f32,
                            RING_CENTER as f32,
                            paint::number(&radius),
                        )
                        .look(fill_look)
                        .attribute("fill", "none")
                        .attribute("stroke-width", RING_STROKE)
                        .attribute("stroke-linecap", "round")
                        .attribute("stroke-dasharray", circumference)
                        .attribute("stroke-dashoffset", dash_offset),
                    ),
            )
            .child(
                Swap::new()
                    .look(Look::new().relative())
                    .swap_key(is_closed.to_string())
                    .content(move || RingCenter::new().share(share).is_closed(is_closed)),
            )
    }
}

struct JobStatusLine {
    key: Key,
    job: JobState,
}

component!(JobStatusLine);

impl JobStatusLine {
    #[track_caller]
    pub fn new(job: JobState) -> Self {
        Self {
            key: Key::here(),
            job,
        }
    }
}

impl RenderOnce for JobStatusLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { job, .. } = self;

        match job.status {
            JobStatus::Running => div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(time_left_of(job.seconds_left))
                .into_any_element(),
            JobStatus::Failed => Badge::new()
                .variant(BadgeVariant::Destructive)
                .child("Failed")
                .into_any_element(),
            JobStatus::Done => div()
                .look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(
                    DrawnCheck::new()
                        .tone(DrawnCheckTone::Success)
                        .entrance(DrawnCheckEntrance::Draw),
                )
                .child("Done")
                .into_any_element(),
        }
    }
}

struct JobRow {
    key: Key,
    job: JobState,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_retry_pressed: bool,
    on_cancel: EventHandler<&'static str>,
    on_retry: EventHandler<&'static str>,
}

component!(JobRow);

impl JobRow {
    #[track_caller]
    pub fn new(job: JobState, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            job,
            presence,
            motion,
            is_retry_pressed: false,
            on_cancel: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
        }
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(&'static str) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(&'static str) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }
}

impl RenderOnce for JobRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            job,
            presence,
            motion,
            is_retry_pressed,
            on_cancel,
            on_retry,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_failed = job.status == JobStatus::Failed;
        let can_cancel = job.status != JobStatus::Done;
        let has_error = job.error.is_some();
        let is_error_shown = is_failed && has_error;
        let error_presence = use_presence(window, cx, is_error_shown, motion);
        let last_error = use_hook(window, cx, || CopyValue::new(""));
        if let Some(error) = job.error {
            last_error.set(error);
        }
        let id = job.id;
        let bar_look = cn([bar_fill_look(), job.status.fill_tone()]);
        let value_now = job.progress.round() as i64;
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Rem(1.75), Track::Fr(1.0), Track::Auto])
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .py_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_7()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_md),
                            )
                            .child(JobGlyph::new(job.kind)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(job.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(job.detail),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(Swap::new().swap_key(job.status.key()).content({
                                let job = job.clone();
                                move || JobStatusLine::new(job)
                            }))
                            .when(is_failed, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(pressed_quiet_of(is_retry_pressed))
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .aria_label(format!("Retry {}", job.title))
                                        .on_click({
                                            let id = id;
                                            move |_: ClickEvent| on_retry.call(id)
                                        })
                                        .child(RotateCcwIcon::new())
                                        .child("Retry"),
                                )
                            })
                            .when(can_cancel, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label(format!("Cancel {}", job.title))
                                        .on_click(move |_: ClickEvent| on_cancel.call(id))
                                        .child(XIcon::new()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .col_span_full()
                                    .h_1()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .role(Role::ProgressIndicator)
                            .aria_label(format!("{} progress", job.title))
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value(100f64)
                            .aria_numeric_value((value_now) as f64)
                            .child(div().look(cn([bar_style_of(job.progress), bar_look]))),
                    )
                    .when(error_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .text_color(theme().destructive_ink)
                                        .col_span_full()
                                        .block()
                                        .overflow_hidden()
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                    error_presence.look(),
                                ]))
                                .child(last_error.cloned())
                                .carried(error_presence),
                        )
                    }),
            )
            .carried(presence)
    }
}

struct BackgroundTasks {
    key: Key,
    jobs: Vec<JobState>,
    finished_count: usize,
    on_cancel: EventHandler<&'static str>,
    on_retry: EventHandler<&'static str>,
    pressed_retry_id: Option<&'static str>,
}

component!(BackgroundTasks);

impl BackgroundTasks {
    #[track_caller]
    pub fn new(jobs: Vec<JobState>) -> Self {
        Self {
            key: Key::here(),
            jobs,
            finished_count: 0,
            on_cancel: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
            pressed_retry_id: None,
        }
    }

    pub fn finished_count(mut self, finished_count: usize) -> Self {
        self.finished_count = finished_count;
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(&'static str) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(&'static str) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }

    pub fn pressed_retry_id(mut self, pressed_retry_id: &'static str) -> Self {
        self.pressed_retry_id = Some(pressed_retry_id);
        self
    }
}

impl RenderOnce for BackgroundTasks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            jobs,
            finished_count,
            on_cancel,
            on_retry,
            pressed_retry_id,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let share = queue_share_of(&jobs, finished_count);
        let is_closed = is_closed_of(&jobs, finished_count);
        let header_line = header_line_of(&jobs, finished_count);
        let list = use_presence_list(window, cx, &jobs, job_key_of, PresenceMode::Sync);
        let empty_presence = use_presence(window, cx, is_closed, motion);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Background jobs")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(QueueRing::new().share(share).is_closed(is_closed))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Background jobs"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(WordRoll::new().text(header_line)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Jobs")
                    .children(list.rows().into_iter().map(|row| {
                        JobRow::new(row.item, row.presence, motion)
                            .key(row.key)
                            .is_retry_pressed(pressed_retry_id == Some(row.key))
                            .on_cancel({
                                let on_cancel = on_cancel.clone();
                                move |event| on_cancel.call(event)
                            })
                            .on_retry({
                                let on_retry = on_retry.clone();
                                move |event| on_retry.call(event)
                            })
                    })),
            )
            .when(empty_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(rems(1.25)),
                            empty_presence.look(),
                        ]))
                        .child("Every job finished. Nothing runs in the background.")
                        .carried(empty_presence),
                )
            })
    }
}

pub struct Run14 {
    key: Key,
}

component!(Run14);
ndekoui_gpui::default_new!(Run14);

#[allow(dead_code)]
impl Run14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_clock_on = use_is_own_clock_on(
            window,
            cx,
            session.is_in_view(),
            is_autoplaying,
            state.is_handled,
        );
        let is_ticking = is_clock_on && is_busy_of(&state.jobs);
        let is_over = is_closed_of(&state.jobs, state.finished_count);
        let is_done_playing = session.is_finished() && !is_autoplaying;
        let can_replay = is_over && is_done_playing;
        let announcement = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let tick = use_callback(window, cx, {
            let session = session.clone();
            move |()| session.act(QueueAction::Tick)
        });
        use_interval(window, cx, tick, TICK_MS, is_ticking);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(23.0))
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    BackgroundTasks::new(state.jobs.clone())
                        .finished_count(state.finished_count)
                        .on_cancel({
                            let session = session.clone();
                            move |id: &'static str| session.act(QueueAction::Cancel(id))
                        })
                        .on_retry({
                            let session = session.clone();
                            move |id: &'static str| session.act(QueueAction::Retry(id))
                        })
                        .when_some(
                            pressed_id_of(session.pressed()),
                            |parent, pressed_retry_id| parent.pressed_retry_id(pressed_retry_id),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |()| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}
