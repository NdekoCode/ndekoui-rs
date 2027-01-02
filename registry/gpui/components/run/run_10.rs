use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowUpIcon, CircleXIcon, FeatherIcon, LightbulbIcon, RotateCcwIcon};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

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
    target: &'static str,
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

#[derive(Clone)]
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

const MORPH_MS: f64 = 450.0;

fn gauge_tone_of(score: i32) -> Look {
    if score >= 80 {
        return Look::new().stroke(theme().success);
    }
    if score >= 60 {
        return Look::new().stroke(theme().warning);
    }
    Look::new().stroke(theme().destructive)
}

fn change_tone_of(change: i32) -> Look {
    if change < 0 {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().success_foreground)
}

fn change_turn_of(change: i32) -> Look {
    if change < 0 {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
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

fn mixed_heights_of(from: &[f64], to: &[f64], amount: f64) -> Vec<f64> {
    let mut mixed = Vec::new();
    for (start, end) in from.iter().zip(to) {
        let span = end - start;
        mixed.push(start + span * amount);
    }
    mixed
}

fn spark_tone_of(is_out_of_range: bool) -> Look {
    if is_out_of_range {
        return Look::new().stroke(theme().warning);
    }
    Look::new().stroke(theme().muted_foreground)
}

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

fn laid_out_words_of(status: SummaryStatus, words: Vec<String>, shown: usize) -> Vec<String> {
    if status == SummaryStatus::Streaming {
        return words;
    }
    let end = shown.min(words.len());
    words[..end].to_vec()
}

fn word_reveal_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn hidden_unless(is_shown: bool) -> Option<&'static str> {
    if is_shown {
        return None;
    }
    Some("true")
}

fn word_look_of(is_shown: bool) -> Look {
    cn([
        Look::new().transition(Moves::OPACITY, 200, Curve::Default),
        word_reveal_of(is_shown),
    ])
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

const WORDS_PER_GROUP: usize = 3;

const GROUP_MS: u64 = 150;

const APPLY_MS: u64 = 900;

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

struct HealthGauge {
    key: Key,
    report: HealthReport,
}

component!(HealthGauge);

impl HealthGauge {
    #[track_caller]
    pub fn new(report: HealthReport) -> Self {
        Self {
            key: Key::here(),
            report,
        }
    }
}

impl RenderOnce for HealthGauge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { report, .. } = self;

        let dash_offset = 100 - report.score;
        let spoken = gauge_spoken_of(&report);
        let score = f64::from(report.score);
        let magnitude = f64::from(report.change.abs());
        let fill_tone = gauge_tone_of(report.score);
        let fill_look = cn([
            Look::new().transition(Moves::SIZE | Moves::COLORS, 500, Curve::OutStrong),
            fill_tone,
        ]);
        let change_tone = change_tone_of(report.change);
        let change_look = cn([
            Look::new()
                .flex()
                .items_center()
                .gap_1()
                .text_xs()
                .line_height(rems(1.0))
                .transition(Moves::COLORS, 200, Curve::Default),
            change_tone,
        ]);
        let turn = change_turn_of(report.change);
        let arrow_look = cn([
            Look::new()
                .size_3()
                .transition(Moves::MOVE, 300, Curve::OutStrong),
            turn,
        ]);
        div()
            .look(Look::new().relative().mx_auto().w(rems(11.0)))
            .role(Role::Meter)
            .aria_label("Agent health")
            .aria_min_numeric_value(0f64)
            .aria_max_numeric_value(100f64)
            .aria_numeric_value((report.score) as f64)
            .aria_value(spoken)
            .child(
                paint::vector(120.0, 66.0)
                    .look(Look::new().w_full().aspect_ratio(120.0 / 66.0))
                    .data("aria-hidden", true)
                    .shape(
                        paint::path(GAUGE_ARC)
                            .look(cn([
                                Look::new().stroke_width(px(8.0)),
                                Look::new().stroke(theme().foreground.opacity(0.07)),
                            ]))
                            .attribute("pathLength", "100")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round"),
                    )
                    .shape(
                        paint::path(GAUGE_ARC)
                            .look(cn([
                                Look::new().stroke_dash(&[100.0, 100.0]),
                                Look::new().stroke_width(px(8.0)),
                                fill_look,
                            ]))
                            .attribute("pathLength", "100")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-dashoffset", dash_offset),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .flex()
                            .flex_col()
                            .items_center(),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(score),
                    )
                    .child(
                        div()
                            .look(change_look)
                            .child(ArrowUpIcon::new().look(arrow_look))
                            .child(MotionNumber::new().value(magnitude))
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(report.change_label),
                            ),
                    ),
            )
    }
}

async fn glide(shown: Signal<Vec<f64>>, from: Vec<f64>, to: Vec<f64>) {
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

#[track_caller]
fn use_spark_heights(window: &mut Window, cx: &mut App, points: &'static [f64]) -> Vec<f64> {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let reduces_motion = should_reduce_motion();
    let shown = use_signal(window, cx, || spark_heights_of(points));
    let running = use_signal(window, cx, || None::<Task>);
    use_reactive_effect(window, cx, (points, reduces_motion), {
        let shown = shown.clone();
        move |(points, reduces_motion)| {
            let target = spark_heights_of(points);
            let current = shown.peek().clone();
            if current == target {
                return;
            }
            let earlier = std::mem::take(&mut *running.write());
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            if reduces_motion {
                shown.set(target);
                return;
            }
            let task = spawn(glide(shown, current, target));
            running.set(Some(task));
        }
    });
    shown()
}

struct Sparkline {
    key: Key,
    signal: HealthSignal,
}

component!(Sparkline);

impl Sparkline {
    #[track_caller]
    pub fn new(signal: HealthSignal) -> Self {
        Self {
            key: Key::here(),
            signal,
        }
    }
}

impl RenderOnce for Sparkline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { signal, .. } = self;

        let heights = use_spark_heights(window, cx, signal.points);
        let path = spark_path_of(&heights);
        let tone = spark_tone_of(signal.is_out_of_range);
        let look = cn([
            Look::new().transition(Moves::COLORS, 200, Curve::Default),
            tone,
        ]);
        paint::vector(72.0, 24.0)
            .look(cn([
                Look::new().h(px(24.0)),
                Look::new().w(px(72.0)),
                Look::new().flex_shrink_0().overflow_visible(),
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::path(&path)
                    .look(cn([Look::new().stroke_width(px(1.5)), look]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
    }
}

#[track_caller]
fn use_lagged(window: &mut Window, cx: &mut App, value: HealthSignal, delay: u64) -> HealthSignal {
    let shown = use_signal(window, cx, || value);
    let timeouts = use_timeouts(window, cx);
    use_reactive_effect(window, cx, (value, delay), {
        let shown = shown.clone();
        move |(value, delay)| {
            timeouts.clear_all();
            let is_shown = *shown.peek() == value;
            if is_shown {
                return;
            }
            timeouts.schedule(
                {
                    let shown = shown.clone();
                    move || shown.set(value)
                },
                delay,
            );
        }
    });
    shown()
}

fn signal_status_of(signal: &HealthSignal) -> AnyElement {
    if signal.is_out_of_range {
        return StatusOrb::new()
            .tone(StatusOrbTone::Warning)
            .size(StatusOrbSize::Sm)
            .into_any_element();
    }
    div()
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.15))
                .size_1p5()
                .rounded_full(),
        )
        .into_any_element()
}

struct SignalRow {
    key: Key,
    latest: HealthSignal,
    index: usize,
}

component!(SignalRow);

impl SignalRow {
    #[track_caller]
    pub fn new(latest: HealthSignal) -> Self {
        Self {
            key: Key::here(),
            latest,
            index: 0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for SignalRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { latest, index, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let delay = wave_delay_of(index, should_reduce_motion());
        let signal = use_lagged(window, cx, latest, delay);
        let status_key = signal.is_out_of_range.to_string();
        let suffix = signal.suffix.map(String::from);
        let spoken = signal_spoken_of(&signal);
        div()
            .look(Look::new().flex().items_center().gap_3().py_1p5())
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(signal.label),
                    )
                    .child(
                        div().look(Look::new().flex().items_center().h_6()).child(
                            MotionNumber::new()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .value(signal.value)
                                .format(signal.format)
                                .when_some(suffix, |parent, suffix| parent.suffix(suffix)),
                        ),
                    ),
            )
            .child(Sparkline::new(signal))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .size_6()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center(),
                    )
                    .child(
                        Swap::new()
                            .swap_key(status_key)
                            .content(move || signal_status_of(&signal)),
                    ),
            )
            .child(div().look(Look::new().sr_only()).child(spoken))
    }
}

fn summary_control_of(
    status: SummaryStatus,
    on_generate: EventHandler<()>,
    on_stop: EventHandler<()>,
) -> Option<AnyElement> {
    if status == SummaryStatus::Streaming {
        return Some(
            Button::new()
                .r#type("button")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(move |_: ClickEvent| on_stop.call(()))
                .child(div().look(Look::new().bg(theme().foreground).size_2().rounded(px(2.0))))
                .child("Stop")
                .into_any_element(),
        );
    }
    let is_stopped = status == SummaryStatus::Stopped;
    let is_done = status == SummaryStatus::Done;
    let can_retry = is_stopped || is_done;
    if !can_retry {
        return None;
    }
    Some(
        Button::new()
            .look(Look::new().text_color(theme().muted_foreground))
            .r#type("button")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_click(move |_: ClickEvent| on_generate.call(()))
            .child(RotateCcwIcon::new())
            .child("Write again")
            .into_any_element(),
    )
}

struct SummaryWord {
    key: Key,
    word: String,
    is_shown: bool,
}

component!(SummaryWord);

impl SummaryWord {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            word: String::new(),
            is_shown: false,
        }
    }

    pub fn word(mut self, word: impl Into<String>) -> Self {
        self.word = word.into();
        self
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }
}

impl RenderOnce for SummaryWord {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { word, is_shown, .. } = self;

        div()
            .look(word_look_of(is_shown))
            .data("aria-hidden", hidden_unless(is_shown).is_some())
            .child(format!("{word} "))
    }
}

struct SummaryPanel {
    key: Key,
    summary: SummaryState,
    text: &'static str,
    is_generate_pressed: bool,
    on_generate: EventHandler<()>,
    on_stop: EventHandler<()>,
}

component!(SummaryPanel);

impl SummaryPanel {
    #[track_caller]
    pub fn new(summary: SummaryState) -> Self {
        Self {
            key: Key::here(),
            summary,
            text: "",
            is_generate_pressed: false,
            on_generate: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn is_generate_pressed(mut self, is_generate_pressed: bool) -> Self {
        self.is_generate_pressed = is_generate_pressed;
        self
    }

    pub fn on_generate(mut self, on_generate: impl Fn(()) + 'static) -> Self {
        self.on_generate = Callback::new(on_generate);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }
}

impl RenderOnce for SummaryPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            summary,
            text,
            is_generate_pressed,
            on_generate,
            on_stop,
            ..
        } = self;

        let status = summary.status;
        let shown_words = summary.shown_words;
        let words = words_of(text);
        let laid_out_words = laid_out_words_of(status, words, shown_words);
        let is_idle = status == SummaryStatus::Idle;
        let is_thinking = status == SummaryStatus::Thinking;
        let is_stopped = status == SummaryStatus::Stopped;
        let has_words = !laid_out_words.is_empty();
        let on_control_generate = on_generate.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Summary"),
                    )
                    .child(Swap::new().swap_key(status.key()).content(move || {
                        let on_generate = on_control_generate.clone();
                        let control = summary_control_of(status, on_generate, on_stop.clone());
                        control.unwrap_or_else(|| Empty.into_any_element())
                    })),
            )
            .child(
                AnimatedSize::new()
                    .when(is_idle, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_col().items_start().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.25)),
                                        )
                                        .child(
                                            "A short reading of the five signals for this period.",
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .look(pressed_quiet_of(is_generate_pressed))
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_: ClickEvent| on_generate.call(()))
                                        .child(FeatherIcon::new())
                                        .child("Generate summary"),
                                ),
                        )
                    })
                    .when(is_thinking, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .animate(Animation::Pulse)
                                        .text_size(px(13.0))
                                        .motion_reduce(|look| look.animate(Animation::None)),
                                )
                                .child("Reading the signals"),
                        )
                    })
                    .when(has_words, |parent| {
                        parent.child(
                            html::inline()
                                .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                                .children(laid_out_words.into_iter().enumerate().map(
                                    |(index, word)| {
                                        SummaryWord::new()
                                            .key(index)
                                            .word(word)
                                            .is_shown(index < shown_words)
                                    },
                                )),
                        )
                    })
                    .when(is_stopped, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mt_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Stopped before the end"),
                        )
                    }),
            )
    }
}

struct ActionCard {
    key: Key,
    status: ActionStatus,
    is_apply_pressed: bool,
    on_apply: EventHandler<()>,
}

component!(ActionCard);

impl ActionCard {
    #[track_caller]
    pub fn new(status: ActionStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            is_apply_pressed: false,
            on_apply: Callback::new(|_| {}),
        }
    }

    pub fn is_apply_pressed(mut self, is_apply_pressed: bool) -> Self {
        self.is_apply_pressed = is_apply_pressed;
        self
    }

    pub fn on_apply(mut self, on_apply: impl Fn(()) + 'static) -> Self {
        self.on_apply = Callback::new(on_apply);
        self
    }
}

impl RenderOnce for ActionCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            is_apply_pressed,
            on_apply,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let is_failed = status == ActionStatus::Failed;
        let is_done = status == ActionStatus::Done;
        let failed_presence = use_presence(window, cx, is_failed, motion);
        let done_presence = use_presence(window, cx, is_done, motion);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_md),
                            )
                            .child(LightbulbIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(ACTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_0p5()
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(ACTION.reason),
                            ),
                    )
                    .child(
                        MorphButton::new()
                            .look(pressed_solid_of(is_apply_pressed))
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .state(apply_state_of(status))
                            .labels(apply_labels_of(status))
                            .on_click(move |_: ClickEvent| on_apply.call(())),
                    ),
            )
            .when(failed_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(rems(1.0)),
                            failed_presence.look(),
                        ]))
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_1p5().pl_10().pt_2())
                                .child(
                                    CircleXIcon::new().look(Look::new().size_3p5().flex_shrink_0()),
                                )
                                .child(ACTION.error_line),
                        )
                        .carried(failed_presence),
                )
            })
            .when(done_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(rems(1.0)),
                            done_presence.look(),
                        ]))
                        .child(
                            div()
                                .look(Look::new().block().pl_10().pt_2())
                                .child(ACTION.done_line),
                        )
                        .carried(done_presence),
                )
            })
    }
}

struct AgentHealth {
    key: Key,
    report: HealthReport,
    period_id: PeriodId,
    on_period_change: EventHandler<PeriodId>,
    summary: SummaryState,
    summary_text: &'static str,
    on_generate_summary: EventHandler<()>,
    on_stop_summary: EventHandler<()>,
    action_status: ActionStatus,
    on_apply_action: EventHandler<()>,
    is_generate_pressed: bool,
    is_apply_pressed: bool,
}

component!(AgentHealth);

impl AgentHealth {
    #[track_caller]
    pub fn new(
        report: HealthReport,
        period_id: PeriodId,
        summary: SummaryState,
        action_status: ActionStatus,
    ) -> Self {
        Self {
            key: Key::here(),
            report,
            period_id,
            on_period_change: Callback::new(|_| {}),
            summary,
            summary_text: "",
            on_generate_summary: Callback::new(|_| {}),
            on_stop_summary: Callback::new(|_| {}),
            action_status,
            on_apply_action: Callback::new(|_| {}),
            is_generate_pressed: false,
            is_apply_pressed: false,
        }
    }

    pub fn on_period_change(mut self, on_period_change: impl Fn(PeriodId) + 'static) -> Self {
        self.on_period_change = Callback::new(on_period_change);
        self
    }

    pub fn summary_text(mut self, summary_text: &'static str) -> Self {
        self.summary_text = summary_text;
        self
    }

    pub fn on_generate_summary(mut self, on_generate_summary: impl Fn(()) + 'static) -> Self {
        self.on_generate_summary = Callback::new(on_generate_summary);
        self
    }

    pub fn on_stop_summary(mut self, on_stop_summary: impl Fn(()) + 'static) -> Self {
        self.on_stop_summary = Callback::new(on_stop_summary);
        self
    }

    pub fn on_apply_action(mut self, on_apply_action: impl Fn(()) + 'static) -> Self {
        self.on_apply_action = Callback::new(on_apply_action);
        self
    }

    pub fn is_generate_pressed(mut self, is_generate_pressed: bool) -> Self {
        self.is_generate_pressed = is_generate_pressed;
        self
    }

    pub fn is_apply_pressed(mut self, is_apply_pressed: bool) -> Self {
        self.is_apply_pressed = is_apply_pressed;
        self
    }
}

impl RenderOnce for AgentHealth {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            report,
            period_id,
            on_period_change,
            summary,
            summary_text,
            on_generate_summary,
            on_stop_summary,
            action_status,
            on_apply_action,
            is_generate_pressed,
            is_apply_pressed,
            ..
        } = self;

        let chip_color = series_color_of(RESEARCHER_SERIES);
        let change_period = move |key: String| on_period_change.call(PeriodId::from_key(&key));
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
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!("{RESEARCHER_NAME} health")),
                            )
                            .child(Chip::new().color(chip_color).child(RESEARCHER_NAME))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(RESEARCHER_MODEL),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child("Illustrative"),
                            ),
                    )
                    .child(
                        Segments::new()
                            .value(period_id.key())
                            .segments(periods())
                            .on_value_change(change_period)
                            .label("Period"),
                    ),
            )
            .child(HealthGauge::new(report))
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Signals")
                    .children(
                        report
                            .signals
                            .iter()
                            .copied()
                            .enumerate()
                            .map(|(index, signal)| {
                                SignalRow::new(signal).key(signal.id).index(index)
                            }),
                    ),
            )
            .child(
                SummaryPanel::new(summary)
                    .text(summary_text)
                    .is_generate_pressed(is_generate_pressed)
                    .on_generate(move |event| on_generate_summary.call(event))
                    .on_stop(move |event| on_stop_summary.call(event)),
            )
            .child(
                ActionCard::new(action_status)
                    .is_apply_pressed(is_apply_pressed)
                    .on_apply(move |event| on_apply_action.call(event)),
            )
    }
}

fn stream_from(shown: usize, word_count: usize, summary: Signal<SummaryState>, timers: Timeouts) {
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

pub struct Run10 {
    key: Key,
}

component!(Run10);
ndekoui_gpui::default_new!(Run10);

#[allow(dead_code)]
impl Run10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period_id = use_signal(window, cx, || PeriodId::Week);
        let summary = use_signal(window, cx, || IDLE_SUMMARY);
        let action_status = use_signal(window, cx, || ActionStatus::Idle);
        let attempts = use_signal(window, cx, || 0_u32);
        let period_line = use_signal(window, cx, String::new);
        let summary_timers = use_timeouts(window, cx);
        let action_timers = use_timeouts(window, cx);
        let (pressed, press) = use_press::<PressKey>(window, cx);
        let generate_summary = {
            let period_id = period_id.clone();
            let summary = summary.clone();
            let summary_timers = summary_timers.clone();
            move || {
                summary_timers.clear_all();
                let thinking = SummaryState {
                    status: SummaryStatus::Thinking,
                    shown_words: 0,
                };
                summary.set(thinking);
                let text = summary_of(*period_id.peek());
                let word_count = words_of(text).len();
                let first_group = {
                    let summary = summary.clone();
                    let summary_timers = summary_timers.clone();
                    move || stream_from(WORDS_PER_GROUP, word_count, summary, summary_timers)
                };
                summary_timers.schedule(first_group, THINK_MS);
            }
        };
        let stop_summary = {
            let summary = summary.clone();
            let summary_timers = summary_timers.clone();
            move || {
                summary_timers.clear_all();
                summary.with_mut(|current| current.status = SummaryStatus::Stopped);
            }
        };
        let change_period = {
            let period_id = period_id.clone();
            let period_line = period_line.clone();
            let summary = summary.clone();
            let summary_timers = summary_timers.clone();
            move |next: PeriodId| {
                summary_timers.clear_all();
                summary.set(IDLE_SUMMARY);
                period_id.set(next);
                period_line.set(period_line_of(next));
            }
        };
        let apply_action = {
            let action_status = action_status.clone();
            let action_timers = action_timers.clone();
            let attempts = attempts.clone();
            move || {
                let status = *action_status.peek();
                let is_busy = status == ActionStatus::Pending;
                let is_done = status == ActionStatus::Done;
                if is_busy || is_done {
                    return;
                }
                let is_first_try = *attempts.peek() == 0;
                *attempts.write() += 1;
                action_status.set(ActionStatus::Pending);
                let settle = {
                    let action_status = action_status.clone();
                    move || {
                        if is_first_try {
                            action_status.set(ActionStatus::Failed);
                            return;
                        }
                        action_status.set(ActionStatus::Done);
                    }
                };
                action_timers.schedule(settle, APPLY_MS);
            }
        };
        let reset_demo = {
            let action_status = action_status.clone();
            let period_id = period_id.clone();
            let summary = summary.clone();
            move || {
                summary_timers.clear_all();
                action_timers.clear_all();
                period_id.set(PeriodId::Week);
                summary.set(IDLE_SUMMARY);
                action_status.set(ActionStatus::Idle);
                attempts.set(0);
            }
        };
        let week_words = words_of(WEEK_SUMMARY);
        let writing_time = writing_time_of(week_words.len());
        let apply_after = writing_time + 900;
        let retry_after = APPLY_MS + ANSWER_AFTER_MS;
        let rest_after = APPLY_MS + 1600;
        let steps = vec![
            AutoplayStep::new(1500.0, {
                let change_period = change_period.clone();
                move || change_period(PeriodId::Month)
            }),
            AutoplayStep::new(2400.0, {
                let change_period = change_period.clone();
                move || change_period(PeriodId::Week)
            }),
            AutoplayStep::new(1500.0, {
                let press = press.clone();
                move || press.call(PressKey::Generate)
            }),
            AutoplayStep::new(PRESS_LEAD, generate_summary),
            AutoplayStep::new(apply_after as f64, {
                let press = press.clone();
                move || press.call(PressKey::Apply)
            }),
            AutoplayStep::new(PRESS_LEAD, apply_action),
            AutoplayStep::new(retry_after as f64, move || press.call(PressKey::Apply)),
            AutoplayStep::new(PRESS_LEAD, apply_action),
            AutoplayStep::new(rest_after as f64, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(2600.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let current_period = period_id();
        let current_summary = summary();
        let current_action = action_status();
        let announcement = announcement_of(current_summary.status, current_action, &period_line());
        let spoken = spoken_unless(demo.is_autoplaying(), &announcement).to_string();
        let is_generate_pressed = pressed() == Some(PressKey::Generate);
        let is_apply_pressed = pressed() == Some(PressKey::Apply);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(54.0))
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(demo.is_in_view()).child(
                    AgentHealth::new(
                        report_of(current_period),
                        current_period,
                        current_summary,
                        current_action,
                    )
                    .on_period_change(change_period)
                    .summary_text(summary_of(current_period))
                    .on_generate_summary(move |()| generate_summary())
                    .on_stop_summary(move |()| stop_summary())
                    .on_apply_action(move |()| apply_action())
                    .is_generate_pressed(is_generate_pressed)
                    .is_apply_pressed(is_apply_pressed),
                ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(demo.probe())
            .child(kept.probe())
    }
}
