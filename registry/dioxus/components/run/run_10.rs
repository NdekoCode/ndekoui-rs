use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpIcon, CircleXIcon, FeatherIcon, LightbulbIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, row_presence_of};
use crate::components::lib::words::words_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

#[derive(Clone, Copy, Debug, PartialEq)]
struct HealthSignal {
    id: &'static str,
    label: &'static str,
    value: f64,
    format: NumberFormatOptions,
    suffix: Option<&'static str>,
    /// The range this signal should stay in, in words: "95% or more".
    target: &'static str,
    /// Same count of points in every period, so the line morphs from one to
    /// the next.
    points: &'static [f64],
    is_out_of_range: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct HealthReport {
    score: i32,
    change: i32,
    change_label: &'static str,
    signals: &'static [HealthSignal],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SummaryStatus {
    Idle,
    Thinking,
    Streaming,
    Done,
    Stopped,
}

impl SummaryStatus {
    const fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Thinking => "thinking",
            Self::Streaming => "streaming",
            Self::Done => "done",
            Self::Stopped => "stopped",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActionStatus {
    Idle,
    Pending,
    Failed,
    Done,
}

struct HealthAction {
    title: &'static str,
    reason: &'static str,
    done_line: &'static str,
    error_line: &'static str,
}

const GAUGE_ARC: &str = "M 12 60 A 48 48 0 0 1 108 60";

const SPARK_WIDTH: f64 = 72.0;

const SPARK_HEIGHT: f64 = 24.0;

const SPARK_PADDING: f64 = 2.0;

/// How long a sparkline takes to glide to the next period's line.
const MORPH_MS: f64 = 450.0;

fn gauge_tone_of(score: i32) -> &'static str {
    if score >= 80 {
        return "stroke-success";
    }
    if score >= 60 {
        return "stroke-warning";
    }
    "stroke-destructive"
}

fn change_tone_of(change: i32) -> &'static str {
    if change < 0 {
        return "text-destructive-ink";
    }
    "text-success-foreground"
}

fn change_turn_of(change: i32) -> &'static str {
    if change < 0 {
        return "rotate-180";
    }
    "rotate-0"
}

fn signed_change_of(change: i32) -> String {
    let magnitude = change.abs();
    if change < 0 {
        return format!("down {magnitude}");
    }
    format!("up {magnitude}")
}

fn gauge_spoken_of(report: &HealthReport) -> String {
    let spoken_change = signed_change_of(report.change);
    format!(
        "Health {} out of 100, {spoken_change} {}",
        report.score, report.change_label
    )
}

const SPARK_INNER_HEIGHT: f64 = SPARK_HEIGHT - SPARK_PADDING * 2.0;

fn path_command_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}

/// Each line is scaled to its own period, so the shape reads even when the
/// values sit close together: the height of each point, from the top.
fn spark_heights_of(points: &[f64]) -> Vec<f64> {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for point in points {
        min = min.min(*point);
        max = max.max(*point);
    }
    let spread = max - min;
    let range = spread.max(0.0001);
    let mut heights = Vec::new();
    for point in points {
        let share = (point - min) / range;
        let drop = SPARK_INNER_HEIGHT * (1.0 - share);
        heights.push(SPARK_PADDING + drop);
    }
    heights
}

fn spark_path_of(heights: &[f64]) -> String {
    let count = heights.len() as f64;
    let gaps = (count - 1.0).max(1.0);
    let step = SPARK_WIDTH / gaps;
    let mut commands = Vec::new();
    for (index, y) in heights.iter().enumerate() {
        let x = index as f64 * step;
        let command = path_command_of(index);
        commands.push(format!("{command} {x:.1} {y:.1}"));
    }
    commands.join(" ")
}

/// The heights `amount` of the way from one line to the other.
fn mixed_heights_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

fn spark_tone_of(is_out_of_range: bool) -> &'static str {
    if is_out_of_range {
        return "stroke-warning";
    }
    "stroke-muted-foreground"
}

/// The signals answer a change of period one after the other, this long
/// apart.
const WAVE_MS: u64 = 70;

fn wave_delay_of(index: usize, should_reduce_motion: bool) -> u64 {
    if should_reduce_motion {
        return 0;
    }
    WAVE_MS * index as u64
}

fn signal_status_word_of(signal: &HealthSignal) -> &'static str {
    if signal.is_out_of_range {
        return "out of range";
    }
    "in range"
}

fn signal_spoken_of(signal: &HealthSignal) -> String {
    let word = signal_status_word_of(signal);
    format!("{word}, target {}", signal.target)
}

/// While it is written the summary already holds its whole text, each word
/// hidden until its turn: the panel takes its size once and no line pushes
/// the next one down.
fn laid_out_words_of(status: SummaryStatus, words: Vec<String>, shown: usize) -> Vec<String> {
    if status == SummaryStatus::Streaming {
        return words;
    }
    let end = shown.min(words.len());
    words[..end].to_vec()
}

fn word_reveal_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "opacity-0"
}

fn hidden_unless(is_shown: bool) -> Option<&'static str> {
    if is_shown {
        return None;
    }
    Some("true")
}

fn word_class_of(is_shown: bool) -> String {
    cn(&["transition-opacity duration-200", word_reveal_of(is_shown)])
}

fn apply_state_of(status: ActionStatus) -> MorphState {
    if status == ActionStatus::Pending {
        return MorphState::Busy;
    }
    if status == ActionStatus::Done {
        return MorphState::Done;
    }
    MorphState::Idle
}

fn apply_labels_of(status: ActionStatus) -> MorphLabels {
    let idle = idle_apply_label_of(status);
    MorphLabels {
        idle: idle.to_string(),
        busy: "Applying".to_string(),
        done: "Applied".to_string(),
    }
}

fn idle_apply_label_of(status: ActionStatus) -> &'static str {
    if status == ActionStatus::Failed {
        return "Retry";
    }
    "Apply"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PeriodId {
    Week,
    Month,
}

impl PeriodId {
    const fn key(self) -> &'static str {
        match self {
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    fn from_key(key: &str) -> Self {
        if key == "month" {
            return Self::Month;
        }
        Self::Week
    }
}

fn periods() -> Vec<Segment> {
    let week = Segment {
        value: "week".to_string(),
        label: "7 days".to_string(),
        is_disabled: false,
    };
    let month = Segment {
        value: "month".to_string(),
        label: "30 days".to_string(),
        is_disabled: false,
    };
    vec![week, month]
}

const ONE_DECIMAL: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const CENTS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const WHOLE: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const WEEK: HealthReport = HealthReport {
    score: 71,
    change: -9,
    change_label: "since last week",
    signals: &[
        HealthSignal {
            id: "success",
            label: "Success rate",
            value: 91.2,
            format: ONE_DECIMAL,
            suffix: Some("%"),
            target: "95% or more",
            points: &[
                96.0, 95.8, 96.2, 95.1, 94.6, 93.9, 93.1, 92.4, 91.8, 91.5, 90.9, 91.2,
            ],
            is_out_of_range: true,
        },
        HealthSignal {
            id: "latency",
            label: "Median latency",
            value: 3.4,
            format: ONE_DECIMAL,
            suffix: Some("s"),
            target: "4s or less",
            points: &[3.1, 3.2, 3.0, 3.3, 3.2, 3.5, 3.4, 3.6, 3.3, 3.5, 3.4, 3.4],
            is_out_of_range: false,
        },
        HealthSignal {
            id: "cost",
            label: "Cost per run",
            value: 0.042,
            format: CENTS,
            suffix: None,
            target: "$0.050 or less",
            points: &[
                0.038, 0.039, 0.04, 0.039, 0.041, 0.042, 0.04, 0.043, 0.042, 0.041, 0.043, 0.042,
            ],
            is_out_of_range: false,
        },
        HealthSignal {
            id: "escalations",
            label: "Escalations",
            value: 7.0,
            format: WHOLE,
            suffix: None,
            target: "5 or fewer",
            points: &[0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 2.0, 0.0],
            is_out_of_range: true,
        },
        HealthSignal {
            id: "errors",
            label: "Tool errors",
            value: 4.8,
            format: ONE_DECIMAL,
            suffix: Some("%"),
            target: "3% or less",
            points: &[1.9, 2.1, 2.0, 2.6, 3.1, 3.4, 3.9, 4.2, 4.6, 4.4, 5.1, 4.8],
            is_out_of_range: true,
        },
    ],
};

const MONTH: HealthReport = HealthReport {
    score: 86,
    change: 4,
    change_label: "since last month",
    signals: &[
        HealthSignal {
            id: "success",
            label: "Success rate",
            value: 95.6,
            format: ONE_DECIMAL,
            suffix: Some("%"),
            target: "95% or more",
            points: &[
                94.8, 95.2, 95.9, 96.3, 96.1, 96.6, 96.4, 96.8, 96.2, 95.7, 94.1, 93.2,
            ],
            is_out_of_range: false,
        },
        HealthSignal {
            id: "latency",
            label: "Median latency",
            value: 3.1,
            format: ONE_DECIMAL,
            suffix: Some("s"),
            target: "4s or less",
            points: &[3.3, 3.2, 3.1, 3.0, 3.1, 2.9, 3.0, 3.1, 3.0, 3.2, 3.3, 3.4],
            is_out_of_range: false,
        },
        HealthSignal {
            id: "cost",
            label: "Cost per run",
            value: 0.039,
            format: CENTS,
            suffix: None,
            target: "$0.050 or less",
            points: &[
                0.041, 0.04, 0.039, 0.038, 0.038, 0.037, 0.038, 0.039, 0.038, 0.039, 0.041, 0.042,
            ],
            is_out_of_range: false,
        },
        HealthSignal {
            id: "escalations",
            label: "Escalations",
            value: 3.0,
            format: WHOLE,
            suffix: None,
            target: "5 or fewer",
            points: &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0],
            is_out_of_range: false,
        },
        HealthSignal {
            id: "errors",
            label: "Tool errors",
            value: 2.4,
            format: ONE_DECIMAL,
            suffix: Some("%"),
            target: "3% or less",
            points: &[2.2, 2.0, 1.9, 1.8, 1.9, 1.7, 1.8, 1.9, 2.1, 2.6, 3.8, 4.8],
            is_out_of_range: false,
        },
    ],
};

fn report_of(period_id: PeriodId) -> HealthReport {
    if period_id == PeriodId::Month {
        return MONTH;
    }
    WEEK
}

const WEEK_SUMMARY: &str = "Success fell to 91% this week, mostly on Brightmoor pricing pages that time out after 8 seconds. Tool errors rose to 4.8% and escalations to 7, both from that same fetch step. Latency and cost stay inside their targets. A longer fetch timeout should recover most of the failed runs.";

const MONTH_SUMMARY: &str = "Over 30 days the Researcher stays healthy: 95.6% of runs succeed, the median run takes 3.1 seconds and costs about 4 cents. The only drift is the last week, where page fetches started to time out. Tool errors are the signal to watch over the next days.";

fn summary_of(period_id: PeriodId) -> &'static str {
    if period_id == PeriodId::Month {
        return MONTH_SUMMARY;
    }
    WEEK_SUMMARY
}

const ACTION: HealthAction = HealthAction {
    title: "Raise the timeout of fetch_page to 20s",
    reason: "Most failed runs this week stop at the 8s limit on pricing pages.",
    done_line: "Timeout set to 20s. The next runs use it.",
    error_line: "The settings service did not answer. Nothing was changed.",
};

const RESEARCHER_NAME: &str = "Researcher";

const RESEARCHER_SERIES: SeriesSlot = SeriesSlot::Two;

const RESEARCHER_MODEL: &str = "Claude Sonnet";

const THINK_MS: u64 = 1100;

/// The summary arrives a few words at a time: one render per group, never
/// one per word.
const WORDS_PER_GROUP: usize = 3;

const GROUP_MS: u64 = 150;

const APPLY_MS: u64 = 900;

/// A control that waits on a person is pressed by the demonstration after
/// this long.
const ANSWER_AFTER_MS: u64 = 2500;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SummaryState {
    status: SummaryStatus,
    shown_words: usize,
}

const IDLE_SUMMARY: SummaryState = SummaryState {
    status: SummaryStatus::Idle,
    shown_words: 0,
};

fn summary_announcement_of(status: SummaryStatus) -> &'static str {
    if status == SummaryStatus::Thinking {
        return "Writing the summary";
    }
    if status == SummaryStatus::Done {
        return "Summary ready";
    }
    if status == SummaryStatus::Stopped {
        return "Summary stopped";
    }
    ""
}

fn action_announcement_of(status: ActionStatus) -> &'static str {
    if status == ActionStatus::Pending {
        return "Applying the change";
    }
    if status == ActionStatus::Failed {
        return "The change failed, nothing was changed";
    }
    if status == ActionStatus::Done {
        return "The change is applied";
    }
    ""
}

fn announcement_of(summary: SummaryStatus, action: ActionStatus, fallback: &str) -> String {
    let action_line = action_announcement_of(action);
    if !action_line.is_empty() {
        return action_line.to_string();
    }
    let summary_line = summary_announcement_of(summary);
    if !summary_line.is_empty() {
        return summary_line.to_string();
    }
    fallback.to_string()
}

/// How long a summary takes to write itself, from the click to its last
/// word.
fn writing_time_of(word_count: usize) -> u64 {
    let groups = word_count.div_ceil(WORDS_PER_GROUP);
    let stream_time = GROUP_MS * groups as u64;
    THINK_MS + stream_time
}

fn period_line_of(period_id: PeriodId) -> String {
    let report = report_of(period_id);
    format!("Health {} {}", report.score, report.change_label)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Generate,
    Apply,
}

/// The health score on a half ring, with the change since the last period.
#[component]
fn HealthGauge(report: HealthReport) -> Element {
    let dash_offset = 100 - report.score;
    let spoken = gauge_spoken_of(&report);
    let score = f64::from(report.score);
    let magnitude = f64::from(report.change.abs());
    let fill_tone = gauge_tone_of(report.score);
    let fill_class = cn(&[
        "transition-[stroke-dashoffset,stroke] duration-500 ease-(--ease-out-strong)",
        fill_tone,
    ]);
    let change_tone = change_tone_of(report.change);
    let change_class = cn(&[
        "flex items-center gap-1 text-xs transition-colors duration-200",
        change_tone,
    ]);
    let turn = change_turn_of(report.change);
    let arrow_class = cn(&[
        "size-3 transition-transform duration-300 ease-(--ease-out-strong)",
        turn,
    ]);
    rsx! {
        div {
            role: "meter",
            "aria-label": "Agent health",
            "aria-valuemin": "0",
            "aria-valuemax": "100",
            "aria-valuenow": "{report.score}",
            "aria-valuetext": spoken,
            class: "relative mx-auto w-44",
            svg {
                "aria-hidden": "true",
                "viewBox": "0 0 120 66",
                class: "w-full",
                path {
                    "d": GAUGE_ARC,
                    "pathLength": "100",
                    "fill": "none",
                    "stroke-width": "8",
                    "stroke-linecap": "round",
                    class: "stroke-foreground/[0.07]",
                }
                path {
                    "d": GAUGE_ARC,
                    "pathLength": "100",
                    "fill": "none",
                    "stroke-width": "8",
                    "stroke-linecap": "round",
                    "stroke-dasharray": "100 100",
                    "stroke-dashoffset": "{dash_offset}",
                    class: fill_class,
                }
            }
            div { class: "absolute inset-x-0 bottom-0 flex flex-col items-center",
                MotionNumber { value: score, class: "text-3xl font-semibold" }
                span { class: change_class,
                    ArrowUpIcon { class: arrow_class }
                    MotionNumber { value: magnitude }
                    span { class: "text-muted-foreground", "{report.change_label}" }
                }
            }
        }
    }
}

/// Glides the heights from one line to the next on the page's frames.
async fn glide(mut shown: Signal<Vec<f64>>, from: Vec<f64>, to: Vec<f64>) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let progress = elapsed / MORPH_MS;
        if progress >= 1.0 {
            break;
        }
        let bounded = progress.max(0.0);
        let eased = EASE_OUT_STRONG.ease(bounded);
        let mixed = mixed_heights_of(&from, &to, eased);
        shown.set(mixed);
    }
    shown.set(to);
}

/// The heights of a sparkline's points, gliding to each new line as motion
/// morphs a path's `d`, or put there at once under reduced motion.
fn use_spark_heights(points: &'static [f64]) -> Vec<f64> {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let mut shown = use_signal(|| spark_heights_of(points));
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive(
        (&points, &reduces_motion),
        move |(points, reduces_motion)| {
            let target = spark_heights_of(points);
            let current = shown.peek().clone();
            if current == target {
                return;
            }
            let earlier = running.take();
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            if reduces_motion {
                shown.set(target);
                return;
            }
            let task = spawn(glide(shown, current, target));
            running.set(Some(task));
        },
    ));
    shown()
}

#[component]
fn Sparkline(signal: HealthSignal) -> Element {
    let heights = use_spark_heights(signal.points);
    let path = spark_path_of(&heights);
    let tone = spark_tone_of(signal.is_out_of_range);
    let class = cn(&["transition-[stroke] duration-200", tone]);
    rsx! {
        svg {
            "aria-hidden": "true",
            width: "72",
            height: "24",
            "viewBox": "0 0 72 24",
            class: "shrink-0 overflow-visible",
            path {
                "d": "{path}",
                "fill": "none",
                "stroke-width": "1.5",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class,
            }
        }
    }
}

/// A value that follows another one after a delay, so the rows of a list
/// answer a change as a wave.
fn use_lagged(value: HealthSignal, delay: u64) -> HealthSignal {
    let mut shown = use_signal(|| value);
    let timeouts = use_timeouts();
    use_effect(use_reactive((&value, &delay), move |(value, delay)| {
        timeouts.clear_all();
        let is_shown = *shown.peek() == value;
        if is_shown {
            return;
        }
        timeouts.schedule(move || shown.set(value), delay);
    }));
    shown()
}

fn signal_status_of(signal: &HealthSignal) -> Element {
    if signal.is_out_of_range {
        return rsx! {
            StatusOrb { tone: StatusOrbTone::Warning, size: StatusOrbSize::Sm }
        };
    }
    rsx! {
        span { class: "bg-foreground/15 size-1.5 rounded-full" }
    }
}

/// One signal: its value, its line over the period, and whether it is in
/// range. The row answers a change of period `index` beats late.
#[component]
fn SignalRow(latest: HealthSignal, index: usize) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let delay = wave_delay_of(index, should_reduce_motion());
    let signal = use_lagged(latest, delay);
    let status_key = signal.is_out_of_range.to_string();
    let suffix = signal.suffix.map(String::from);
    let spoken = signal_spoken_of(&signal);
    rsx! {
        li { class: "flex items-center gap-3 py-1.5",
            div { class: "min-w-0 flex-1",
                p { class: "text-muted-foreground truncate text-xs", "{signal.label}" }
                MotionNumber {
                    value: signal.value,
                    format: signal.format,
                    suffix,
                    class: "text-[13px] font-medium",
                }
            }
            Sparkline { signal }
            span { class: "flex size-6 shrink-0 items-center justify-center",
                Swap { swap_key: status_key, {signal_status_of(&signal)} }
            }
            span { class: "sr-only", "{spoken}" }
        }
    }
}

fn summary_control_of(
    status: SummaryStatus,
    on_generate: EventHandler<()>,
    on_stop: EventHandler<()>,
) -> Option<Element> {
    if status == SummaryStatus::Streaming {
        return Some(rsx! {
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_: MouseEvent| on_stop.call(()),
                span { class: "bg-foreground size-2 rounded-[2px]" }
                "Stop"
            }
        });
    }
    let is_stopped = status == SummaryStatus::Stopped;
    let is_done = status == SummaryStatus::Done;
    let can_retry = is_stopped || is_done;
    if !can_retry {
        return None;
    }
    Some(rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            onclick: move |_: MouseEvent| on_generate.call(()),
            class: "text-muted-foreground",
            RotateCcwIcon {}
            "Write again"
        }
    })
}

/// A word of the summary, laid out from the start and shown on its turn.
#[component]
fn SummaryWord(word: String, is_shown: bool) -> Element {
    rsx! {
        span {
            "aria-hidden": hidden_unless(is_shown),
            class: word_class_of(is_shown),
            "{word} "
        }
    }
}

/// The summary: a button that asks for it, a pause while it is read, then
/// its words, which can be stopped and written again.
#[component]
fn SummaryPanel(
    summary: SummaryState,
    text: &'static str,
    is_generate_pressed: bool,
    on_generate: EventHandler<()>,
    on_stop: EventHandler<()>,
) -> Element {
    let status = summary.status;
    let shown_words = summary.shown_words;
    let words = words_of(text);
    let laid_out_words = laid_out_words_of(status, words, shown_words);
    let is_idle = status == SummaryStatus::Idle;
    let is_thinking = status == SummaryStatus::Thinking;
    let is_stopped = status == SummaryStatus::Stopped;
    let has_words = !laid_out_words.is_empty();
    let control = summary_control_of(status, on_generate, on_stop);
    rsx! {
        div { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
            div { class: "flex min-h-7 items-center justify-between gap-2",
                span { class: "text-xs font-medium", "Summary" }
                Swap { swap_key: status.key(), {control} }
            }
            AnimatedSize {
                if is_idle {
                    div { class: "flex flex-col items-start gap-2",
                        p { class: "text-muted-foreground text-xs leading-5",
                            "A short reading of the five signals for this period."
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_: MouseEvent| on_generate.call(()),
                            class: pressed_quiet_of(is_generate_pressed),
                            FeatherIcon {}
                            "Generate summary"
                        }
                    }
                }
                if is_thinking {
                    p { class: "text-muted-foreground animate-pulse text-[13px] motion-reduce:animate-none",
                        "Reading the signals"
                    }
                }
                if has_words {
                    p { class: "text-[13px] leading-5",
                        for (index, word) in laid_out_words.into_iter().enumerate() {
                            SummaryWord {
                                key: "{index}",
                                word,
                                is_shown: index < shown_words,
                            }
                        }
                    }
                }
                if is_stopped {
                    p { class: "text-muted-foreground mt-1 text-xs", "Stopped before the end" }
                }
            }
        }
    }
}

/// The change the agent suggests, with its reason and a button that
/// applies it: the first try fails, the second one goes through.
#[component]
fn ActionCard(status: ActionStatus, is_apply_pressed: bool, on_apply: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let is_failed = status == ActionStatus::Failed;
    let is_done = status == ActionStatus::Done;
    let failed_presence = use_presence(is_failed, motion);
    let done_presence = use_presence(is_done, motion);
    rsx! {
        div { class: "bg-foreground/[0.03] flex flex-col rounded-lg p-3",
            div { class: "flex items-start gap-3",
                span { class: "keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md",
                    LightbulbIcon { class: "size-3.5" }
                }
                div { class: "min-w-0 flex-1",
                    p { class: "text-[13px] font-medium text-balance", "{ACTION.title}" }
                    p { class: "text-muted-foreground mt-0.5 text-xs leading-5", "{ACTION.reason}" }
                }
                MorphButton {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    state: apply_state_of(status),
                    labels: apply_labels_of(status),
                    onclick: move |_: MouseEvent| on_apply.call(()),
                    class: pressed_solid_of(is_apply_pressed),
                }
            }
            if failed_presence.is_mounted() {
                p {
                    class: "text-destructive-ink overflow-hidden text-xs",
                    style: failed_presence.style(),
                    "data-ndekoui-presence": failed_presence.mark(),
                    onmounted: move |event| failed_presence.on_mounted(event),
                    span { class: "flex items-center gap-1.5 ps-10 pt-2",
                        CircleXIcon { class: "size-3.5 shrink-0" }
                        "{ACTION.error_line}"
                    }
                }
            }
            if done_presence.is_mounted() {
                p {
                    class: "text-muted-foreground overflow-hidden text-xs",
                    style: done_presence.style(),
                    "data-ndekoui-presence": done_presence.mark(),
                    onmounted: move |event| done_presence.on_mounted(event),
                    span { class: "block ps-10 pt-2", "{ACTION.done_line}" }
                }
            }
        }
    }
}

/// An agent's health over a period: a score, five signals with their
/// lines, a summary it writes on request, and one change it suggests.
#[component]
fn AgentHealth(
    report: HealthReport,
    period_id: PeriodId,
    on_period_change: EventHandler<PeriodId>,
    summary: SummaryState,
    summary_text: &'static str,
    on_generate_summary: EventHandler<()>,
    on_stop_summary: EventHandler<()>,
    action_status: ActionStatus,
    on_apply_action: EventHandler<()>,
    /// Show Generate summary or Apply held down, for a demonstration that
    /// presses them.
    is_generate_pressed: bool,
    is_apply_pressed: bool,
) -> Element {
    let title_id = use_id();
    let chip_color = series_color_of(RESEARCHER_SERIES);
    let change_period = move |key: String| on_period_change.call(PeriodId::from_key(&key));
    rsx! {
        section {
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex flex-wrap items-center justify-between gap-2",
                div { class: "flex min-w-0 items-center gap-2",
                    h3 { id: "{title_id}", class: "sr-only", "{RESEARCHER_NAME} health" }
                    Chip { color: chip_color, "{RESEARCHER_NAME}" }
                    span { class: "text-muted-foreground truncate text-xs", "{RESEARCHER_MODEL}" }
                    Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                }
                Segments {
                    value: period_id.key(),
                    segments: periods(),
                    on_value_change: change_period,
                    label: "Period",
                }
            }
            HealthGauge { report }
            ul { "aria-label": "Signals", class: "flex flex-col",
                for (index, signal) in report.signals.iter().copied().enumerate() {
                    SignalRow { key: "{signal.id}", latest: signal, index }
                }
            }
            SummaryPanel {
                summary,
                text: summary_text,
                is_generate_pressed,
                on_generate: on_generate_summary,
                on_stop: on_stop_summary,
            }
            ActionCard {
                status: action_status,
                is_apply_pressed,
                on_apply: on_apply_action,
            }
        }
    }
}

/// Shows the next words of the summary, then schedules the ones after,
/// until every word is out.
fn stream_from(
    shown: usize,
    word_count: usize,
    mut summary: Signal<SummaryState>,
    timers: Timeouts,
) {
    if shown >= word_count {
        let done = SummaryState {
            status: SummaryStatus::Done,
            shown_words: word_count,
        };
        summary.set(done);
        return;
    }
    let next = shown + WORDS_PER_GROUP;
    let streaming = SummaryState {
        status: SummaryStatus::Streaming,
        shown_words: shown,
    };
    summary.set(streaming);
    timers.schedule(
        move || stream_from(next, word_count, summary, timers),
        GROUP_MS,
    );
}

/// An agent's health card that plays on its own: the period switches and
/// back, a summary is written, and the suggested change fails once before
/// it goes through.
#[component]
pub fn Run10() -> Element {
    let mut period_id = use_signal(|| PeriodId::Week);
    let mut summary = use_signal(|| IDLE_SUMMARY);
    let mut action_status = use_signal(|| ActionStatus::Idle);
    let mut attempts = use_signal(|| 0_u32);
    let mut period_line = use_signal(String::new);
    let summary_timers = use_timeouts();
    let action_timers = use_timeouts();
    let (pressed, press) = use_press::<PressKey>();
    let mut generate_summary = move || {
        summary_timers.clear_all();
        let thinking = SummaryState {
            status: SummaryStatus::Thinking,
            shown_words: 0,
        };
        summary.set(thinking);
        let text = summary_of(*period_id.peek());
        let word_count = words_of(text).len();
        let first_group = move || stream_from(WORDS_PER_GROUP, word_count, summary, summary_timers);
        summary_timers.schedule(first_group, THINK_MS);
    };
    let mut stop_summary = move || {
        summary_timers.clear_all();
        summary.with_mut(|current| current.status = SummaryStatus::Stopped);
    };
    let mut change_period = move |next: PeriodId| {
        summary_timers.clear_all();
        summary.set(IDLE_SUMMARY);
        period_id.set(next);
        period_line.set(period_line_of(next));
    };
    let mut apply_action = move || {
        let status = *action_status.peek();
        let is_busy = status == ActionStatus::Pending;
        let is_done = status == ActionStatus::Done;
        if is_busy || is_done {
            return;
        }
        let is_first_try = *attempts.peek() == 0;
        attempts += 1;
        action_status.set(ActionStatus::Pending);
        let settle = move || {
            if is_first_try {
                action_status.set(ActionStatus::Failed);
                return;
            }
            action_status.set(ActionStatus::Done);
        };
        action_timers.schedule(settle, APPLY_MS);
    };
    let reset_demo = move || {
        summary_timers.clear_all();
        action_timers.clear_all();
        period_id.set(PeriodId::Week);
        summary.set(IDLE_SUMMARY);
        action_status.set(ActionStatus::Idle);
        attempts.set(0);
    };
    let week_words = words_of(WEEK_SUMMARY);
    let writing_time = writing_time_of(week_words.len());
    let apply_after = writing_time + 900;
    let retry_after = APPLY_MS + ANSWER_AFTER_MS;
    let rest_after = APPLY_MS + 1600;
    let steps = vec![
        AutoplayStep::new(1500.0, move || change_period(PeriodId::Month)),
        AutoplayStep::new(2400.0, move || change_period(PeriodId::Week)),
        AutoplayStep::new(1500.0, move || press.call(PressKey::Generate)),
        AutoplayStep::new(PRESS_LEAD, generate_summary),
        AutoplayStep::new(apply_after as f64, move || press.call(PressKey::Apply)),
        AutoplayStep::new(PRESS_LEAD, apply_action),
        AutoplayStep::new(retry_after as f64, move || press.call(PressKey::Apply)),
        AutoplayStep::new(PRESS_LEAD, apply_action),
        AutoplayStep::new(rest_after as f64, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(reset_demo);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    let current_period = period_id();
    let current_summary = summary();
    let current_action = action_status();
    let announcement = announcement_of(current_summary.status, current_action, &period_line());
    let spoken = spoken_unless(demo.is_autoplaying(), &announcement).to_string();
    let is_generate_pressed = pressed() == Some(PressKey::Generate);
    let is_apply_pressed = pressed() == Some(PressKey::Apply);
    rsx! {
        div {
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[54rem] w-full max-w-[34rem] flex-col gap-2",
            ClockGate { is_active: demo.is_in_view(),
                AgentHealth {
                    report: report_of(current_period),
                    period_id: current_period,
                    on_period_change: change_period,
                    summary: current_summary,
                    summary_text: summary_of(current_period),
                    on_generate_summary: move |()| generate_summary(),
                    on_stop_summary: move |()| stop_summary(),
                    action_status: current_action,
                    on_apply_action: move |()| apply_action(),
                    is_generate_pressed,
                    is_apply_pressed,
                }
            }
            LiveRegion { message: spoken }
        }
    }
}
