use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, TriangleAlertIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

fn segment_in(segments: &[StackSegment], id: &str) -> Option<StackSegment> {
    segments
        .iter()
        .find(|segment| segment.entity.id == id)
        .copied()
}

/// One part of the bar: it fades in and out, and glides to its new place
/// and size.
#[component]
fn BarSegment(
    first: StackSegment,
    segments: Signal<Vec<StackSegment>>,
    presence: PresenceRow,
) -> impl IntoView {
    let id = first.entity.id;
    let presence = use_row_presence(presence, FADE_PRESENCE);
    // A leaving segment keeps the place it last had.
    let segment = Memo::new(move |previous: Option<&StackSegment>| {
        let last = previous.copied().unwrap_or(first);
        let current = segments.with(|segments| segment_in(segments, id));
        current.unwrap_or(last)
    });
    let style = move || {
        let lead = segment.with(segment_style_of);
        let look = presence.style();
        format!("{lead};{look}")
    };
    let class = cn(&["absolute inset-0 origin-left", BAR_TRAVEL]);
    view! { <span class=class style=style node_ref=presence.node()></span> }
}

/// The surface's mark after a segment that holds spend.
#[component]
fn BarGap(first: StackSegment, segments: Signal<Vec<StackSegment>>) -> impl IntoView {
    let id = first.entity.id;
    let segment = Memo::new(move |previous: Option<&StackSegment>| {
        let last = previous.copied().unwrap_or(first);
        let current = segments.with(|segments| segment_in(segments, id));
        current.unwrap_or(last)
    });
    let style = move || segment.with(gap_style_of);
    let class = cn(&["absolute inset-0", BAR_TRAVEL]);
    view! {
        <span class=class style=style>
            <span class="bg-card absolute inset-y-0 start-0 w-0.5"></span>
        </span>
    }
}

fn segment_key_of(segment: &StackSegment) -> &'static str {
    segment.entity.id
}

/// The spend stacked on one bar, with a tick at the limit.
#[component]
fn StackedBar(
    entities: Signal<&'static [UsageEntity]>,
    reading: Signal<UsageReading>,
    label: Signal<String>,
) -> impl IntoView {
    let segments = Signal::derive(move || stack_of(entities.get(), reading.get().scale));
    let spent = Signal::derive(move || spent_of(segments.get()));
    let list = use_presence_list(segments, segment_key_of, PresenceMode::Sync);
    let spoken = move || {
        let current = reading.get();
        meter_spoken_of(current.total, current.limit)
    };
    let value_max = move || reading.get().limit.to_string();
    let value_now = move || {
        let current = reading.get();
        let shown = current.total.min(current.limit);
        shown.to_string()
    };
    let limit = Signal::derive(move || reading.get().limit);
    let tick_style = move || {
        let current = reading.get();
        tick_style_of(current.limit, current.scale)
    };
    let tick_class = cn(&["pointer-events-none absolute inset-0", BAR_TRAVEL]);
    view! {
        <div class="relative pt-1 pb-5">
            <div
                role="meter"
                aria-label=label
                aria-valuemin="0"
                aria-valuemax=value_max
                aria-valuenow=value_now
                aria-valuetext=spoken
                class="bg-foreground/[0.05] relative h-3 overflow-hidden rounded-full"
            >
                <For each=move || list.rows() key=|row| row.key let:row>
                    <BarSegment first=row.item segments=segments presence=row.presence />
                </For>
                <For each=move || spent.get() key=|segment| segment.entity.id let:segment>
                    <BarGap first=segment segments=spent />
                </For>
            </div>
            <div class=tick_class style=tick_style>
                <span
                    aria-hidden="true"
                    class="bg-foreground/60 absolute start-0 top-0 h-5 w-0.5 -translate-x-1/2 rounded-full"
                ></span>
                <span class="text-muted-foreground absolute start-0 top-6 -translate-x-1/2 text-[11px] whitespace-nowrap">
                    "Limit "
                    <MotionNumber value=limit format=WHOLE_USD />
                </span>
            </div>
        </div>
    }
}

fn entity_in(entities: &[UsageEntity], id: &str) -> Option<UsageEntity> {
    entities.iter().find(|entity| entity.id == id).copied()
}

/// One line of the legend: its colour, its name, its share and its spend.
#[component]
fn LegendRow(
    first: UsageEntity,
    entities: Signal<&'static [UsageEntity]>,
    presence: PresenceRow,
) -> impl IntoView {
    let id = first.id;
    let presence = use_row_presence(presence, FADE_PRESENCE);
    // A leaving line keeps the figures it last had.
    let figures = Memo::new(move |previous: Option<&(UsageEntity, f64)>| {
        let last = previous.copied().unwrap_or((first, 0.0));
        let all = entities.get();
        let Some(entity) = entity_in(all, id) else {
            return last;
        };
        let share = share_percent_of(&entity, all);
        (entity, share)
    });
    let share = Signal::derive(move || figures.get().1);
    let spend = Signal::derive(move || figures.get().0.spend_usd);
    view! {
        <li
            class="flex h-8 items-center gap-2.5 text-[13px]"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=dot_style_of(&first)></span>
            <span class="min-w-0 flex-1 truncate">{first.name}</span>
            <MotionNumber
                value=share
                format=PERCENT
                suffix="%"
                class="text-muted-foreground w-10 justify-end text-xs"
            />
            <MotionNumber value=spend format=USD class="w-20 justify-end" />
        </li>
    }
}

fn entity_key_of(entity: &UsageEntity) -> &'static str {
    entity.id
}

#[component]
fn Legend(entities: Signal<&'static [UsageEntity]>) -> impl IntoView {
    let items = Signal::derive(move || entities.get().to_vec());
    let list = use_presence_list(items, entity_key_of, PresenceMode::PopLayout);
    view! {
        <AnimatedSize>
            <ul aria-label="Spend by entity" class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <LegendRow first=row.item entities=entities presence=row.presence />
                </For>
            </ul>
        </AnimatedSize>
    }
}

fn numbered_spend_of(daily_usd: &[f64]) -> Vec<(usize, f64)> {
    daily_usd.iter().copied().enumerate().collect()
}

fn day_spend_in(period: &UsagePeriod, index: usize) -> f64 {
    let spend = period.daily_usd.get(index);
    spend.copied().unwrap_or(0.0)
}

/// The spend of one day as a bar that rises to its share of the busiest
/// day.
#[component]
fn DayBar(index: usize, period: Signal<UsagePeriod>) -> impl IntoView {
    let class = move || day_class_of(index, period.get().today_index);
    let style = move || {
        let current = period.get();
        let spend = day_spend_in(&current, index);
        let max_spend = max_of(current.daily_usd);
        daily_bar_style_of(spend, max_spend, index)
    };
    view! { <span class=class style=style></span> }
}

fn day_indexes_of(period: &UsagePeriod) -> Vec<usize> {
    (0..period.daily_usd.len()).collect()
}

fn ahead_days_of(period: &UsagePeriod) -> Vec<usize> {
    (0..ahead_count_of(period)).collect()
}

fn day_row_of(entry: (usize, f64)) -> AnyView {
    let day = entry.0 + 1;
    let spend = usd_text_of(entry.1);
    view! {
        <tr>
            <th scope="row">{format!("Day {day}")}</th>
            <td>{spend}</td>
        </tr>
    }
    .into_any()
}

#[component]
fn DailyBars(period: Signal<UsagePeriod>) -> impl IntoView {
    let day_count_label = move || period.with(day_count_label_of);
    let resets_on = move || format!("Resets on {}", period.get().resets_on);
    let caption = move || format!("Spend per day, {}", period.get().label);
    let rows = move || {
        let spends = numbered_spend_of(period.get().daily_usd);
        spends.into_iter().map(day_row_of).collect_view()
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <div aria-hidden="true" class="flex h-12 items-end gap-[3px]">
                <For each=move || period.with(day_indexes_of) key=|index| *index let:index>
                    <DayBar index=index period=period />
                </For>
                <For each=move || period.with(ahead_days_of) key=|day| *day let:_day>
                    <span class="hairline-border border-foreground/15 h-2 min-w-0 flex-1 rounded-[2px] border-dashed"></span>
                </For>
            </div>
            <div class="text-muted-foreground flex items-center justify-between gap-3 text-xs">
                <span>{day_count_label}</span>
                <span>{resets_on}</span>
            </div>
            <div class="sr-only">
                <table>
                    <caption>{caption}</caption>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </div>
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
    raise_state: Signal<MorphState>,
    on_raise_limit: Callback<()>,
    is_raise_pressed: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let style = move || presence.style();
    let Note::Raised(line) = note else {
        let raise_class =
            Signal::derive(move || pressed_quiet_of(is_raise_pressed.get()).to_string());
        let raise = Callback::new(move |_: ev::MouseEvent| on_raise_limit.run(()));
        return view! {
            <div class="@container" style=style node_ref=presence.node()>
                <div class="bg-warning/10 flex flex-col gap-2.5 rounded-lg p-3 @lg:flex-row @lg:items-center">
                    <p class="text-warning-foreground flex min-w-0 flex-1 items-start gap-2 text-xs leading-5">
                        <TriangleAlertIcon class="mt-0.5 size-3.5 shrink-0" />
                        "Agents pause when the limit is reached. Raise it to keep them running until the reset."
                    </p>
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        state=raise_state
                        labels=raise_labels()
                        on_click=raise
                        class=raise_class
                    />
                </div>
            </div>
        }
        .into_any();
    };
    view! {
        <p
            class="text-muted-foreground flex items-center gap-2 text-xs"
            style=style
            node_ref=presence.node()
        >
            <CheckIcon class="text-success-foreground size-3.5" />
            {line}
        </p>
    }
    .into_any()
}

/// The spend of a period against its limit: a stacked bar, a legend
/// grouped by model or agent, the spend per day, and a notice near the
/// limit.
#[component]
fn UsageByModel(
    period: Signal<UsagePeriod>,
    period_id: Signal<PeriodId>,
    on_period_change: Callback<PeriodId>,
    group_by: Signal<GroupBy>,
    on_group_by_change: Callback<GroupBy>,
    raise_state: Signal<MorphState>,
    on_raise_limit: Callback<()>,
    raised_line: Signal<Option<String>>,
    /// Shows Raise limit held down, for a demonstration that presses it.
    is_raise_pressed: Signal<bool>,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let entities = Signal::derive(move || entities_of(&period.get(), group_by.get()));
    let reading = Signal::derive(move || reading_of(&period.get(), group_by.get()));
    let total = Signal::derive(move || reading.get().total);
    let limit = Signal::derive(move || reading.get().limit);
    let used_percent = Signal::derive(move || reading.get().used_percent);
    let used_class = Signal::derive(move || used_class_of(reading.get().is_near_limit));
    let notes = Signal::derive(move || {
        let is_near_limit = reading.get().is_near_limit;
        let is_raising = raise_state.get() != MorphState::Idle;
        let is_notice_shown = is_near_limit || is_raising;
        let trace = trace_of(raised_line.get(), is_notice_shown);
        notes_of(is_notice_shown, trace)
    });
    let note_list = use_presence_list(notes, note_key_of, PresenceMode::PopLayout);
    let group_label = Signal::derive(move || format!("Spend by {}", group_by.get().key()));
    let period_value = Signal::derive(move || period_id.get().key().to_string());
    let group_value = Signal::derive(move || group_by.get().key().to_string());
    let change_period =
        Callback::new(move |key: String| on_period_change.run(PeriodId::from_key(&key)));
    let change_group_by =
        Callback::new(move |key: String| on_group_by_change.run(GroupBy::from_key(&key)));
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2">
                    <h3 id=title_id class="text-sm font-medium">
                        "Usage"
                    </h3>
                    <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                </div>
                <Segments value=period_value segments=periods() on_value_change=change_period label="Period" />
            </header>
            <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
                <p class="flex items-baseline gap-1.5">
                    <MotionNumber value=total format=USD class="text-2xl font-semibold" />
                    <span class="text-muted-foreground text-[13px]">
                        "of "
                        <MotionNumber value=limit format=WHOLE_USD />
                    </span>
                </p>
                <MotionNumber value=used_percent format=PERCENT suffix="% used" class=used_class />
            </div>
            <StackedBar entities=entities reading=reading label=group_label />
            <div class="flex flex-col gap-1">
                <div class="flex items-center justify-between gap-2">
                    <span class="text-muted-foreground text-xs">"Group by"</span>
                    <Segments
                        value=group_value
                        segments=groupings()
                        on_value_change=change_group_by
                        label="Group the spend by"
                    />
                </div>
                <Legend entities=entities />
            </div>
            <DailyBars period=period />
            <For each=move || note_list.rows() key=|row| row.key let:row>
                <NoteRow
                    note=row.item
                    presence=row.presence
                    raise_state=raise_state
                    on_raise_limit=on_raise_limit
                    is_raise_pressed=is_raise_pressed
                />
            </For>
        </section>
    }
    .into_any()
}

/// The spend of the month against its limit, played on its own: the month
/// starts from nothing, the limit is raised, and the spend is grouped by
/// agent and back.
#[component]
pub fn Run09() -> impl IntoView {
    let period_id = RwSignal::new(PeriodId::ThisMonth);
    let group_by = RwSignal::new(GroupBy::Model);
    let raised_limit = RwSignal::new(None::<f64>);
    let raise_state = RwSignal::new(MorphState::Idle);
    let is_month_starting = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<&'static str>();
    let change_period = Callback::new(move |next: PeriodId| {
        period_id.set(next);
        let line = period_message_of(next, raised_limit.get_untracked());
        message.set(line);
    });
    let change_group_by = Callback::new(move |next: GroupBy| {
        group_by.set(next);
        message.set(format!("Spend grouped by {}", next.key()));
    });
    let raise_limit = Callback::new(move |()| {
        let is_idle = raise_state.get_untracked() == MorphState::Idle;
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
    });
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
        AutoplayStep::new(RAISE_AFTER_MS, move || press.run(RAISE)),
        AutoplayStep::new(PRESS_LEAD, move || raise_limit.run(())),
        AutoplayStep::new(regroup_after as f64, move || {
            change_group_by.run(GroupBy::Agent)
        }),
        AutoplayStep::new(2200.0, move || change_group_by.run(GroupBy::Model)),
        AutoplayStep::new(1200.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    let is_autoplaying = demo.is_autoplaying;
    // A person who takes over while the month is being rewound gets the
    // month as it stands today.
    let period = Signal::derive(move || {
        let is_starting = is_month_starting.get() && is_autoplaying.get();
        period_of(period_id.get(), raised_limit.get(), is_starting)
    });
    let raised_line = Signal::derive(move || raised_line_of(period_id.get(), raised_limit.get()));
    let is_raise_pressed = Signal::derive(move || pressed.get() == Some(RAISE));
    let spoken = Signal::derive(move || {
        message.with(|line| spoken_unless(is_autoplaying.get(), line).to_string())
    });
    use_kept_height(demo.node_ref);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[34rem] w-full max-w-[30rem] flex-col gap-2">
            <ClockGate is_active=demo.is_in_view>
                <UsageByModel
                    period=period
                    period_id=period_id.into()
                    on_period_change=change_period
                    group_by=group_by.into()
                    on_group_by_change=change_group_by
                    raise_state=raise_state.into()
                    on_raise_limit=raise_limit
                    raised_line=raised_line
                    is_raise_pressed=is_raise_pressed
                />
            </ClockGate>
            <LiveRegion message=spoken />
        </div>
    }
}
