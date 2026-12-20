use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::agent_run::{
    ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus, PlanStep, PlanStepPatch,
    RiskLevel, RunEvent, RunOutcome, RunSnapshot, RunStatus, StepStatus, Timespan, elapsed_of,
    format_duration, pending_approvals_of,
};
use crate::components::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::motion_presets::{EASE_OUT_STRONG, SPRING, row_presence_of, spring_of};
use crate::components::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, batch_of, reduce_batch, resting_of,
};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::call_status::CallStatusMark;
use crate::components::chat_motion::Swap;
use crate::components::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::scenario::{PAGE_ERROR, RUN_TITLE};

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

    const fn color(self) -> &'static str {
        match self {
            Self::Thinking => "var(--chart-3)",
            Self::Tools => "var(--chart-1)",
            Self::Waiting => "var(--warning)",
            Self::Writing => "var(--chart-2)",
        }
    }
}

const KINDS: [StepKind; 4] = [
    StepKind::Thinking,
    StepKind::Tools,
    StepKind::Waiting,
    StepKind::Writing,
];

/// A step of the plan, the kind of time it spends, and the request it waits
/// on; while that request is pending the step lifts out of the list.
#[derive(Clone, Debug, PartialEq)]
struct RunSentence {
    step: PlanStep,
    kind: StepKind,
    approval: Option<ApprovalRequest>,
}

/// Where the run stands and when it started and ended.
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

/// `RUN_STATUS_LOOK`: the word of the run's badge.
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

/// `RUN_STATUS_LOOK`: the tone of the run's badge.
const fn status_variant_of(status: RunStatus) -> BadgeVariant {
    match status {
        RunStatus::Waiting => BadgeVariant::Warning,
        RunStatus::Done => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

const LIFT_Y: f64 = -3.0;

const ROW: &str = "relative rounded-xl px-2.5 py-2 transition-[background-color,box-shadow,opacity] duration-200 ease-(--ease-out-strong)";

/// The fades the row's classes set: an inline `transition` replaces them,
/// so the lift lists them again.
const ROW_FADES: &str = "background-color 200ms var(--ease-out-strong), box-shadow 200ms var(--ease-out-strong), opacity 200ms var(--ease-out-strong)";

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

fn row_surface_of(is_lifted: bool, is_dimmed: bool) -> &'static str {
    if is_lifted {
        return "surface-raised";
    }
    if is_dimmed {
        return "opacity-55";
    }
    "opacity-100"
}

/// Where the row stands, as motion's server render writes it.
fn lift_look_of(lift_y: f64) -> String {
    if lift_y == 0.0 {
        return "transform:none".to_string();
    }
    let lift_text = number_text(lift_y);
    format!("transform:translateY({lift_text}px)")
}

/// The row's inline style: where it stands, and once the page is live, the
/// spring that moves it there next to the fades of its classes.
fn lift_style_of(lift_y: f64, is_live: bool, spring: Transition) -> String {
    let look = lift_look_of(lift_y);
    if !is_live {
        return look;
    }
    let timing = spring.css_timing();
    let lift = timing.transition("transform");
    format!("{look};transition:{lift}, {ROW_FADES}")
}

/// Where a kind starts on the bar and how much of it is its own, both from
/// 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct KindShare {
    kind: StepKind,
    start: f64,
    share: f64,
}

/// The bar and the tracks are drawn one step ahead and travel there at a
/// constant speed, so one transition plays per step. `GROW` below lasts
/// exactly as long.
const GROW_STEP_MS: u64 = 1000;

const MIN_TRACK_SHARE: f64 = 0.012;

const GROW: &str = "transition-transform duration-1000 ease-linear motion-reduce:transition-none";

const GLIDE: &str =
    "transition-transform duration-300 ease-(--ease-in-out-strong) motion-reduce:transition-none";

/// Without motion nothing travels, so nothing is drawn ahead of the present.
fn lead_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    GROW_STEP_MS as f64
}

fn travel_of(is_live: bool) -> &'static str {
    if is_live {
        return GROW;
    }
    GLIDE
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

/// A segment is the whole bar, moved to its start and scaled to its share:
/// no width to lay out.
fn segment_style_of(segment: KindShare) -> String {
    let offset = segment.start * 100.0;
    let offset_text = number_text(offset);
    let share_text = number_text(segment.share);
    let color = segment.kind.color();
    format!("background-color:{color};transform:translateX({offset_text}%) scaleX({share_text})")
}

/// A gap between two segments: a mark of the surface behind the bar, moved
/// to where they meet.
fn boundary_style_of(segment: KindShare) -> String {
    let offset = segment.start * 100.0;
    let offset_text = number_text(offset);
    format!("transform:translateX({offset_text}%)")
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

fn dot_style_of(kind: StepKind) -> String {
    let color = kind.color();
    format!("background-color:{color}")
}

/// Only the figure of the kind being spent ticks: the three others hold
/// still.
#[component]
fn KindTime(sentences: Vec<RunSentence>, kind: StepKind, is_live: bool) -> Element {
    let is_spending = is_running_kind(&sentences, kind);
    let is_ticking = is_live && is_spending;
    let now = use_live_now(100, is_ticking);
    let total = kind_total_of(&sentences, kind, now());
    let text = format_duration(total);
    rsx! {
        span { class: "inline-block min-w-7 tabular-nums", "{text}" }
    }
}

/// The time of the run split by kind: one bar and a figure per kind.
#[component]
fn TimeSplit(sentences: Vec<RunSentence>, run: RunTiming) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_live = is_live_run(run);
    let now = use_live_now(GROW_STEP_MS, is_live);
    let lead = lead_of(should_reduce_motion());
    let reach = now() + lead;
    let shares = shares_of(&sentences, reach);
    let boundaries = boundaries_of(&shares);
    let travel = travel_of(is_live);
    let segment_class = cn(&["absolute inset-0 origin-left", travel]);
    let boundary_class = cn(&["absolute inset-0", travel]);
    rsx! {
        div { class: "flex flex-col gap-2.5",
            div {
                "aria-hidden": "true",
                class: "bg-foreground/[0.05] relative h-2.5 overflow-hidden rounded-full",
                for segment in shares {
                    span {
                        key: "{segment.kind.label()}",
                        class: segment_class.clone(),
                        style: segment_style_of(segment),
                    }
                }
                for segment in boundaries {
                    span {
                        key: "{segment.kind.label()}",
                        class: boundary_class.clone(),
                        style: boundary_style_of(segment),
                        span { class: "bg-card absolute inset-y-0 -start-px w-0.5" }
                    }
                }
            }
            ul {
                "aria-label": "Time by kind",
                class: "flex flex-wrap gap-x-4 gap-y-1 text-xs",
                for kind in KINDS {
                    li {
                        key: "{kind.label()}",
                        class: "flex items-center gap-1.5",
                        span {
                            class: "size-2 rounded-full",
                            style: dot_style_of(kind),
                        }
                        span { class: "text-muted-foreground", "{kind.label()}" }
                        KindTime {
                            sentences: sentences.clone(),
                            kind,
                            is_live,
                        }
                    }
                }
            }
        }
    }
}

fn track_whole_of(run: RunTiming, reach: f64, window_ms: f64) -> f64 {
    let run_start = run.started_at.unwrap_or(reach);
    let run_end = run.ended_at.unwrap_or(reach);
    let spent = run_end - run_start;
    let longest = f64::max(1.0, spent);
    f64::max(longest, window_ms)
}

/// A track is the whole lane, moved to where its step starts and scaled to
/// how long it took.
fn track_style_of(sentence: &RunSentence, run: RunTiming, reach: f64, window_ms: f64) -> String {
    let whole = track_whole_of(run, reach, window_ms);
    let run_start = run.started_at.unwrap_or(reach);
    let step_start = sentence.step.started_at.unwrap_or(reach);
    let step_elapsed = elapsed_of(sentence.step.timespan(), reach);
    let waited = step_start - run_start;
    let start_share = waited / whole;
    let share = step_elapsed / whole;
    let shown_share = f64::max(share, MIN_TRACK_SHARE);
    let offset = start_share * 100.0;
    let offset_text = number_text(offset);
    let share_text = number_text(shown_share);
    let color = sentence.kind.color();
    format!(
        "background-color:{color};transform:translateX({offset_text}%) scaleX({share_text});--track-from:{offset_text}%"
    )
}

/// A step that is running starts from nothing, so its track is seen growing
/// from the first frame.
fn track_birth_of(is_running: bool) -> &'static str {
    if is_running {
        return "starting:[transform:translateX(var(--track-from))_scaleX(0)]";
    }
    ""
}

/// Where a step sits in the run and how long it took, as a lane.
#[component]
fn StepTrack(sentence: RunSentence, run: RunTiming, window_ms: f64) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_live = is_live_run(run);
    let is_running = sentence.step.status == StepStatus::Running;
    let now = use_live_now(GROW_STEP_MS, is_live);
    let time = now();
    let step_start = sentence.step.started_at.unwrap_or(time);
    let present = f64::max(time, step_start);
    let lead = lead_of(should_reduce_motion());
    let reach = present + lead;
    let style = track_style_of(&sentence, run, reach, window_ms);
    let travel = travel_of(is_live);
    let birth = track_birth_of(is_running);
    let class = cn(&["absolute inset-0 origin-left", travel, birth]);
    rsx! {
        span {
            "aria-hidden": "true",
            class: "bg-foreground/[0.06] relative block h-1 overflow-hidden rounded-full",
            span { class, style }
        }
    }
}

/// The request a step waits on, with Approve and Deny.
#[component]
fn ApprovalAsk(
    approval: ApprovalRequest,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
) -> Element {
    let approve_id = approval.id.clone();
    let deny_id = approval.id.clone();
    rsx! {
        div { class: "flex flex-col gap-3 pt-3",
            div { class: "bg-foreground/[0.03] rounded-lg p-3",
                p { class: "text-[13px] font-medium", "{approval.title}" }
                if let Some(detail) = approval.detail {
                    p { class: "text-muted-foreground mt-1 text-xs leading-5", "{detail}" }
                }
            }
            div { class: "flex items-center gap-3",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_: MouseEvent| on_approve.call(approve_id.clone()),
                    class: pressed_solid_of(is_approve_pressed),
                    CheckIcon {}
                    "Approve"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Link,
                    size: ButtonSize::Sm,
                    onclick: move |_: MouseEvent| on_deny.call(deny_id.clone()),
                    class: "px-0",
                    "Deny"
                }
            }
        }
    }
}

/// Motion's own ease, which a transition that gives only a duration plays.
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

/// A word of a sentence, known by its place and its text.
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

/// A step sentence wraps, so it rewrites itself word by word: a word that
/// changed leaves and its replacement rises in, a word that stayed slides
/// to its new place, once per rewrite.
#[component]
fn SentenceText(text: String) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = word_motion_of(reduce);
    let slide = use_layout_slide();
    // Measures the words before the new sentence changes the page.
    slide.follow(&text, &SPRING, reduce);
    let words = words_of(&text);
    let rows = use_presence_list(
        &words,
        |word: &SentenceWord| word.key.clone(),
        PresenceMode::PopLayout,
    );
    let word_rows = rows.rows();
    rsx! {
        span { class: "relative min-w-0 flex-1 text-[13px] leading-5",
            span { class: "sr-only", "{text}" }
            span {
                "aria-hidden": "true",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for row in word_rows {
                    WordItem {
                        key: "{row.key}",
                        word: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}

/// One word, entering, at rest or leaving.
#[component]
fn WordItem(word: SentenceWord, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-block whitespace-pre",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{word.text}"
        }
    }
}

/// The request a lifted row asks keeps its last look while it leaves.
fn kept_ask_of(sentence: &RunSentence, previous: Option<&ApprovalRequest>) -> ApprovalRequest {
    let asking = pending_of(sentence.approval.as_ref());
    let kept = asking.or_else(|| previous.cloned());
    kept.unwrap_or_default()
}

fn detail_text_of(step: &PlanStep) -> String {
    let detail = step.detail.clone();
    detail.unwrap_or_default()
}

/// One step told as a sentence, with its time, its lane and its request.
#[component]
fn SentenceRow(
    sentence: RunSentence,
    run: RunTiming,
    window_ms: f64,
    is_dimmed: bool,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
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
    let ask = use_presence(is_lifted, row_motion);
    let mut kept_ask = use_hook(|| CopyValue::new(ApprovalRequest::default()));
    let previous_ask = kept_ask.peek().clone();
    let asking = kept_ask_of(&sentence, Some(&previous_ask));
    *kept_ask.write() = asking.clone();
    let mut is_live = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || is_live.set(true));
    let surface = row_surface_of(is_lifted, is_dimmed);
    let row_class = cn(&[ROW, surface]);
    let lift_y = lift_of(is_lifted, reduce);
    let spring = spring_of(reduce);
    let row_style = lift_style_of(lift_y, is_live(), spring);
    rsx! {
        div { class: row_class, style: row_style,
            div { class: "flex items-start gap-3",
                CallStatusMark { status: mark, class: "mt-0.5" }
                div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
                    div { class: "flex items-baseline justify-between gap-3",
                        SentenceText { text: title }
                        if has_started {
                            LiveDuration {
                                item: timespan,
                                is_running,
                                class: "text-muted-foreground min-w-8 shrink-0 text-end text-xs",
                            }
                        }
                    }
                    if has_failure_detail {
                        p { class: "text-destructive-ink text-xs", "{detail}" }
                    }
                    StepTrack { sentence, run, window_ms }
                }
            }
            if ask.is_mounted() {
                div {
                    class: "overflow-hidden ps-7",
                    style: ask.style(),
                    "data-ndekoui-presence": ask.mark(),
                    onmounted: move |event| ask.on_mounted(event),
                    ApprovalAsk {
                        approval: asking,
                        is_approve_pressed,
                        on_approve,
                        on_deny,
                    }
                }
            }
        }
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

/// A run told as one sentence per step, with the time each kind of work
/// took; a step that waits on a person lifts out and asks.
#[component]
fn RunInSentences(
    #[props(into)] title: String,
    run: RunTiming,
    sentences: Vec<RunSentence>,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
    /// How long each track spans from the start of the run. While the run
    /// fits in it a finished track never moves and the running one only
    /// grows.
    window_ms: f64,
    /// Shows Approve held down, for a demonstration that presses it.
    is_approve_pressed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let started = started_of(&sentences);
    let has_lifted = has_lifted_of(&started);
    let has_no_steps = started.is_empty();
    let variant = status_variant_of(run.status);
    let label = status_label_of(run.status);
    let has_started = run.started_at.is_some();
    let is_live = is_live_run(run);
    let list = use_presence_list(
        &started,
        |sentence: &RunSentence| sentence.step.id.clone(),
        PresenceMode::Sync,
    );
    let sentence_rows = list.rows();
    let section_label = title.clone();
    rsx! {
        section {
            "aria-label": section_label,
            class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-start justify-between gap-3",
                div { class: "min-w-0",
                    h3 { class: "text-sm font-medium text-balance", "{title}" }
                    if has_started {
                        LiveDuration {
                            item: run.timespan(),
                            is_running: is_live,
                            class: "text-muted-foreground text-xs",
                        }
                    }
                }
                Badge { variant,
                    Swap { swap_key: run.status.name(), "{label}" }
                }
            }
            TimeSplit { sentences: started, run }
            ol { "aria-label": "Steps", class: "-mx-2.5 flex flex-col",
                for row in sentence_rows {
                    SentenceItem {
                        key: "{row.key}",
                        is_dimmed: has_lifted && !is_pending(row.item.approval.as_ref()),
                        sentence: row.item,
                        presence: row.presence,
                        motion: row_motion,
                        run,
                        window_ms,
                        is_approve_pressed,
                        on_approve,
                        on_deny,
                    }
                }
            }
            if has_no_steps {
                p { class: "text-muted-foreground text-[13px]",
                    "The steps show here as the agent takes them"
                }
            }
        }
    }
}

/// One step of the list, entering, at rest or leaving.
#[component]
fn SentenceItem(
    sentence: RunSentence,
    presence: PresenceRow,
    motion: PresenceMotion,
    run: RunTiming,
    window_ms: f64,
    is_dimmed: bool,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            SentenceRow {
                sentence,
                run,
                window_ms,
                is_dimmed,
                is_approve_pressed,
                on_approve,
                on_deny,
            }
        }
    }
}

const SEND_ID: &str = "send-email";

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

/// The run takes about eleven seconds with its approval, so every track
/// fits in a window that never moves.
const WINDOW_MS: f64 = 12_000.0;

const LOOP_AFTER_MS: f64 = 3000.0;

/// `STEP_KINDS`: the kind of time a step spends.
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

/// Each step is told in the present while it runs and rewritten in the past
/// when it ends.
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

/// A run told in sentences, one per step, rewritten as each step ends, with
/// a bar of the time spent thinking, using tools, waiting and writing.
#[component]
pub fn Run03() -> Element {
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_ended = state.ended_at.is_some();
    let can_replay = is_ended && !is_autoplaying;
    let run = timing_of(&state);
    let sentences = sentences_of(&state);
    let announcement = announcement_of(&state);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let is_approve_pressed = session.pressed() == Some("approve");
    let kept = use_kept_height();
    let approve = move |_: String| session.act(approved());
    let deny = move |_: String| session.act(denied());
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[53.5rem] w-full max-w-[36rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                RunInSentences {
                    title: state.title,
                    run,
                    sentences,
                    on_approve: approve,
                    on_deny: deny,
                    window_ms: WINDOW_MS,
                    is_approve_pressed,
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
