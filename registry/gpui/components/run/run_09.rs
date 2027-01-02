use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, TriangleAlertIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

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
    series: SeriesSlot,
    spend_usd: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct UsagePeriod {
    label: &'static str,
    limit_usd: f64,
    by_model: &'static [UsageEntity],
    by_agent: &'static [UsageEntity],
    daily_usd: &'static [f64],
    days_in_period: usize,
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
    start: f64,
    share: f64,
}

fn bar_travel_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 700, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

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

fn segment_style_of(segment: &StackSegment) -> Look {
    let offset = segment.start * 100.0;
    let color = series_color_of(segment.entity.series);
    Look::new()
        .bg(color)
        .translate_x(relative(offset as f32 / 100.0))
        .scale_x(segment.share as f32)
}

fn gap_style_of(segment: &StackSegment) -> Look {
    let end = segment.start + segment.share;
    let offset = end * 100.0;
    Look::new().translate_x(relative(offset as f32 / 100.0))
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

fn tick_style_of(limit: f64, scale: f64) -> Look {
    let tick_offset = percent_of(limit, scale);
    Look::new().translate_x(relative(tick_offset as f32 / 100.0))
}

fn dot_style_of(entity: &UsageEntity) -> Look {
    let color = series_color_of(entity.series);
    Look::new().bg(color)
}

fn share_percent_of(entity: &UsageEntity, entities: &[UsageEntity]) -> f64 {
    let total = total_of(entities);
    let base = total.max(1.0);
    percent_of(entity.spend_usd, base)
}

const DAY_STAGGER_MS: usize = 18;

fn daily_bar_style_of(spend: f64, max_spend: f64, index: usize) -> Look {
    let share = spend / max_spend;
    let bounded = share.max(0.04);
    let delay = index * DAY_STAGGER_MS;
    Look::new()
        .scale_y(bounded as f32)
        .transition_delay(delay as u64)
}

fn day_fill_of(index: usize, today_index: Option<usize>) -> Look {
    if Some(index) == today_index {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.25))
}

fn day_bar_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .origin(0.5, 1.0)
        .rounded_t(px(2.0))
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn day_look_of(index: usize, today_index: Option<usize>) -> Look {
    cn([day_bar_look(), day_fill_of(index, today_index)])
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

fn used_tone_of(is_near_limit: bool) -> Look {
    if is_near_limit {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn used_look_of(is_near_limit: bool) -> Look {
    cn([
        Look::new()
            .text_xs()
            .line_height(rems(1.0))
            .transition(Moves::COLORS, 200, Curve::Default),
        used_tone_of(is_near_limit),
    ])
}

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

const RAISE_AFTER_MS: f64 = 2500.0;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const RAISE: &str = "raise";

fn period_message_of(period_id: PeriodId, raised_limit: Option<f64>) -> String {
    let period = period_of(period_id, raised_limit, false);
    let total = total_of(period.by_model);
    let total_text = usd_text_of(total);
    format!("{total_text} spent {}", period.label)
}

struct BarSegment {
    key: Key,
    segment: StackSegment,
    presence: PresenceRow,
}

component!(BarSegment);

impl BarSegment {
    #[track_caller]
    pub fn new(segment: StackSegment, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            segment,
            presence,
        }
    }
}

impl RenderOnce for BarSegment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            segment, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_PRESENCE);
        let lead = segment_style_of(&segment);
        let look = presence.look();
        let style = cn([lead, look]);
        let look = cn([
            Look::new().absolute().inset_0().origin(0.0, 0.5),
            bar_travel_look(),
        ]);
        div().look(cn([look, style])).carried(presence)
    }
}

fn segment_key_of(segment: &StackSegment) -> &'static str {
    segment.entity.id
}

struct StackedBar {
    key: Key,
    entities: &'static [UsageEntity],
    reading: UsageReading,
    label: String,
}

component!(StackedBar);

impl StackedBar {
    #[track_caller]
    pub fn new(entities: &'static [UsageEntity], reading: UsageReading) -> Self {
        Self {
            key: Key::here(),
            entities,
            reading,
            label: String::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for StackedBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entities,
            reading,
            label,
            ..
        } = self;

        let segments = stack_of(entities, reading.scale);
        let list = use_presence_list(window, cx, &segments, segment_key_of, PresenceMode::Sync);
        let spent = spent_of(segments);
        let spoken = meter_spoken_of(reading.total, reading.limit);
        let value_now = reading.total.min(reading.limit);
        let tick_style = tick_style_of(reading.limit, reading.scale);
        let tick_look = cn([
            Look::new().pointer_events_none().absolute().inset_0(),
            bar_travel_look(),
        ]);
        let gap_look = cn([Look::new().absolute().inset_0(), bar_travel_look()]);
        div()
            .look(Look::new().relative().pt_1().pb_5())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .relative()
                            .h_3()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::Meter)
                    .aria_label(label)
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value(reading.limit)
                    .aria_numeric_value(value_now)
                    .aria_value(spoken)
                    .children(
                        list.rows()
                            .into_iter()
                            .map(|row| BarSegment::new(row.item, row.presence).key(row.key)),
                    )
                    .children(spent.into_iter().map(|segment| {
                        div()
                            .id(segment.entity.id)
                            .look(cn([gap_look.clone(), gap_style_of(&segment)]))
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().card)
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .left_0()
                                        .w_0p5(),
                                ),
                            )
                    })),
            )
            .child(
                div()
                    .look(cn([tick_look, tick_style]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.6))
                                    .absolute()
                                    .left_0()
                                    .top_0()
                                    .h_5()
                                    .w_0p5()
                                    .translate_x(relative(-0.5))
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .left_0()
                                    .top_6()
                                    .translate_x(relative(-0.5))
                                    .text_size(px(11.0))
                                    .whitespace_nowrap(),
                            )
                            .child("Limit ")
                            .child(MotionNumber::new().value(reading.limit).format(WHOLE_USD)),
                    ),
            )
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

struct LegendRow {
    key: Key,
    entity: UsageEntity,
    share: Option<f64>,
    presence: PresenceRow,
}

component!(LegendRow);

impl LegendRow {
    #[track_caller]
    pub fn new(entity: UsageEntity, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entity,
            share: None,
            presence,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = Some(share);
        self
    }
}

impl RenderOnce for LegendRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entity,
            share,
            presence,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_PRESENCE);
        let kept_share = use_hook(window, cx, || CopyValue::new(0.0));
        if let Some(share) = share {
            kept_share.set(share);
        }
        let shown_share = kept_share.cloned();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .h_8()
                    .items_center()
                    .gap_2p5()
                    .text_size(px(13.0)),
                presence.look(),
            ]))
            .child(
                div()
                    .look(cn([
                        Look::new().size_2().flex_shrink_0().rounded_full(),
                        dot_style_of(&entity),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(entity.name),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_10()
                            .justify_end()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .value(shown_share)
                    .format(PERCENT)
                    .suffix("%"),
            )
            .child(
                MotionNumber::new()
                    .look(Look::new().w_20().justify_end())
                    .value(entity.spend_usd)
                    .format(USD),
            )
            .carried(presence)
    }
}

struct Legend {
    key: Key,
    entities: &'static [UsageEntity],
}

component!(Legend);

impl Legend {
    #[track_caller]
    pub fn new(entities: &'static [UsageEntity]) -> Self {
        Self {
            key: Key::here(),
            entities,
        }
    }
}

impl RenderOnce for Legend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { entities, .. } = self;

        let list = use_presence_list(window, cx, entities, entity_key_of, PresenceMode::PopLayout);
        AnimatedSize::new().child(
            div()
                .look(Look::new().flex().flex_col())
                .role(Role::List)
                .aria_label("Spend by entity")
                .children(list.rows().into_iter().map(|row| {
                    LegendRow::new(row.item, row.presence)
                        .key(row.key)
                        .when_some(present_share_of(&row.item, entities), |parent, share| {
                            parent.share(share)
                        })
                })),
        )
    }
}

fn day_label_of(index: usize) -> String {
    let day = index + 1;
    format!("Day {day}")
}

struct DailyBars {
    key: Key,
    period: UsagePeriod,
}

component!(DailyBars);

impl DailyBars {
    #[track_caller]
    pub fn new(period: UsagePeriod) -> Self {
        Self {
            key: Key::here(),
            period,
        }
    }
}

impl RenderOnce for DailyBars {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { period, .. } = self;

        let max_spend = max_of(period.daily_usd);
        let ahead_count = ahead_count_of(&period);
        let day_count_label = day_count_label_of(&period);
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().h_12().items_end().gap(px(3.0)))
                    .data("aria-hidden", true)
                    .children(
                        period
                            .daily_usd
                            .iter()
                            .copied()
                            .enumerate()
                            .map(|(index, spend)| {
                                div().id(index).look(cn([
                                    day_look_of(index, period.today_index),
                                    daily_bar_style_of(spend, max_spend, index),
                                ]))
                            }),
                    )
                    .children((0..ahead_count).map(|day| {
                        div().id(format!("ahead-{day}")).look(
                            Look::new()
                                .hairline_border()
                                .border_color(theme().foreground.opacity(0.15))
                                .h_2()
                                .min_w_0()
                                .flex_1()
                                .rounded(px(2.0))
                                .border_dashed(),
                        )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().child(day_count_label))
                    .child(div().child(format!("Resets on {}", period.resets_on))),
            )
            .child(
                div().look(Look::new().sr_only()).child(
                    html::table()
                        .child(html::caption().child(format!("Spend per day, {}", period.label)))
                        .child(
                            html::table_part().children(
                                period.daily_usd.iter().copied().enumerate().map(
                                    |(index, spend)| {
                                        html::table_row()
                                            .key(index)
                                            .child(html::table_cell().child(day_label_of(index)))
                                            .child(html::table_cell().child(usd_text_of(spend)))
                                    },
                                ),
                            ),
                        ),
                ),
            )
    }
}

fn note_key_of(note: &Note) -> &'static str {
    note.key()
}

struct NoteRow {
    key: Key,
    note: Note,
    presence: PresenceRow,
    raise_state: MorphState,
    on_raise_limit: EventHandler<()>,
    is_raise_pressed: bool,
}

component!(NoteRow);

impl NoteRow {
    #[track_caller]
    pub fn new(note: Note, presence: PresenceRow, raise_state: MorphState) -> Self {
        Self {
            key: Key::here(),
            note,
            presence,
            raise_state,
            on_raise_limit: Callback::new(|_| {}),
            is_raise_pressed: false,
        }
    }

    pub fn on_raise_limit(mut self, on_raise_limit: impl Fn(()) + 'static) -> Self {
        self.on_raise_limit = Callback::new(on_raise_limit);
        self
    }

    pub fn is_raise_pressed(mut self, is_raise_pressed: bool) -> Self {
        self.is_raise_pressed = is_raise_pressed;
        self
    }
}

impl RenderOnce for NoteRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            note,
            presence,
            raise_state,
            on_raise_limit,
            is_raise_pressed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let Note::Raised(line) = note else {
            return div()
                .look(cn([Look::new().container(), presence.look()]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().warning.opacity(0.1))
                                .flex()
                                .flex_col()
                                .gap_2p5()
                                .rounded(theme().radius_lg)
                                .p_3()
                                .at_container(
                                    px(512.0),
                                    |look| look.flex_row().items_center(),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().warning_foreground)
                                        .flex()
                                        .min_w_0()
                                        .flex_1()
                                        .items_start()
                                        .gap_2()
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(
                                    TriangleAlertIcon::new()
                                        .look(Look::new().mt_0p5().size_3p5().flex_shrink_0()),
                                )
                                .child(
                                    "Agents pause when the limit is reached. Raise it to keep them running until the reset.",
                                ),
                        )
                        .child(
                            MorphButton::new()
                                .look(pressed_quiet_of(is_raise_pressed))
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .state(raise_state)
                                .labels(raise_labels())
                                .on_click(move |_: ClickEvent| on_raise_limit.call(())),
                        ),
                )
                .carried(presence)
                .into_any_element();
        };
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(
                CheckIcon::new().look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .size_3p5(),
                ),
            )
            .child(line)
            .carried(presence)
            .into_any_element()
    }
}

struct UsageByModel {
    key: Key,
    period: UsagePeriod,
    period_id: PeriodId,
    on_period_change: EventHandler<PeriodId>,
    group_by: GroupBy,
    on_group_by_change: EventHandler<GroupBy>,
    raise_state: MorphState,
    on_raise_limit: EventHandler<()>,
    raised_line: Option<String>,
    is_raise_pressed: bool,
}

component!(UsageByModel);

impl UsageByModel {
    #[track_caller]
    pub fn new(
        period: UsagePeriod,
        period_id: PeriodId,
        group_by: GroupBy,
        raise_state: MorphState,
    ) -> Self {
        Self {
            key: Key::here(),
            period,
            period_id,
            on_period_change: Callback::new(|_| {}),
            group_by,
            on_group_by_change: Callback::new(|_| {}),
            raise_state,
            on_raise_limit: Callback::new(|_| {}),
            raised_line: None,
            is_raise_pressed: false,
        }
    }

    pub fn on_period_change(mut self, on_period_change: impl Fn(PeriodId) + 'static) -> Self {
        self.on_period_change = Callback::new(on_period_change);
        self
    }

    pub fn on_group_by_change(mut self, on_group_by_change: impl Fn(GroupBy) + 'static) -> Self {
        self.on_group_by_change = Callback::new(on_group_by_change);
        self
    }

    pub fn on_raise_limit(mut self, on_raise_limit: impl Fn(()) + 'static) -> Self {
        self.on_raise_limit = Callback::new(on_raise_limit);
        self
    }

    pub fn raised_line(mut self, raised_line: impl Into<String>) -> Self {
        self.raised_line = Some(raised_line.into());
        self
    }

    pub fn is_raise_pressed(mut self, is_raise_pressed: bool) -> Self {
        self.is_raise_pressed = is_raise_pressed;
        self
    }
}

impl RenderOnce for UsageByModel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            period,
            period_id,
            on_period_change,
            group_by,
            on_group_by_change,
            raise_state,
            on_raise_limit,
            raised_line,
            is_raise_pressed,
            ..
        } = self;

        let entities = entities_of(&period, group_by);
        let reading = reading_of(&period, group_by);
        let is_raising = raise_state != MorphState::Idle;
        let is_notice_shown = reading.is_near_limit || is_raising;
        let trace = trace_of(raised_line, is_notice_shown);
        let notes = notes_of(is_notice_shown, trace);
        let note_list = use_presence_list(window, cx, &notes, note_key_of, PresenceMode::PopLayout);
        let group_label = format!("Spend by {}", group_by.key());
        let used_look = used_look_of(reading.is_near_limit);
        let change_period = move |key: String| on_period_change.call(PeriodId::from_key(&key));
        let change_group_by = move |key: String| on_group_by_change.call(GroupBy::from_key(&key));
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .overflow_x_hidden()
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
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Usage"),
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
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1p5())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(reading.total)
                                    .format(USD),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("of ")
                                    .child(
                                        MotionNumber::new().value(reading.limit).format(WHOLE_USD),
                                    ),
                            ),
                    )
                    .child(
                        MotionNumber::new()
                            .look(used_look)
                            .value(reading.used_percent)
                            .format(PERCENT)
                            .suffix("% used"),
                    ),
            )
            .child(StackedBar::new(entities, reading).label(group_label))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Group by"),
                            )
                            .child(
                                Segments::new()
                                    .value(group_by.key())
                                    .segments(groupings())
                                    .on_value_change(change_group_by)
                                    .label("Group the spend by"),
                            ),
                    )
                    .child(Legend::new(entities)),
            )
            .child(DailyBars::new(period))
            .children(note_list.rows().into_iter().map(|row| {
                NoteRow::new(row.item, row.presence, raise_state)
                    .key(row.key)
                    .on_raise_limit({
                        let on_raise_limit = on_raise_limit.clone();
                        move |event| on_raise_limit.call(event)
                    })
                    .is_raise_pressed(is_raise_pressed)
            }))
    }
}

pub struct Run09 {
    key: Key,
}

component!(Run09);
ndekoui_gpui::default_new!(Run09);

#[allow(dead_code)]
impl Run09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period_id = use_signal(window, cx, || PeriodId::ThisMonth);
        let group_by = use_signal(window, cx, || GroupBy::Model);
        let raised_limit = use_signal(window, cx, || None::<f64>);
        let raise_state = use_signal(window, cx, || MorphState::Idle);
        let is_month_starting = use_signal(window, cx, || false);
        let message = use_signal(window, cx, String::new);
        let timeouts = use_timeouts(window, cx);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let change_period = {
            let message = message.clone();
            let period_id = period_id.clone();
            let raised_limit = raised_limit.clone();
            move |next: PeriodId| {
                period_id.set(next);
                let line = period_message_of(next, *raised_limit.peek());
                message.set(line);
            }
        };
        let change_group_by = {
            let group_by = group_by.clone();
            let message = message.clone();
            move |next: GroupBy| {
                group_by.set(next);
                message.set(format!("Spend grouped by {}", next.key()));
            }
        };
        let raise_limit = {
            let message = message.clone();
            let raise_state = raise_state.clone();
            let raised_limit = raised_limit.clone();
            let timeouts = timeouts.clone();
            move || {
                let is_idle = *raise_state.peek() == MorphState::Idle;
                if !is_idle {
                    return;
                }
                raise_state.set(MorphState::Busy);
                timeouts.schedule(
                    {
                        let raise_state = raise_state.clone();
                        move || raise_state.set(MorphState::Done)
                    },
                    RAISE_BUSY_MS,
                );
                let settle_delay = RAISE_BUSY_MS + RAISE_DONE_MS;
                let settle = {
                    let message = message.clone();
                    let raise_state = raise_state.clone();
                    let raised_limit = raised_limit.clone();
                    move || {
                        raised_limit.set(Some(RAISED_LIMIT_USD));
                        raise_state.set(MorphState::Idle);
                        let limit_text = usd_text_of(RAISED_LIMIT_USD);
                        message.set(format!("Limit raised to {limit_text}"));
                    }
                };
                timeouts.schedule(settle, settle_delay);
            }
        };
        let reset_demo = {
            let group_by = group_by.clone();
            let is_month_starting = is_month_starting.clone();
            let period_id = period_id.clone();
            let raise_state = raise_state.clone();
            let raised_limit = raised_limit.clone();
            move || {
                timeouts.clear_all();
                period_id.set(PeriodId::ThisMonth);
                group_by.set(GroupBy::Model);
                raised_limit.set(None);
                raise_state.set(MorphState::Idle);
                is_month_starting.set(false);
            }
        };
        let raise_time = RAISE_BUSY_MS + RAISE_DONE_MS;
        let regroup_after = raise_time + 1400;
        let steps = vec![
            AutoplayStep::new(1600.0, {
                let is_month_starting = is_month_starting.clone();
                move || is_month_starting.set(true)
            }),
            AutoplayStep::new(1000.0, {
                let is_month_starting = is_month_starting.clone();
                move || is_month_starting.set(false)
            }),
            AutoplayStep::new(RAISE_AFTER_MS, move || press.call(RAISE)),
            AutoplayStep::new(PRESS_LEAD, raise_limit),
            AutoplayStep::new(regroup_after as f64, {
                let change_group_by = change_group_by.clone();
                move || change_group_by(GroupBy::Agent)
            }),
            AutoplayStep::new(2200.0, {
                let change_group_by = change_group_by.clone();
                move || change_group_by(GroupBy::Model)
            }),
            AutoplayStep::new(1200.0, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(2600.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_autoplaying = demo.is_autoplaying();
        let is_starting = is_month_starting() && is_autoplaying;
        let current_period = period_id();
        let current_limit = raised_limit();
        let period = period_of(current_period, current_limit, is_starting);
        let raised_line = raised_line_of(current_period, current_limit);
        let is_raise_pressed = pressed() == Some(RAISE);
        let spoken = spoken_unless(is_autoplaying, &message()).to_string();
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(34.0))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(demo.is_in_view()).child(
                    UsageByModel::new(period, current_period, group_by(), raise_state())
                        .on_period_change(change_period)
                        .on_group_by_change(change_group_by)
                        .on_raise_limit(move |()| raise_limit())
                        .when_some(raised_line, |parent, raised_line| {
                            parent.raised_line(raised_line)
                        })
                        .is_raise_pressed(is_raise_pressed),
                ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(demo.probe())
            .child(kept.probe())
    }
}
