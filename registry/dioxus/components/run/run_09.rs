use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, TriangleAlertIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{FADE, rise_presence_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, PartialEq)]
struct UsageEntity {
    id: &'static str,
    name: &'static str,
    /// Fixed per entity, so a colour always means the same model or agent
    /// whatever its rank.
    series: SeriesSlot,
    spend_usd: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct UsagePeriod {
    label: &'static str,
    limit_usd: f64,
    by_model: &'static [UsageEntity],
    by_agent: &'static [UsageEntity],
    /// One spend per day of the period; days not reached yet are left out.
    daily_usd: &'static [f64],
    days_in_period: usize,
    /// Index of today in `daily_usd`, when the period is the current one.
    today_index: Option<usize>,
    resets_on: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupBy {
    Model,
    Agent,
}

impl GroupBy {
    const fn key(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Agent => "agent",
        }
    }

    fn from_key(key: &str) -> Self {
        if key == "agent" {
            return Self::Agent;
        }
        Self::Model
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PeriodId {
    ThisMonth,
    LastMonth,
}

impl PeriodId {
    const fn key(self) -> &'static str {
        match self {
            Self::ThisMonth => "this-month",
            Self::LastMonth => "last-month",
        }
    }

    fn from_key(key: &str) -> Self {
        if key == "last-month" {
            return Self::LastMonth;
        }
        Self::ThisMonth
    }
}

fn segment_of(value: &str, label: &str) -> Segment {
    Segment {
        value: value.to_string(),
        label: label.to_string(),
        is_disabled: false,
    }
}

fn periods() -> Vec<Segment> {
    vec![
        segment_of("this-month", "This month"),
        segment_of("last-month", "Last month"),
    ]
}

fn groupings() -> Vec<Segment> {
    vec![segment_of("model", "Model"), segment_of("agent", "Agent")]
}

const USD: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const WHOLE_USD: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const LOCALE: NumberLocale = NumberLocale::EnUs;

const WARNING_FROM: f64 = 0.8;

/// The bar's scale rounds up in steps of $250, with room above the limit
/// for its tick.
const SCALE_STEP_USD: f64 = 250.0;

const SCALE_HEADROOM: f64 = 1.2;

fn raise_labels() -> MorphLabels {
    MorphLabels {
        idle: "Raise limit".to_string(),
        busy: "Raising".to_string(),
        done: "Raised".to_string(),
    }
}

fn usd_text_of(amount: f64) -> String {
    let format = NumberFormat::new(LOCALE, &WHOLE_USD);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn total_of(entities: &[UsageEntity]) -> f64 {
    let mut total = 0.0;
    for entity in entities {
        total += entity.spend_usd;
    }
    total
}

fn scale_of(limit: f64, total: f64) -> f64 {
    let peak = limit.max(total);
    let with_room = peak * SCALE_HEADROOM;
    let steps = (with_room / SCALE_STEP_USD).ceil();
    steps * SCALE_STEP_USD
}

fn percent_of(value: f64, scale: f64) -> f64 {
    let share = value / scale;
    share * 100.0
}

fn entities_of(period: &UsagePeriod, group_by: GroupBy) -> &'static [UsageEntity] {
    if group_by == GroupBy::Agent {
        return period.by_agent;
    }
    period.by_model
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct StackSegment {
    entity: UsageEntity,
    /// Where the segment starts on the bar and how much of it is its own,
    /// both from 0 to 1.
    start: f64,
    share: f64,
}

const BAR_TRAVEL: &str =
    "transition-transform duration-700 ease-(--ease-out-strong) motion-reduce:transition-none";

fn stack_of(entities: &[UsageEntity], scale: f64) -> Vec<StackSegment> {
    let mut segments = Vec::new();
    let mut start = 0.0;
    for entity in entities {
        let share = entity.spend_usd / scale;
        segments.push(StackSegment {
            entity: *entity,
            start,
            share,
        });
        start += share;
    }
    segments
}

/// A segment is the whole bar, moved to its start and scaled to its share:
/// no width to lay out.
fn segment_style_of(segment: &StackSegment) -> String {
    let offset = segment.start * 100.0;
    let color = series_color_of(segment.entity.series);
    format!(
        "background-color:{color};transform:translateX({offset}%) scaleX({})",
        segment.share
    )
}

/// A gap after a segment: a mark of the surface behind the bar, moved to
/// where the segment ends.
fn gap_style_of(segment: &StackSegment) -> String {
    let end = segment.start + segment.share;
    let offset = end * 100.0;
    format!("transform:translateX({offset}%)")
}

fn has_spend(segment: &StackSegment) -> bool {
    segment.share > 0.0
}

fn spent_of(segments: Vec<StackSegment>) -> Vec<StackSegment> {
    segments.into_iter().filter(has_spend).collect()
}

fn meter_spoken_of(total: f64, limit: f64) -> String {
    let total_text = usd_text_of(total);
    let limit_text = usd_text_of(limit);
    format!("{total_text} spent of a {limit_text} limit")
}

fn tick_style_of(limit: f64, scale: f64) -> String {
    let tick_offset = percent_of(limit, scale);
    format!("transform:translateX({tick_offset}%)")
}

fn dot_style_of(entity: &UsageEntity) -> String {
    let color = series_color_of(entity.series);
    format!("background-color:{color}")
}

fn share_percent_of(entity: &UsageEntity, entities: &[UsageEntity]) -> f64 {
    let total = total_of(entities);
    let base = total.max(1.0);
    percent_of(entity.spend_usd, base)
}

/// Days rise one after the other when a period arrives, 18ms apart.
const DAY_STAGGER_MS: usize = 18;

fn daily_bar_style_of(spend: f64, max_spend: f64, index: usize) -> String {
    let share = spend / max_spend;
    let bounded = share.max(0.04);
    let delay = index * DAY_STAGGER_MS;
    format!("transform:scaleY({bounded});transition-delay:{delay}ms")
}

fn day_fill_of(index: usize, today_index: Option<usize>) -> &'static str {
    if Some(index) == today_index {
        return "bg-primary";
    }
    "bg-foreground/25"
}

const DAY_BAR: &str = "h-full min-w-0 flex-1 origin-bottom rounded-t-[2px] transition-[transform,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn day_class_of(index: usize, today_index: Option<usize>) -> String {
    cn(&[DAY_BAR, day_fill_of(index, today_index)])
}

fn max_of(values: &[f64]) -> f64 {
    let mut max = 1.0;
    for value in values {
        max = f64::max(max, *value);
    }
    max
}

fn day_count_label_of(period: &UsagePeriod) -> String {
    let Some(today_index) = period.today_index else {
        return format!("{} days", period.days_in_period);
    };
    let day = today_index + 1;
    format!("Day {day} of {}", period.days_in_period)
}

fn ahead_count_of(period: &UsagePeriod) -> usize {
    period.days_in_period.saturating_sub(period.daily_usd.len())
}

fn trace_of(raised_line: Option<String>, is_notice_shown: bool) -> Option<String> {
    if is_notice_shown {
        return None;
    }
    raised_line
}

fn used_tone_of(is_near_limit: bool) -> &'static str {
    if is_near_limit {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

fn used_class_of(is_near_limit: bool) -> String {
    cn(&[
        "text-xs transition-colors duration-200",
        used_tone_of(is_near_limit),
    ])
}

/// What sits under the chart: the notice that asks to raise the limit, or
/// the line that says it was raised.
#[derive(Clone, Debug, PartialEq)]
enum Note {
    Notice,
    Raised(String),
}

impl Note {
    fn key(&self) -> &'static str {
        match self {
            Self::Notice => "notice",
            Self::Raised(_) => "raised",
        }
    }
}

fn notes_of(is_notice_shown: bool, trace: Option<String>) -> Vec<Note> {
    let mut notes = Vec::new();
    if is_notice_shown {
        notes.push(Note::Notice);
    }
    if let Some(line) = trace {
        notes.push(Note::Raised(line));
    }
    notes
}

/// The look of the spend's parts as they come and go: a fade.
const FADE_PRESENCE: PresenceMotion = PresenceMotion {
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
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

/// How a period reads: its spend, its limit and how near the limit it is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UsageReading {
    total: f64,
    limit: f64,
    scale: f64,
    used_percent: f64,
    is_near_limit: bool,
}

fn reading_of(period: &UsagePeriod, group_by: GroupBy) -> UsageReading {
    let entities = entities_of(period, group_by);
    let total = total_of(entities);
    let limit = period.limit_usd;
    let scale = scale_of(limit, total);
    let used_share = total / limit;
    let used_percent = used_share * 100.0;
    let is_near_limit = used_share >= WARNING_FROM;
    UsageReading {
        total,
        limit,
        scale,
        used_percent,
        is_near_limit,
    }
}

const THIS_MONTH_MODELS: [UsageEntity; 3] = [
    UsageEntity {
        id: "claude-haiku",
        name: "Claude Haiku",
        series: SeriesSlot::One,
        spend_usd: 96.4,
    },
    UsageEntity {
        id: "claude-sonnet",
        name: "Claude Sonnet",
        series: SeriesSlot::Two,
        spend_usd: 171.2,
    },
    UsageEntity {
        id: "claude-opus",
        name: "Claude Opus",
        series: SeriesSlot::Three,
        spend_usd: 147.6,
    },
];

const THIS_MONTH_AGENTS: [UsageEntity; 4] = [
    UsageEntity {
        id: "planner",
        name: "Planner",
        series: SeriesSlot::One,
        spend_usd: 88.3,
    },
    UsageEntity {
        id: "researcher",
        name: "Researcher",
        series: SeriesSlot::Two,
        spend_usd: 142.1,
    },
    UsageEntity {
        id: "writer",
        name: "Writer",
        series: SeriesSlot::Three,
        spend_usd: 121.5,
    },
    UsageEntity {
        id: "reviewer",
        name: "Reviewer",
        series: SeriesSlot::Four,
        spend_usd: 63.3,
    },
];

const THIS_MONTH_DAILY: [f64; 18] = [
    18.2, 21.4, 24.9, 19.6, 12.1, 9.8, 22.7, 26.3, 25.1, 28.4, 23.0, 11.2, 10.4, 27.9, 30.6, 31.8,
    29.2, 42.6,
];

const THIS_MONTH: UsagePeriod = UsagePeriod {
    label: "this month",
    limit_usd: 500.0,
    by_model: &THIS_MONTH_MODELS,
    by_agent: &THIS_MONTH_AGENTS,
    daily_usd: &THIS_MONTH_DAILY,
    days_in_period: 30,
    today_index: Some(17),
    resets_on: "the 1st",
};

const LAST_MONTH: UsagePeriod = UsagePeriod {
    label: "last month",
    limit_usd: 500.0,
    by_model: &[
        UsageEntity {
            id: "claude-haiku",
            name: "Claude Haiku",
            series: SeriesSlot::One,
            spend_usd: 82.1,
        },
        UsageEntity {
            id: "claude-sonnet",
            name: "Claude Sonnet",
            series: SeriesSlot::Two,
            spend_usd: 131.7,
        },
        UsageEntity {
            id: "claude-opus",
            name: "Claude Opus",
            series: SeriesSlot::Three,
            spend_usd: 104.8,
        },
    ],
    by_agent: &[
        UsageEntity {
            id: "planner",
            name: "Planner",
            series: SeriesSlot::One,
            spend_usd: 71.4,
        },
        UsageEntity {
            id: "researcher",
            name: "Researcher",
            series: SeriesSlot::Two,
            spend_usd: 109.9,
        },
        UsageEntity {
            id: "writer",
            name: "Writer",
            series: SeriesSlot::Three,
            spend_usd: 92.6,
        },
        UsageEntity {
            id: "reviewer",
            name: "Reviewer",
            series: SeriesSlot::Four,
            spend_usd: 44.7,
        },
    ],
    daily_usd: &[
        9.4, 11.2, 12.8, 10.1, 6.2, 5.4, 11.9, 12.6, 13.1, 12.2, 10.8, 5.9, 5.1, 12.4, 13.7, 12.9,
        11.6, 10.2, 6.0, 5.6, 12.1, 13.4, 14.2, 12.7, 11.3, 6.4, 5.8, 12.9, 13.6, 17.1,
    ],
    days_in_period: 30,
    today_index: None,
    resets_on: "the 1st",
};

const RAISED_LIMIT_USD: f64 = 750.0;

const RAISE_BUSY_MS: u64 = 700;

const RAISE_DONE_MS: u64 = 700;

/// Every entity with nothing spent yet.
const fn unspent<const N: usize>(entities: [UsageEntity; N]) -> [UsageEntity; N] {
    let mut unspent = entities;
    let mut index = 0;
    while index < N {
        unspent[index].spend_usd = 0.0;
        index += 1;
    }
    unspent
}

const UNSPENT_MODELS: [UsageEntity; 3] = unspent(THIS_MONTH_MODELS);

const UNSPENT_AGENTS: [UsageEntity; 4] = unspent(THIS_MONTH_AGENTS);

const NO_DAILY_SPEND: [f64; 18] = [0.0; 18];

/// The first morning of the month: nothing spent yet, every day still to
/// come.
const MONTH_START: UsagePeriod = UsagePeriod {
    by_model: &UNSPENT_MODELS,
    by_agent: &UNSPENT_AGENTS,
    daily_usd: &NO_DAILY_SPEND,
    today_index: Some(0),
    ..THIS_MONTH
};

fn this_month_of(is_starting: bool) -> UsagePeriod {
    if is_starting {
        return MONTH_START;
    }
    THIS_MONTH
}

fn period_of(period_id: PeriodId, raised_limit: Option<f64>, is_starting: bool) -> UsagePeriod {
    if period_id == PeriodId::LastMonth {
        return LAST_MONTH;
    }
    let month = this_month_of(is_starting);
    let Some(raised_limit) = raised_limit else {
        return month;
    };
    UsagePeriod {
        limit_usd: raised_limit,
        ..month
    }
}

fn raised_line_of(period_id: PeriodId, raised_limit: Option<f64>) -> Option<String> {
    let is_this_month = period_id == PeriodId::ThisMonth;
    if !is_this_month {
        return None;
    }
    let raised_limit = raised_limit?;
    let limit_text = usd_text_of(raised_limit);
    Some(format!("Limit raised to {limit_text} until the reset"))
}

/// The notice waits on a person: the demonstration raises the limit after
/// this long.
const RAISE_AFTER_MS: f64 = 2500.0;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const RAISE: &str = "raise";

fn period_message_of(period_id: PeriodId, raised_limit: Option<f64>) -> String {
    let period = period_of(period_id, raised_limit, false);
    let total = total_of(period.by_model);
    let total_text = usd_text_of(total);
    format!("{total_text} spent {}", period.label)
}

/// One part of the bar: it fades in and out, and glides to its new place
/// and size.
#[component]
fn BarSegment(segment: StackSegment, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, FADE_PRESENCE);
    let lead = segment_style_of(&segment);
    let look = presence.style();
    let style = format!("{lead};{look}");
    let class = cn(&["absolute inset-0 origin-left", BAR_TRAVEL]);
    rsx! {
        span {
            class,
            style,
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
        }
    }
}

fn segment_key_of(segment: &StackSegment) -> &'static str {
    segment.entity.id
}

/// The spend stacked on one bar, with a tick at the limit.
#[component]
fn StackedBar(entities: &'static [UsageEntity], reading: UsageReading, label: String) -> Element {
    let segments = stack_of(entities, reading.scale);
    let list = use_presence_list(&segments, segment_key_of, PresenceMode::Sync);
    let spent = spent_of(segments);
    let spoken = meter_spoken_of(reading.total, reading.limit);
    let value_now = reading.total.min(reading.limit);
    let tick_style = tick_style_of(reading.limit, reading.scale);
    let tick_class = cn(&["pointer-events-none absolute inset-0", BAR_TRAVEL]);
    let gap_class = cn(&["absolute inset-0", BAR_TRAVEL]);
    rsx! {
        div { class: "relative pt-1 pb-5",
            div {
                role: "meter",
                "aria-label": label,
                "aria-valuemin": "0",
                "aria-valuemax": "{reading.limit}",
                "aria-valuenow": "{value_now}",
                "aria-valuetext": spoken,
                class: "bg-foreground/[0.05] relative h-3 overflow-hidden rounded-full",
                for row in list.rows() {
                    BarSegment {
                        key: "{row.key}",
                        segment: row.item,
                        presence: row.presence,
                    }
                }
                for segment in spent {
                    span {
                        key: "{segment.entity.id}",
                        class: gap_class.clone(),
                        style: gap_style_of(&segment),
                        span { class: "bg-card absolute inset-y-0 start-0 w-0.5" }
                    }
                }
            }
            div { class: tick_class, style: tick_style,
                span {
                    "aria-hidden": "true",
                    class: "bg-foreground/60 absolute start-0 top-0 h-5 w-0.5 -translate-x-1/2 rounded-full",
                }
                span { class: "text-muted-foreground absolute start-0 top-6 -translate-x-1/2 text-[11px] whitespace-nowrap",
                    "Limit "
                    MotionNumber { value: reading.limit, format: WHOLE_USD }
                }
            }
        }
    }
}

fn entity_key_of(entity: &UsageEntity) -> &'static str {
    entity.id
}

fn present_share_of(entity: &UsageEntity, entities: &[UsageEntity]) -> Option<f64> {
    let is_present = entities.iter().any(|current| current.id == entity.id);
    if !is_present {
        return None;
    }
    Some(share_percent_of(entity, entities))
}

/// One line of the legend: its colour, its name, its share and its spend.
/// A leaving line keeps the share it last had.
#[component]
fn LegendRow(entity: UsageEntity, share: Option<f64>, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, FADE_PRESENCE);
    let mut kept_share = use_hook(|| CopyValue::new(0.0));
    if let Some(share) = share {
        kept_share.set(share);
    }
    let shown_share = kept_share.cloned();
    rsx! {
        li {
            class: "flex h-8 items-center gap-2.5 text-[13px]",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span {
                "aria-hidden": "true",
                class: "size-2 shrink-0 rounded-full",
                style: dot_style_of(&entity),
            }
            span { class: "min-w-0 flex-1 truncate", "{entity.name}" }
            MotionNumber {
                value: shown_share,
                format: PERCENT,
                suffix: "%",
                class: "text-muted-foreground w-10 justify-end text-xs",
            }
            MotionNumber {
                value: entity.spend_usd,
                format: USD,
                class: "w-20 justify-end",
            }
        }
    }
}

#[component]
fn Legend(entities: &'static [UsageEntity]) -> Element {
    let list = use_presence_list(entities, entity_key_of, PresenceMode::PopLayout);
    rsx! {
        AnimatedSize {
            ul { "aria-label": "Spend by entity", class: "flex flex-col",
                for row in list.rows() {
                    LegendRow {
                        key: "{row.key}",
                        entity: row.item,
                        share: present_share_of(&row.item, entities),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}

fn day_label_of(index: usize) -> String {
    let day = index + 1;
    format!("Day {day}")
}

#[component]
fn DailyBars(period: UsagePeriod) -> Element {
    let max_spend = max_of(period.daily_usd);
    let ahead_count = ahead_count_of(&period);
    let day_count_label = day_count_label_of(&period);
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { "aria-hidden": "true", class: "flex h-12 items-end gap-[3px]",
                for (index, spend) in period.daily_usd.iter().copied().enumerate() {
                    span {
                        key: "{index}",
                        class: day_class_of(index, period.today_index),
                        style: daily_bar_style_of(spend, max_spend, index),
                    }
                }
                for day in 0..ahead_count {
                    span {
                        key: "ahead-{day}",
                        class: "hairline-border border-foreground/15 h-2 min-w-0 flex-1 rounded-[2px] border-dashed",
                    }
                }
            }
            div { class: "text-muted-foreground flex items-center justify-between gap-3 text-xs",
                span { "{day_count_label}" }
                span { "Resets on {period.resets_on}" }
            }
            div { class: "sr-only",
                table {
                    caption { "Spend per day, {period.label}" }
                    tbody {
                        for (index, spend) in period.daily_usd.iter().copied().enumerate() {
                            tr { key: "{index}",
                                th { scope: "row", {day_label_of(index)} }
                                td { {usd_text_of(spend)} }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn note_key_of(note: &Note) -> &'static str {
    note.key()
}

/// The notice that asks to raise the limit, or the line that says it was
/// raised: each rises in and leaves upward.
#[component]
fn NoteRow(
    note: Note,
    presence: PresenceRow,
    raise_state: MorphState,
    on_raise_limit: EventHandler<()>,
    is_raise_pressed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let Note::Raised(line) = note else {
        return rsx! {
            div {
                class: "@container",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "bg-warning/10 flex flex-col gap-2.5 rounded-lg p-3 @lg:flex-row @lg:items-center",
                    p { class: "text-warning-foreground flex min-w-0 flex-1 items-start gap-2 text-xs leading-5",
                        TriangleAlertIcon { class: "mt-0.5 size-3.5 shrink-0" }
                        "Agents pause when the limit is reached. Raise it to keep them running until the reset."
                    }
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        state: raise_state,
                        labels: raise_labels(),
                        onclick: move |_: MouseEvent| on_raise_limit.call(()),
                        class: pressed_quiet_of(is_raise_pressed),
                    }
                }
            }
        };
    };
    rsx! {
        p {
            class: "text-muted-foreground flex items-center gap-2 text-xs",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            CheckIcon { class: "text-success-foreground size-3.5" }
            "{line}"
        }
    }
}

/// The spend of a period against its limit: a stacked bar, a legend
/// grouped by model or agent, the spend per day, and a notice near the
/// limit.
#[component]
fn UsageByModel(
    period: UsagePeriod,
    period_id: PeriodId,
    on_period_change: EventHandler<PeriodId>,
    group_by: GroupBy,
    on_group_by_change: EventHandler<GroupBy>,
    raise_state: MorphState,
    on_raise_limit: EventHandler<()>,
    raised_line: Option<String>,
    /// Shows Raise limit held down, for a demonstration that presses it.
    is_raise_pressed: bool,
) -> Element {
    let title_id = use_id();
    let entities = entities_of(&period, group_by);
    let reading = reading_of(&period, group_by);
    let is_raising = raise_state != MorphState::Idle;
    let is_notice_shown = reading.is_near_limit || is_raising;
    let trace = trace_of(raised_line, is_notice_shown);
    let notes = notes_of(is_notice_shown, trace);
    let note_list = use_presence_list(&notes, note_key_of, PresenceMode::PopLayout);
    let group_label = format!("Spend by {}", group_by.key());
    let used_class = used_class_of(reading.is_near_limit);
    let change_period = move |key: String| on_period_change.call(PeriodId::from_key(&key));
    let change_group_by = move |key: String| on_group_by_change.call(GroupBy::from_key(&key));
    rsx! {
        section {
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex flex-wrap items-center justify-between gap-2",
                div { class: "flex items-center gap-2",
                    h3 { id: "{title_id}", class: "text-sm font-medium", "Usage" }
                    Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                }
                Segments {
                    value: period_id.key(),
                    segments: periods(),
                    on_value_change: change_period,
                    label: "Period",
                }
            }
            div { class: "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1",
                p { class: "flex items-baseline gap-1.5",
                    MotionNumber {
                        value: reading.total,
                        format: USD,
                        class: "text-2xl font-semibold",
                    }
                    span { class: "text-muted-foreground text-[13px]",
                        "of "
                        MotionNumber { value: reading.limit, format: WHOLE_USD }
                    }
                }
                MotionNumber {
                    value: reading.used_percent,
                    format: PERCENT,
                    suffix: "% used",
                    class: used_class,
                }
            }
            StackedBar { entities, reading, label: group_label }
            div { class: "flex flex-col gap-1",
                div { class: "flex items-center justify-between gap-2",
                    span { class: "text-muted-foreground text-xs", "Group by" }
                    Segments {
                        value: group_by.key(),
                        segments: groupings(),
                        on_value_change: change_group_by,
                        label: "Group the spend by",
                    }
                }
                Legend { entities }
            }
            DailyBars { period }
            for row in note_list.rows() {
                NoteRow {
                    key: "{row.key}",
                    note: row.item,
                    presence: row.presence,
                    raise_state,
                    on_raise_limit,
                    is_raise_pressed,
                }
            }
        }
    }
}

/// The spend of the month against its limit, played on its own: the month
/// starts from nothing, the limit is raised, and the spend is grouped by
/// agent and back.
#[component]
pub fn Run09() -> Element {
    let mut period_id = use_signal(|| PeriodId::ThisMonth);
    let mut group_by = use_signal(|| GroupBy::Model);
    let mut raised_limit = use_signal(|| None::<f64>);
    let mut raise_state = use_signal(|| MorphState::Idle);
    let mut is_month_starting = use_signal(|| false);
    let mut message = use_signal(String::new);
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<&'static str>();
    let change_period = move |next: PeriodId| {
        period_id.set(next);
        let line = period_message_of(next, *raised_limit.peek());
        message.set(line);
    };
    let mut change_group_by = move |next: GroupBy| {
        group_by.set(next);
        message.set(format!("Spend grouped by {}", next.key()));
    };
    let mut raise_limit = move || {
        let is_idle = *raise_state.peek() == MorphState::Idle;
        if !is_idle {
            return;
        }
        raise_state.set(MorphState::Busy);
        timeouts.schedule(move || raise_state.set(MorphState::Done), RAISE_BUSY_MS);
        let settle_delay = RAISE_BUSY_MS + RAISE_DONE_MS;
        let settle = move || {
            raised_limit.set(Some(RAISED_LIMIT_USD));
            raise_state.set(MorphState::Idle);
            let limit_text = usd_text_of(RAISED_LIMIT_USD);
            message.set(format!("Limit raised to {limit_text}"));
        };
        timeouts.schedule(settle, settle_delay);
    };
    let reset_demo = move || {
        timeouts.clear_all();
        period_id.set(PeriodId::ThisMonth);
        group_by.set(GroupBy::Model);
        raised_limit.set(None);
        raise_state.set(MorphState::Idle);
        is_month_starting.set(false);
    };
    let raise_time = RAISE_BUSY_MS + RAISE_DONE_MS;
    let regroup_after = raise_time + 1400;
    let steps = vec![
        AutoplayStep::new(1600.0, move || is_month_starting.set(true)),
        AutoplayStep::new(1000.0, move || is_month_starting.set(false)),
        AutoplayStep::new(RAISE_AFTER_MS, move || press.call(RAISE)),
        AutoplayStep::new(PRESS_LEAD, raise_limit),
        AutoplayStep::new(regroup_after as f64, move || {
            change_group_by(GroupBy::Agent)
        }),
        AutoplayStep::new(2200.0, move || change_group_by(GroupBy::Model)),
        AutoplayStep::new(1200.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(reset_demo);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_autoplaying = demo.is_autoplaying();
    // A person who takes over while the month is being rewound gets the
    // month as it stands today.
    let is_starting = is_month_starting() && is_autoplaying;
    let current_period = period_id();
    let current_limit = raised_limit();
    let period = period_of(current_period, current_limit, is_starting);
    let raised_line = raised_line_of(current_period, current_limit);
    let is_raise_pressed = pressed() == Some(RAISE);
    let spoken = spoken_unless(is_autoplaying, &message()).to_string();
    rsx! {
        div {
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[34rem] w-full max-w-[30rem] flex-col gap-2",
            ClockGate { is_active: demo.is_in_view(),
                UsageByModel {
                    period,
                    period_id: current_period,
                    on_period_change: change_period,
                    group_by: group_by(),
                    on_group_by_change: change_group_by,
                    raise_state: raise_state(),
                    on_raise_limit: move |()| raise_limit(),
                    raised_line,
                    is_raise_pressed,
                }
            }
            LiveRegion { message: spoken }
        }
    }
}
