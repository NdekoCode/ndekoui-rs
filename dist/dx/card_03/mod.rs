use dioxus::prelude::*;
use ndekoui_dioxus::icons::{TrendingDownIcon, TrendingUpIcon};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::demonstration::spoken_unless;
use crate::components::hatch::hatch_of;
use crate::components::card::Card;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::sample_note::SampleNote;
use self::parts::use_card_demo::use_card_demo;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RevenueChannel {
    pub id: &'static str,
    pub name: &'static str,
    pub amount: f64,
    /// The colour the channel keeps from one month to the next.
    pub series: SeriesSlot,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RevenueMonth {
    pub id: &'static str,
    /// The full name for sentences, and the short one for the switch:
    /// "November", "Nov".
    pub name: &'static str,
    pub short_name: &'static str,
    pub days_in_month: usize,
    /// Revenue to date at the end of each day so far, one value per day,
    /// each at least the one before.
    pub to_date: Vec<f64>,
    pub goal: f64,
    /// What the month before had made after the same number of days, and
    /// its name.
    pub previous_to_date: f64,
    pub previous_name: &'static str,
    pub channels: Vec<RevenueChannel>,
}

const LOCALE: NumberLocale = NumberLocale::EnUs;

const CHART_WIDTH: f64 = 100.0;

const CHART_HEIGHT: f64 = 40.0;

/// Room above the highest point, so the line and its end dot are never cut
/// by the frame.
const HEADROOM: f64 = 1.14;

const DRAWN: &str =
    "transition-transform duration-1000 ease-(--ease-out-strong) starting:-translate-x-full";

const DRAWN_CONTENT: &str =
    "transition-transform duration-1000 ease-(--ease-out-strong) starting:translate-x-full";

const FADED_IN: &str = "transition-opacity duration-300 starting:opacity-0";

/// The plot stops short of the right edge, so the dot of a full month is
/// not cut in half.
const PLOT: &str = "absolute inset-y-0 start-0 end-1.5";

const HATCH_STRENGTH: f64 = 70.0;

fn money_format_of(currency: Currency) -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Currency(currency),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    }
}

fn money_of(value: f64, currency: Currency) -> String {
    let options = money_format_of(currency);
    let format = NumberFormat::new(LOCALE, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn revenue_of(month: &RevenueMonth) -> f64 {
    let last = month.to_date.last();
    last.copied().unwrap_or(0.0)
}

fn top_of(month: &RevenueMonth) -> f64 {
    let revenue = revenue_of(month);
    let highest = month.goal.max(revenue).max(1.0);
    highest * HEADROOM
}

fn x_of(day: f64, days_in_month: usize) -> f64 {
    let at_least_one = days_in_month.max(1);
    let days = at_least_one as f64;
    let share = day / days;
    share * CHART_WIDTH
}

fn y_of(value: f64, top: f64) -> f64 {
    let share = value / top;
    let rise = share * CHART_HEIGHT;
    CHART_HEIGHT - rise
}

fn points_of(month: &RevenueMonth) -> Vec<String> {
    let top = top_of(month);
    let mut points = Vec::new();
    for (index, value) in month.to_date.iter().enumerate() {
        let day_number = index + 1;
        let day = day_number as f64;
        let x = x_of(day, month.days_in_month);
        let y = y_of(*value, top);
        let point = format!("{x:.2} {y:.2}");
        points.push(point);
    }
    points
}

fn line_path_of(points: &[String]) -> String {
    let start = format!("M0 {CHART_HEIGHT}");
    if points.is_empty() {
        return start;
    }
    let segments = points.join(" L");
    format!("{start} L{segments}")
}

fn area_path_of(month: &RevenueMonth, line_path: &str) -> String {
    let days_so_far = month.to_date.len() as f64;
    let last_x = x_of(days_so_far, month.days_in_month);
    format!("{line_path} L{last_x:.2} {CHART_HEIGHT} Z")
}

fn percent_of(value: f64, whole: f64) -> f64 {
    if whole <= 0.0 {
        return 0.0;
    }
    let share = value / whole;
    let percent = share * 100.0;
    percent.round()
}

fn is_closed(month: &RevenueMonth) -> bool {
    month.to_date.len() >= month.days_in_month
}

fn caption_of(month: &RevenueMonth) -> String {
    if is_closed(month) {
        return format!("{}, closed", month.name);
    }
    let days_so_far = month.to_date.len();
    format!(
        "{} to date, day {days_so_far} of {}",
        month.name, month.days_in_month
    )
}

fn moment_of(month: &RevenueMonth) -> String {
    if is_closed(month) {
        return "at the close".to_string();
    }
    let days_so_far = month.to_date.len();
    format!("after {days_so_far} days")
}

/// The comparison and the moment it is taken at stay apart, so a narrow
/// card puts the moment on a second line.
#[derive(Clone, Debug, Default, PartialEq)]
struct Trend {
    is_behind: bool,
    comparison: String,
    moment: String,
}

fn trend_of(month: &RevenueMonth) -> Trend {
    let revenue = revenue_of(month);
    let previous = month.previous_to_date;
    if previous <= 0.0 {
        let comparison = format!("Nothing to compare in {}", month.previous_name);
        return Trend {
            is_behind: false,
            comparison,
            moment: String::new(),
        };
    }
    let difference = revenue - previous;
    let gap = difference.abs();
    let percent = percent_of(gap, previous);
    let moment = moment_of(month);
    if difference < 0.0 {
        let comparison = format!("{percent}% behind {}", month.previous_name);
        return Trend {
            is_behind: true,
            comparison,
            moment,
        };
    }
    let comparison = format!("{percent}% ahead of {}", month.previous_name);
    Trend {
        is_behind: false,
        comparison,
        moment,
    }
}

fn sentence_of(trend: &Trend) -> String {
    if trend.moment.is_empty() {
        return trend.comparison.clone();
    }
    format!("{} {}", trend.comparison, trend.moment)
}

/// The filled part of a bar slides in from the left, so its round end
/// keeps its shape.
fn fill_shift_of(percent: f64) -> String {
    let filled = percent.min(100.0);
    let hidden = 100.0 - filled;
    format!("transform:translateX(-{hidden}%)")
}

fn drawn_if(is_redrawn: bool, classes: &'static str) -> Option<&'static str> {
    if is_redrawn {
        return Some(classes);
    }
    None
}

fn drawn_class_of(is_redrawn: bool, base: &str, classes: &'static str) -> String {
    let drawn = drawn_if(is_redrawn, classes);
    let drawn = drawn.unwrap_or_default();
    cn(&[base, drawn])
}

/// The line of one month, against its goal. False on the first render: the
/// line is there. True after a change of month: it draws itself.
#[component]
fn MonthLine(month: RevenueMonth, label: String, is_redrawn: bool) -> Element {
    let top = top_of(&month);
    let revenue = revenue_of(&month);
    let points = points_of(&month);
    let line_path = line_path_of(&points);
    let area_path = area_path_of(&month, &line_path);
    let days_so_far = month.to_date.len() as f64;
    let end_x = x_of(days_so_far, month.days_in_month);
    let end_y = y_of(revenue, top);
    let goal_y = y_of(month.goal, top);
    let end_left = percent_of(end_x, CHART_WIDTH);
    let end_top = percent_of(end_y, CHART_HEIGHT);
    let goal_top = percent_of(goal_y, CHART_HEIGHT);
    let end_style = format!("left:{end_left}%;top:{end_top}%");
    let goal_style = format!("top:{goal_top}%");
    let days_in_month = month.days_in_month as f64;
    let half_month = days_in_month / 2.0;
    let middle_day = half_month.round();
    let view_box = format!("0 0 {CHART_WIDTH} {CHART_HEIGHT}");
    let drawn_class = drawn_class_of(is_redrawn, "absolute inset-0 overflow-hidden", DRAWN);
    let drawn_content_class = drawn_class_of(is_redrawn, "absolute inset-0", DRAWN_CONTENT);
    let goal_label_style = goal_style.clone();
    rsx! {
        div {
            div { class: "relative h-24 overflow-x-clip",
                div {
                    "aria-hidden": "true",
                    style: goal_style,
                    class: "bg-foreground/15 absolute inset-x-0 h-px",
                }
                span {
                    "aria-hidden": "true",
                    style: goal_label_style,
                    class: "text-muted-foreground absolute start-0 -translate-y-full pb-0.5 text-xs",
                    "Goal"
                }
                for shown_id in [month.id] {
                    div { key: "{shown_id}", class: drawn_class.clone(),
                        div { class: drawn_content_class.clone(),
                            div { class: PLOT,
                                svg {
                                    role: "img",
                                    "aria-label": label.clone(),
                                    "viewBox": view_box.clone(),
                                    "preserveAspectRatio": "none",
                                    class: "size-full",
                                    path {
                                        "d": area_path.clone(),
                                        class: "fill-primary/10",
                                    }
                                    path {
                                        "d": line_path.clone(),
                                        "fill": "none",
                                        "stroke-width": "1.75",
                                        "stroke-linejoin": "round",
                                        "stroke-linecap": "round",
                                        "vector-effect": "non-scaling-stroke",
                                        class: "stroke-primary",
                                    }
                                }
                                span {
                                    "aria-hidden": "true",
                                    style: end_style.clone(),
                                    class: "bg-primary ring-card absolute size-2 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2",
                                }
                            }
                        }
                    }
                }
            }
            div {
                "aria-hidden": "true",
                class: "text-muted-foreground mt-1.5 flex justify-between text-xs tabular-nums",
                span { "1" }
                span { "{middle_day}" }
                span { "{month.days_in_month}" }
            }
        }
    }
}

fn channel_total_of(channels: &[RevenueChannel]) -> f64 {
    let mut total = 0.0;
    for channel in channels {
        total += channel.amount;
    }
    total
}

fn segment_style_of(channel: &RevenueChannel) -> String {
    let color = series_color_of(channel.series);
    let hatch = hatch_of(color, HATCH_STRENGTH);
    format!(
        "flex-grow:{};background-color:color-mix(in oklab, {color} 16%, transparent);background-image:{hatch}",
        channel.amount
    )
}

#[component]
fn ChannelBar(channels: Vec<RevenueChannel>) -> Element {
    let total = channel_total_of(&channels);
    rsx! {
        div { class: "flex flex-col gap-2",
            div {
                "aria-hidden": "true",
                class: "flex h-2.5 gap-0.5 overflow-hidden rounded-full",
                for channel in channels.iter() {
                    span {
                        key: "{channel.id}",
                        style: segment_style_of(channel),
                        class: "basis-0",
                    }
                }
            }
            ul { class: "flex flex-wrap gap-x-4 gap-y-1",
                for channel in channels.iter() {
                    LegendRow {
                        key: "{channel.id}",
                        channel: channel.clone(),
                        total,
                    }
                }
            }
        }
    }
}

#[component]
fn LegendRow(channel: RevenueChannel, total: f64) -> Element {
    let color = series_color_of(channel.series);
    let dot_style = format!("background-color:{color}");
    let percent = percent_of(channel.amount, total);
    rsx! {
        li { class: "flex items-center gap-1.5 text-xs",
            span {
                "aria-hidden": "true",
                style: dot_style,
                class: "size-2 rounded-full",
            }
            "{channel.name}"
            span { class: "text-muted-foreground tabular-nums", "{percent}%" }
        }
    }
}

#[component]
fn TrendMark(is_behind: bool) -> Element {
    if is_behind {
        return rsx! {
            TrendingDownIcon { class: "text-warning-foreground size-4 shrink-0" }
        };
    }
    rsx! {
        TrendingUpIcon { class: "text-success-foreground size-4 shrink-0" }
    }
}

fn month_of(months: &[RevenueMonth], month_id: &str) -> Option<RevenueMonth> {
    let found = months.iter().find(|candidate| candidate.id == month_id);
    found.cloned()
}

/// A month's revenue to date: the total, how it compares with the month
/// before, its line against the goal and the channels it came from. A
/// switch picks the month; the line draws itself after a change.
#[component]
fn RevenueCard(
    months: Vec<RevenueMonth>,
    #[props(into)] month_id: String,
    on_month_change: EventHandler<String>,
    currency: Option<Currency>,
    /// Says the figures are made up. Leave it out for real figures.
    #[props(into)]
    note: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let title_id = use_id();
    let first_month_id = use_hook(|| month_id.clone());
    // Once the month changed, every later month draws itself: the latch
    // follows the render, as React's state set during render does.
    let mut has_switched = use_hook(|| CopyValue::new(false));
    let has_other_month = month_id != first_month_id;
    let was_switched = *has_switched.peek();
    let is_redrawn = was_switched || has_other_month;
    if is_redrawn {
        has_switched.set(true);
    }
    let Some(month) = month_of(&months, &month_id) else {
        return rsx! {};
    };
    let currency = currency.unwrap_or(Currency::Usd);
    let money_format = money_format_of(currency);
    let revenue = revenue_of(&month);
    let goal_percent = percent_of(revenue, month.goal);
    let goal_style = fill_shift_of(goal_percent);
    let trend = trend_of(&month);
    let has_moment = !trend.moment.is_empty();
    let caption = caption_of(&month);
    let revenue_text = money_of(revenue, currency);
    let goal_text = money_of(month.goal, currency);
    let chart_label = format!("{caption}: {revenue_text}");
    let segments: Vec<Segment> = months
        .iter()
        .map(|candidate| Segment::new(candidate.id, candidate.short_name))
        .collect();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["@container w-full gap-4 p-5", &caller_classes]);
    let faded = drawn_if(is_redrawn, FADED_IN);
    let labelled_by = title_id.clone();
    let line_month = month.clone();
    rsx! {
        Card { role: "group", aria_labelledby: labelled_by, class: classes,
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-2",
                div { class: "flex min-w-0 items-baseline gap-2",
                    h3 { id: title_id, class: "text-sm font-medium", "Revenue" }
                    if let Some(text) = note {
                        SampleNote { text, class: "truncate" }
                    }
                }
                Segments {
                    value: month.id,
                    segments,
                    on_value_change: on_month_change,
                    label: "Month",
                    class: "@max-2xs:w-full",
                }
            }
            div { class: "flex flex-col gap-1",
                MotionNumber {
                    value: revenue,
                    locale: LOCALE,
                    format: money_format,
                    class: "text-[28px] leading-8 font-semibold",
                }
                p { class: "text-muted-foreground truncate text-xs tabular-nums",
                    "{caption}"
                }
                p { class: "flex min-w-0 items-center gap-1.5 text-[13px]",
                    TrendMark { is_behind: trend.is_behind }
                    span { class: "flex min-w-0 flex-wrap items-baseline gap-x-1",
                        WordRoll { text: trend.comparison }
                        if has_moment {
                            WordRoll {
                                text: trend.moment,
                                class: "@max-3xs:basis-full",
                            }
                        }
                    }
                }
            }
            MonthLine { month: line_month, label: chart_label, is_redrawn }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-xs tabular-nums",
                    MotionNumber { value: goal_percent, locale: LOCALE, suffix: "%" }
                    span { class: "text-muted-foreground", " of the {goal_text} goal" }
                }
                div {
                    "aria-hidden": "true",
                    class: "bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full",
                    div {
                        style: goal_style,
                        class: "bg-primary h-full rounded-full transition-transform duration-500 ease-(--ease-out-strong)",
                    }
                }
            }
            for shown_id in [month.id] {
                div { key: "{shown_id}", class: faded,
                    ChannelBar { channels: month.channels.clone() }
                }
            }
        }
    }
}

fn running_total_of(amounts: &[f64]) -> Vec<f64> {
    let mut totals = Vec::new();
    let mut total = 0.0;
    for amount in amounts {
        total += amount;
        totals.push(total);
    }
    totals
}

const SEPTEMBER_DAYS: [f64; 30] = [
    4200.0, 4600.0, 4400.0, 3500.0, 1000.0, 600.0, 3900.0, 4800.0, 4500.0, 4700.0, 3600.0, 1100.0,
    700.0, 4400.0, 5000.0, 4600.0, 4800.0, 3700.0, 900.0, 800.0, 4500.0, 5100.0, 4700.0, 4900.0,
    3900.0, 1200.0, 700.0, 4600.0, 5200.0, 4800.0,
];

const OCTOBER_DAYS: [f64; 31] = [
    4400.0, 3900.0, 1100.0, 700.0, 4800.0, 5300.0, 4500.0, 5000.0, 3700.0, 1300.0, 900.0, 4600.0,
    5400.0, 4900.0, 5200.0, 4100.0, 1000.0, 800.0, 5100.0, 5600.0, 4700.0, 5300.0, 3800.0, 1200.0,
    900.0, 4900.0, 5500.0, 5000.0, 5400.0, 4200.0, 1400.0,
];

const NOVEMBER_DAYS: [f64; 12] = [
    900.0, 4600.0, 5200.0, 4800.0, 5600.0, 4300.0, 1200.0, 800.0, 5100.0, 5900.0, 4700.0, 5150.0,
];

fn channels_of(direct: f64, partners: f64, marketplace: f64) -> Vec<RevenueChannel> {
    vec![
        RevenueChannel {
            id: "direct",
            name: "Direct",
            amount: direct,
            series: SeriesSlot::One,
        },
        RevenueChannel {
            id: "partners",
            name: "Partners",
            amount: partners,
            series: SeriesSlot::Two,
        },
        RevenueChannel {
            id: "marketplace",
            name: "Marketplace",
            amount: marketplace,
            series: SeriesSlot::Three,
        },
    ]
}

fn months() -> Vec<RevenueMonth> {
    vec![
        RevenueMonth {
            id: "september",
            name: "September",
            short_name: "Sep",
            days_in_month: 30,
            to_date: running_total_of(&SEPTEMBER_DAYS),
            goal: 100000.0,
            previous_to_date: 108900.0,
            previous_name: "August",
            channels: channels_of(47400.0, 33700.0, 24300.0),
        },
        RevenueMonth {
            id: "october",
            name: "October",
            short_name: "Oct",
            days_in_month: 31,
            to_date: running_total_of(&OCTOBER_DAYS),
            goal: 120000.0,
            previous_to_date: 105400.0,
            previous_name: "September",
            channels: channels_of(49300.0, 37800.0, 27500.0),
        },
        RevenueMonth {
            id: "november",
            name: "November",
            short_name: "Nov",
            days_in_month: 30,
            to_date: running_total_of(&NOVEMBER_DAYS),
            goal: 125000.0,
            previous_to_date: 40200.0,
            previous_name: "October",
            channels: channels_of(21700.0, 14450.0, 12100.0),
        },
    ]
}

const CURRENT_MONTH_ID: &str = "november";

fn announcement_of(month_id: &str) -> String {
    let all = months();
    let Some(month) = month_of(&all, month_id) else {
        return String::new();
    };
    let revenue = revenue_of(&month);
    let revenue_text = money_of(revenue, Currency::Usd);
    let caption = caption_of(&month);
    let trend = trend_of(&month);
    let sentence = sentence_of(&trend);
    format!("{caption}: {revenue_text}, {sentence}")
}

/// A revenue card: the month's total rolls to its new figure, the
/// comparison with the month before rolls its words, and the line draws
/// itself against the goal. The demonstration walks back through the
/// months.
#[component]
pub fn Card03() -> Element {
    let mut month_id = use_signal(|| CURRENT_MONTH_ID.to_string());
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(2400.0, move || month_id.set("october".to_string())),
            AutoplayStep::new(2800.0, move || month_id.set("september".to_string())),
            AutoplayStep::new(2800.0, move || month_id.set(CURRENT_MONTH_ID.to_string())),
        ],
        AutoplayOptions::new().loop_after(600.0),
    );
    let current = month_id();
    let announcement = announcement_of(&current);
    let is_autoplaying = demo.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    rsx! {
        div {
            class: "min-h-[24rem] w-full max-w-[24rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            RevenueCard {
                months: months(),
                month_id: current,
                on_month_change: move |next: String| month_id.set(next),
                note: "Illustrative",
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
