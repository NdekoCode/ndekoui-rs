use gpui::{ClickEvent, Hsla, Role};
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_moving_value, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::{
    ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus, PlanStep, PlanStepPatch,
    RiskLevel, RunEvent, RunOutcome, RunSnapshot, RunStatus, StepStatus, Timespan, elapsed_of,
    format_duration, pending_approvals_of,
};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, SPRING, row_presence_of, spring_of};
use crate::components::lib::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, batch_of, reduce_batch, resting_of,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::scenario::{PAGE_ERROR, RUN_TITLE};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum StepKind {
    Thinking,
    Tools,
    Waiting,
    Writing,
}

impl StepKind {
    const fn label(self) -> &'static str {
        match self {
            Self::Thinking => "Thinking",
            Self::Tools => "Tools",
            Self::Waiting => "Waiting on you",
            Self::Writing => "Writing",
        }
    }

    fn color(self) -> Hsla {
        match self {
            Self::Thinking => theme().chart_3,
            Self::Tools => theme().chart_1,
            Self::Waiting => theme().warning,
            Self::Writing => theme().chart_2,
        }
    }
}

const KINDS: [StepKind; 4] = [
    StepKind::Thinking,
    StepKind::Tools,
    StepKind::Waiting,
    StepKind::Writing,
];

#[derive(Clone, Debug, PartialEq)]
struct RunSentence {
    step: PlanStep,
    kind: StepKind,
    approval: Option<ApprovalRequest>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RunTiming {
    status: RunStatus,
    started_at: Option<f64>,
    ended_at: Option<f64>,
}

impl RunTiming {
    fn timespan(self) -> Timespan {
        Timespan {
            started_at: self.started_at,
            ended_at: self.ended_at,
        }
    }
}

fn timing_of(run: &RunSnapshot) -> RunTiming {
    RunTiming {
        status: run.status,
        started_at: run.started_at,
        ended_at: run.ended_at,
    }
}

const fn status_label_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Not started",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

const fn status_variant_of(status: RunStatus) -> BadgeVariant {
    match status {
        RunStatus::Waiting => BadgeVariant::Warning,
        RunStatus::Done => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

const LIFT_Y: f64 = -3.0;

fn row_look() -> Look {
    Look::new()
        .relative()
        .rounded(theme().radius_xl)
        .px_2p5()
        .py_2()
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::OPACITY,
            200,
            Curve::OutStrong,
        )
}

fn is_live_run(run: RunTiming) -> bool {
    let is_running = run.status == RunStatus::Running;
    let is_waiting = run.status == RunStatus::Waiting;
    is_running || is_waiting
}

fn is_pending(approval: Option<&ApprovalRequest>) -> bool {
    let Some(approval) = approval else {
        return false;
    };
    approval.status == ApprovalStatus::Pending
}

fn pending_of(approval: Option<&ApprovalRequest>) -> Option<ApprovalRequest> {
    if is_pending(approval) {
        return approval.cloned();
    }
    None
}

fn mark_of(status: StepStatus, is_waiting: bool) -> CallStatus {
    if is_waiting {
        return CallStatus::Waiting;
    }
    match status {
        StepStatus::Upcoming => CallStatus::Queued,
        StepStatus::Running => CallStatus::Running,
        StepStatus::Done => CallStatus::Done,
        StepStatus::Failed => CallStatus::Failed,
        StepStatus::Skipped => CallStatus::Done,
    }
}

fn lift_of(is_lifted: bool, should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    if is_lifted {
        return LIFT_Y;
    }
    0.0
}

fn row_surface_of(is_lifted: bool, is_dimmed: bool) -> Look {
    if is_lifted {
        return Look::new().surface_raised();
    }
    if is_dimmed {
        return Look::new().opacity(0.55);
    }
    Look::new().opacity(1.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct KindShare {
    kind: StepKind,
    start: f64,
    share: f64,
}

const GROW_STEP_MS: u64 = 1000;

const MIN_TRACK_SHARE: f64 = 0.012;

fn grow_look() -> Look {
    Look::new()
        .transition(Moves::SIZE | Moves::MOVE, 1000, Curve::Linear)
        .motion_reduce(|look| look.no_transition())
}

fn glide_look() -> Look {
    Look::new()
        .transition(Moves::SIZE | Moves::MOVE, 300, Curve::InOutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn lead_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    GROW_STEP_MS as f64
}

fn travel_of(is_live: bool) -> Look {
    if is_live {
        return grow_look();
    }
    glide_look()
}

fn kind_total_of(sentences: &[RunSentence], kind: StepKind, now: f64) -> f64 {
    let mut total = 0.0;
    for sentence in sentences {
        if sentence.kind == kind {
            total += elapsed_of(sentence.step.timespan(), now);
        }
    }
    total
}

fn shares_of(sentences: &[RunSentence], now: f64) -> Vec<KindShare> {
    let totals = KINDS.map(|kind| kind_total_of(sentences, kind, now));
    let mut sum = 0.0;
    for total in totals {
        sum += total;
    }
    let whole = f64::max(1.0, sum);
    let mut shares = Vec::new();
    let mut start = 0.0;
    for (kind, total) in KINDS.into_iter().zip(totals) {
        let share = total / whole;
        shares.push(KindShare { kind, start, share });
        start += share;
    }
    shares
}

fn segment_style_of(segment: KindShare) -> Look {
    let color = segment.kind.color();
    Look::new()
        .bg(color)
        .left(relative(segment.start as f32))
        .w(relative(segment.share as f32))
}

fn boundary_style_of(segment: KindShare) -> Look {
    Look::new().translate_x(relative(segment.start as f32))
}

fn is_inside_bar(segment: &KindShare) -> bool {
    let is_past_start = segment.start > 0.0;
    let is_before_end = segment.start < 1.0;
    is_past_start && is_before_end
}

fn boundaries_of(shares: &[KindShare]) -> Vec<KindShare> {
    let later_shares = shares.iter().skip(1);
    let inside = later_shares.filter(|segment| is_inside_bar(segment));
    inside.copied().collect()
}

fn is_running_kind(sentences: &[RunSentence], kind: StepKind) -> bool {
    sentences.iter().any(|sentence| {
        let is_kind = sentence.kind == kind;
        let is_running = sentence.step.status == StepStatus::Running;
        is_kind && is_running
    })
}

fn dot_style_of(kind: StepKind) -> Look {
    let color = kind.color();
    Look::new().bg(color)
}

struct KindTime {
    key: Key,
    sentences: Vec<RunSentence>,
    kind: StepKind,
    is_live: bool,
}

component!(KindTime);

impl KindTime {
    #[track_caller]
    pub fn new(sentences: Vec<RunSentence>, kind: StepKind) -> Self {
        Self {
            key: Key::here(),
            sentences,
            kind,
            is_live: false,
        }
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }
}

impl RenderOnce for KindTime {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sentences,
            kind,
            is_live,
            ..
        } = self;

        let is_spending = is_running_kind(&sentences, kind);
        let is_ticking = is_live && is_spending;
        let now = use_live_now(window, cx, 100, is_ticking);
        let total = kind_total_of(&sentences, kind, now());
        let text = format_duration(total);
        div().look(Look::new().min_w_7().tabular()).child(text)
    }
}

struct TimeSplit {
    key: Key,
    sentences: Vec<RunSentence>,
    run: RunTiming,
}

component!(TimeSplit);

impl TimeSplit {
    #[track_caller]
    pub fn new(sentences: Vec<RunSentence>, run: RunTiming) -> Self {
        Self {
            key: Key::here(),
            sentences,
            run,
        }
    }
}

impl RenderOnce for TimeSplit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { sentences, run, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_live = is_live_run(run);
        let now = use_live_now(window, cx, GROW_STEP_MS, is_live);
        let lead = lead_of(should_reduce_motion());
        let reach = now() + lead;
        let shares = shares_of(&sentences, reach);
        let boundaries = boundaries_of(&shares);
        let travel = travel_of(is_live);
        let segment_look = cn([Look::new().absolute().top_0().bottom_0(), travel.clone()]);
        let boundary_look = cn([Look::new().absolute().inset_0(), travel]);
        div()
            .look(Look::new().flex().flex_col().gap_2p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .relative()
                            .h_2p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .children(shares.into_iter().map(|segment| {
                        div()
                            .id(segment.kind.label())
                            .look(cn([segment_look.clone(), segment_style_of(segment)]))
                    }))
                    .children(boundaries.into_iter().map(|segment| {
                        div()
                            .id(segment.kind.label())
                            .look(cn([boundary_look.clone(), boundary_style_of(segment)]))
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().card)
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .left_neg_px()
                                        .w_0p5(),
                                ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .gap_x_4()
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::List)
                    .aria_label("Time by kind")
                    .children(KINDS.into_iter().map(|kind| {
                        div()
                            .id(kind.label())
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(div().look(cn([
                                Look::new().size_2().rounded_full(),
                                dot_style_of(kind),
                            ])))
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(kind.label()),
                            )
                            .child(KindTime::new(sentences.clone(), kind).is_live(is_live))
                    })),
            )
    }
}

fn track_whole_of(run: RunTiming, reach: f64, window_ms: f64) -> f64 {
    let run_start = run.started_at.unwrap_or(reach);
    let run_end = run.ended_at.unwrap_or(reach);
    let spent = run_end - run_start;
    let longest = f64::max(1.0, spent);
    f64::max(longest, window_ms)
}

fn track_style_of(sentence: &RunSentence, run: RunTiming, reach: f64, window_ms: f64) -> Look {
    let whole = track_whole_of(run, reach, window_ms);
    let run_start = run.started_at.unwrap_or(reach);
    let step_start = sentence.step.started_at.unwrap_or(reach);
    let step_elapsed = elapsed_of(sentence.step.timespan(), reach);
    let waited = step_start - run_start;
    let start_share = waited / whole;
    let share = step_elapsed / whole;
    let shown_share = f64::max(share, MIN_TRACK_SHARE);
    let color = sentence.kind.color();
    Look::new()
        .bg(color)
        .left(relative(start_share as f32))
        .w(relative(shown_share as f32))
}

/// A running step grows from its start.
fn track_birth_of(is_running: bool) -> Look {
    if is_running {
        return Look::new().starting(|look| look.w(relative(0.0)));
    }
    Look::new()
}

struct StepTrack {
    key: Key,
    sentence: RunSentence,
    run: RunTiming,
    window_ms: f64,
}

component!(StepTrack);

impl StepTrack {
    #[track_caller]
    pub fn new(sentence: RunSentence, run: RunTiming) -> Self {
        Self {
            key: Key::here(),
            sentence,
            run,
            window_ms: 0.0,
        }
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }
}

impl RenderOnce for StepTrack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sentence,
            run,
            window_ms,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_live = is_live_run(run);
        let is_running = sentence.step.status == StepStatus::Running;
        let now = use_live_now(window, cx, GROW_STEP_MS, is_live);
        let time = now();
        let step_start = sentence.step.started_at.unwrap_or(time);
        let present = f64::max(time, step_start);
        let lead = lead_of(should_reduce_motion());
        let reach = present + lead;
        let style = track_style_of(&sentence, run, reach, window_ms);
        let travel = travel_of(is_live);
        let birth = track_birth_of(is_running);
        let look = cn([Look::new().absolute().top_0().bottom_0(), travel, birth]);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .relative()
                    .block()
                    .h_1()
                    .overflow_hidden()
                    .rounded_full(),
            )
            .data("aria-hidden", true)
            .child(div().look(cn([look, style])))
    }
}

struct ApprovalAsk {
    key: Key,
    approval: ApprovalRequest,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
}

component!(ApprovalAsk);

impl ApprovalAsk {
    #[track_caller]
    pub fn new(approval: ApprovalRequest) -> Self {
        Self {
            key: Key::here(),
            approval,
            is_approve_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for ApprovalAsk {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            approval,
            is_approve_pressed,
            on_approve,
            on_deny,
            ..
        } = self;

        let approve_id = approval.id.clone();
        let deny_id = approval.id.clone();
        div()
            .look(Look::new().flex().flex_col().gap_3().pt_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(approval.title.clone()),
                    )
                    .when_some(approval.detail, |parent, detail| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mt_1()
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(detail),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Button::new()
                            .look(pressed_solid_of(is_approve_pressed))
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_: ClickEvent| on_approve.call(approve_id.clone()))
                            .child(CheckIcon::new())
                            .child("Approve"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().px_0())
                            .r#type("button")
                            .variant(ButtonVariant::Link)
                            .size(ButtonSize::Sm)
                            .on_click(move |_: ClickEvent| on_deny.call(deny_id.clone()))
                            .child("Deny"),
                    ),
            )
    }
}

const DEFAULT_EASE: CubicBezier = CubicBezier::new(0.25, 0.1, 0.35, 1.0);

const WORD_SWAP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: Transition::tween(0.2, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.2, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

const WORD_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: Transition::tween(0.15, DEFAULT_EASE),
    delay: 0.0,
    exit_transition: Transition::tween(0.15, DEFAULT_EASE),
    exit_delay: 0.0,
};

fn word_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return WORD_FADE;
    }
    WORD_SWAP
}

#[derive(Clone, Debug, PartialEq)]
struct SentenceWord {
    key: String,
    text: String,
}

fn words_of(text: &str) -> Vec<SentenceWord> {
    let words = text.split(' ').enumerate();
    let keyed = words.map(|(index, word)| SentenceWord {
        key: format!("{index}:{word}"),
        text: format!("{word} "),
    });
    keyed.collect()
}

struct SentenceText {
    key: Key,
    text: String,
}

component!(SentenceText);

impl SentenceText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SentenceText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = word_motion_of(reduce);
        let slide = use_layout_slide(window, cx);
        slide.follow(&text, &SPRING, reduce);
        let words = words_of(&text);
        let rows = use_presence_list(
            window,
            cx,
            &words,
            |word: &SentenceWord| word.key.clone(),
            PresenceMode::PopLayout,
        );
        let word_rows = rows.rows();
        div()
            .look(
                Look::new()
                    .relative()
                    .min_w_0()
                    .flex_1()
                    .text_size(px(13.0))
                    .line_height(rems(1.25)),
            )
            .child(div().look(Look::new().sr_only()).child(text))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap())
                    .data("aria-hidden", true)
                    .children(
                        word_rows
                            .into_iter()
                            .map(|row| WordItem::new(row.item, row.presence, motion).key(row.key)),
                    ),
            )
    }
}

struct WordItem {
    key: Key,
    word: SentenceWord,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(WordItem);

impl WordItem {
    #[track_caller]
    pub fn new(word: SentenceWord, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            word,
            presence,
            motion,
        }
    }
}

impl RenderOnce for WordItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            word,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().whitespace_nowrap(), presence.look()]))
            .child(word.text)
            .carried(presence)
    }
}

fn kept_ask_of(sentence: &RunSentence, previous: Option<&ApprovalRequest>) -> ApprovalRequest {
    let asking = pending_of(sentence.approval.as_ref());
    let kept = asking.or_else(|| previous.cloned());
    kept.unwrap_or_default()
}

fn detail_text_of(step: &PlanStep) -> String {
    let detail = step.detail.clone();
    detail.unwrap_or_default()
}

struct SentenceRow {
    key: Key,
    sentence: RunSentence,
    run: RunTiming,
    window_ms: f64,
    is_dimmed: bool,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
}

component!(SentenceRow);

impl SentenceRow {
    #[track_caller]
    pub fn new(sentence: RunSentence, run: RunTiming) -> Self {
        Self {
            key: Key::here(),
            sentence,
            run,
            window_ms: 0.0,
            is_dimmed: false,
            is_approve_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for SentenceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sentence,
            run,
            window_ms,
            is_dimmed,
            is_approve_pressed,
            on_approve,
            on_deny,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let row_motion = row_presence_of(reduce);
        let is_lifted = is_pending(sentence.approval.as_ref());
        let status = sentence.step.status;
        let is_running = status == StepStatus::Running;
        let is_failed = status == StepStatus::Failed;
        let has_detail = sentence.step.detail.is_some();
        let has_failure_detail = is_failed && has_detail;
        let has_started = sentence.step.started_at.is_some();
        let mark = mark_of(status, is_lifted);
        let title = sentence.step.title.clone();
        let detail = detail_text_of(&sentence.step);
        let timespan = sentence.step.timespan();
        let ask = use_presence(window, cx, is_lifted, row_motion);
        let kept_ask = use_hook(window, cx, || CopyValue::new(ApprovalRequest::default()));
        let previous_ask = kept_ask.peek().clone();
        let asking = kept_ask_of(&sentence, Some(&previous_ask));
        *kept_ask.write() = asking.clone();
        let surface = row_surface_of(is_lifted, is_dimmed);
        let own_row_look = cn([row_look(), surface]);
        let lift_y = lift_of(is_lifted, reduce);
        let spring = spring_of(reduce);
        let lift = use_moving_value(window, cx, lift_y, &spring, 0.0);
        let row_style = Look::new().translate_y(px(lift as f32));
        div()
            .look(cn([own_row_look, row_style]))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        CallStatusMark::new()
                            .look(Look::new().mt_0p5())
                            .status(mark),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_3(),
                                    )
                                    .child(SentenceText::new().text(title))
                                    .when(has_started, |parent| {
                                        parent.child(
                                            LiveDuration::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .min_w_8()
                                                        .flex_shrink_0()
                                                        .text_right()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .item(timespan)
                                                .is_running(is_running),
                                        )
                                    }),
                            )
                            .when(has_failure_detail, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(detail),
                                )
                            })
                            .child(StepTrack::new(sentence, run).window_ms(window_ms)),
                    ),
            )
            .when(ask.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden().pl_7(), ask.look()]))
                        .child(
                            ApprovalAsk::new(asking)
                                .is_approve_pressed(is_approve_pressed)
                                .on_approve(move |event| on_approve.call(event))
                                .on_deny(move |event| on_deny.call(event)),
                        )
                        .carried(ask),
                )
            })
    }
}

fn has_started_step(sentence: &RunSentence) -> bool {
    sentence.step.status != StepStatus::Upcoming
}

fn started_of(sentences: &[RunSentence]) -> Vec<RunSentence> {
    let started = sentences
        .iter()
        .filter(|sentence| has_started_step(sentence));
    started.cloned().collect()
}

fn has_lifted_of(sentences: &[RunSentence]) -> bool {
    sentences
        .iter()
        .any(|sentence| is_pending(sentence.approval.as_ref()))
}

struct RunInSentences {
    key: Key,
    title: String,
    run: RunTiming,
    sentences: Vec<RunSentence>,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
    window_ms: f64,
    is_approve_pressed: bool,
}

component!(RunInSentences);

impl RunInSentences {
    #[track_caller]
    pub fn new(run: RunTiming, sentences: Vec<RunSentence>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            run,
            sentences,
            on_approve: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
            window_ms: 0.0,
            is_approve_pressed: false,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }
}

impl RenderOnce for RunInSentences {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            run,
            sentences,
            on_approve,
            on_deny,
            window_ms,
            is_approve_pressed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let started = started_of(&sentences);
        let has_lifted = has_lifted_of(&started);
        let has_no_steps = started.is_empty();
        let variant = status_variant_of(run.status);
        let label = status_label_of(run.status);
        let has_started = run.started_at.is_some();
        let is_live = is_live_run(run);
        let list = use_presence_list(
            window,
            cx,
            &started,
            |sentence: &RunSentence| sentence.step.id.clone(),
            PresenceMode::Sync,
        );
        let sentence_rows = list.rows();
        let section_label = title.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label(section_label)
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(title),
                            )
                            .when(has_started, |parent| {
                                parent.child(
                                    LiveDuration::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .item(run.timespan())
                                        .is_running(is_live),
                                )
                            }),
                    )
                    .child(
                        Badge::new().variant(variant).child(
                            Swap::new()
                                .swap_key(run.status.name())
                                .content(move || label),
                        ),
                    ),
            )
            .child(TimeSplit::new(started, run))
            .child(
                div()
                    .look(Look::new().mx_neg_2p5().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Steps")
                    .children(sentence_rows.into_iter().map(|row| {
                        let is_dimmed = has_lifted && !is_pending(row.item.approval.as_ref());
                        SentenceItem::new(row.item, row.presence, row_motion, run)
                            .key(row.key)
                            .is_dimmed(is_dimmed)
                            .window_ms(window_ms)
                            .is_approve_pressed(is_approve_pressed)
                            .on_approve({
                                let on_approve = on_approve.clone();
                                move |event| on_approve.call(event)
                            })
                            .on_deny({
                                let on_deny = on_deny.clone();
                                move |event| on_deny.call(event)
                            })
                    })),
            )
            .when(has_no_steps, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child("The steps show here as the agent takes them"),
                )
            })
    }
}

struct SentenceItem {
    key: Key,
    sentence: RunSentence,
    presence: PresenceRow,
    motion: PresenceMotion,
    run: RunTiming,
    window_ms: f64,
    is_dimmed: bool,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
}

component!(SentenceItem);

impl SentenceItem {
    #[track_caller]
    pub fn new(
        sentence: RunSentence,
        presence: PresenceRow,
        motion: PresenceMotion,
        run: RunTiming,
    ) -> Self {
        Self {
            key: Key::here(),
            sentence,
            presence,
            motion,
            run,
            window_ms: 0.0,
            is_dimmed: false,
            is_approve_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn window_ms(mut self, window_ms: f64) -> Self {
        self.window_ms = window_ms;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(String) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for SentenceItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sentence,
            presence,
            motion,
            run,
            window_ms,
            is_dimmed,
            is_approve_pressed,
            on_approve,
            on_deny,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(
                SentenceRow::new(sentence, run)
                    .window_ms(window_ms)
                    .is_dimmed(is_dimmed)
                    .is_approve_pressed(is_approve_pressed)
                    .on_approve(move |event| on_approve.call(event))
                    .on_deny(move |event| on_deny.call(event)),
            )
            .carried(presence)
    }
}

const SEND_ID: &str = "send-email";

const DECIDE_AFTER_MS: f64 = 2500.0;

const WINDOW_MS: f64 = 12_000.0;

const LOOP_AFTER_MS: f64 = 3000.0;

fn step_kind_of(step_id: &str) -> StepKind {
    match step_id {
        "search" | "page" | "page-again" | "sheet" | "send" => StepKind::Tools,
        "draft" | "summary" => StepKind::Writing,
        "approve" => StepKind::Waiting,
        _ => StepKind::Thinking,
    }
}

fn upcoming(id: &str, title: &str) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        status: StepStatus::Upcoming,
        ..PlanStep::default()
    }
}

fn plan() -> Vec<PlanStep> {
    vec![
        upcoming("scope", "Working out what the review needs"),
        upcoming("search", "Searching the web for Brightmoor prices"),
        upcoming("page", "Reading the Brightmoor pricing page"),
        upcoming("page-again", "Reading the pricing page again"),
        upcoming("sheet", "Reading the Q3 invoices spreadsheet"),
        upcoming("compare", "Comparing invoice lines with the list price"),
        upcoming("draft", "Writing the email to Brightmoor accounts"),
        upcoming("approve", "Waiting for you to approve the email"),
        upcoming("send", "Sending the email to Brightmoor accounts"),
        upcoming("summary", "Writing the summary for the finance team"),
    ]
}

fn send_approval() -> ApprovalRequest {
    ApprovalRequest {
        id: SEND_ID.to_string(),
        title: "Send the Q3 pricing review to accounts@brightmoor-supply.example".to_string(),
        risk: RiskLevel::Medium,
        status: ApprovalStatus::Pending,
        detail: Some(
            "186 words with the comparison attached. It asks for $1,840.20 back.".to_string(),
        ),
        ..ApprovalRequest::default()
    }
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "brightmoor-sentences".to_string(),
        title: RUN_TITLE.to_string(),
        ..RunSnapshot::default()
    }
}

fn step_patch(id: &str, patch: PlanStepPatch) -> RunEvent {
    RunEvent::StepUpdated {
        id: id.to_string(),
        patch,
    }
}

fn started(id: &str) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(StepStatus::Running),
        ..PlanStepPatch::default()
    };
    step_patch(id, patch)
}

fn ended(id: &str, title: &str) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(StepStatus::Done),
        title: Some(title.to_string()),
        ..PlanStepPatch::default()
    };
    step_patch(id, patch)
}

fn failed(id: &str, title: &str, detail: &str) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(StepStatus::Failed),
        title: Some(title.to_string()),
        detail: Some(detail.to_string()),
        ..PlanStepPatch::default()
    };
    step_patch(id, patch)
}

fn page_failed() -> RunEvent {
    failed(
        "page",
        "Could not read the Brightmoor pricing page",
        PAGE_ERROR,
    )
}

fn resolved(decision: ApprovalDecision) -> RunEvent {
    RunEvent::ApprovalResolved {
        id: SEND_ID.to_string(),
        decision,
        scope: None,
    }
}

fn approved() -> RunBatch {
    batch_of(vec![
        resolved(ApprovalDecision::Approved),
        ended("approve", "You approved the email"),
    ])
}

fn denied() -> RunBatch {
    batch_of(vec![
        resolved(ApprovalDecision::Denied),
        failed(
            "approve",
            "You stopped the email",
            "The draft stays in the outbox",
        ),
        RunEvent::RunFinished(RunOutcome::Cancelled),
    ])
}

fn has_decided(run: &RunSnapshot) -> bool {
    let pending = pending_approvals_of(run);
    pending.is_empty()
}

fn is_stopped(run: &RunSnapshot) -> bool {
    run.status == RunStatus::Cancelled
}

fn script() -> Vec<RunStep> {
    let approve = SessionStep::new(DECIDE_AFTER_MS, approved())
        .by(StepBy::Person)
        .press("approve")
        .answered_when(has_decided);
    vec![
        batch(
            400.0,
            vec![
                RunEvent::RunStarted { title: None },
                RunEvent::PlanSet(plan()),
                started("scope"),
            ],
        ),
        batch(
            900.0,
            vec![
                ended("scope", "Worked out what the review needs"),
                started("search"),
            ],
        ),
        batch(
            1000.0,
            vec![
                ended("search", "Searched the web for Brightmoor prices"),
                started("page"),
            ],
        ),
        batch(600.0, vec![page_failed()]),
        batch(200.0, vec![started("page-again")]),
        batch(
            800.0,
            vec![
                ended("page-again", "Read the pricing page again"),
                started("sheet"),
            ],
        ),
        batch(
            700.0,
            vec![
                ended("sheet", "Read the Q3 invoices spreadsheet"),
                started("compare"),
            ],
        ),
        batch(
            800.0,
            vec![
                ended("compare", "Found six invoice lines above the list price"),
                started("draft"),
            ],
        ),
        batch(
            1400.0,
            vec![
                ended("draft", "Wrote the email to Brightmoor accounts"),
                started("approve"),
                RunEvent::ApprovalRequested(send_approval()),
            ],
        ),
        approve,
        batch(300.0, vec![started("send")]),
        batch(
            600.0,
            vec![
                ended("send", "Sent the email to Brightmoor accounts"),
                started("summary"),
            ],
        ),
        batch(
            1000.0,
            vec![
                ended("summary", "Wrote the summary for the finance team"),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
    ]
}

fn session_config() -> SessionConfig<RunSnapshot, RunBatch> {
    let first = initial_run();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_batch_at);
    let config = SessionConfig::new(reduce_batch, first, resting, steps, LOOP_AFTER_MS);
    config.hold_while(is_stopped)
}

fn sentence_of(step: &PlanStep, approval: Option<&ApprovalRequest>) -> RunSentence {
    let kind = step_kind_of(&step.id);
    let waits = step.id == "approve";
    let mut sentence = RunSentence {
        step: step.clone(),
        kind,
        approval: None,
    };
    if waits {
        sentence.approval = approval.cloned();
    }
    sentence
}

fn sentences_of(run: &RunSnapshot) -> Vec<RunSentence> {
    let approval = run.approvals.iter().find(|request| request.id == SEND_ID);
    let sentences = run.plan.iter().map(|step| sentence_of(step, approval));
    sentences.collect()
}

fn announcement_of(run: &RunSnapshot) -> String {
    let pending = pending_approvals_of(run);
    if let Some(first) = pending.first() {
        return format!("Waiting on you: {}", first.title);
    }
    if run.status == RunStatus::Done {
        return "The run finished".to_string();
    }
    if run.status == RunStatus::Cancelled {
        return "The run stopped before sending the email".to_string();
    }
    let running = run
        .plan
        .iter()
        .find(|step| step.status == StepStatus::Running);
    let Some(running) = running else {
        return String::new();
    };
    running.title.clone()
}

pub struct Run03 {
    key: Key,
}

component!(Run03);
ndekoui_gpui::default_new!(Run03);

#[allow(dead_code)]
impl Run03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_ended = state.ended_at.is_some();
        let can_replay = is_ended && !is_autoplaying;
        let run = timing_of(&state);
        let sentences = sentences_of(&state);
        let announcement = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_approve_pressed = session.pressed() == Some("approve");
        let kept = use_kept_height(window, cx);
        let approve = move |_: String| session.act(approved());
        let deny = move |_: String| session.act(denied());
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(53.5))
                    .w_full()
                    .max_w(rems(36.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    RunInSentences::new(run, sentences)
                        .title(state.title)
                        .on_approve(approve)
                        .on_deny(deny)
                        .window_ms(WINDOW_MS)
                        .is_approve_pressed(is_approve_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay(move |()| session.restart()),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}
