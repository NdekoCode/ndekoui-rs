use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{
    Bounds, ClickEvent, ContentMask, KeyDownEvent, PathBuilder, Pixels, Point, Role, canvas, fill,
    point, size,
};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CalendarIcon, CircleCheckIcon, MapPinIcon, WalletIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_entrance, use_layout_slide, use_moving_value, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, key_delay_of, prefixes_of, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{fade_presence, row_presence_of, spring_of};
use crate::components::lib::words::noun_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::use_autosize::use_autosize;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const MAX_HEIGHT: f64 = 160.0;

fn field_text_look() -> Look {
    Look::new()
        .border_1()
        .border_color(transparent_black())
        .px_2p5()
        .py_2()
        .text_base()
        .line_height(rems(1.5))
        .md(|look| look.text_size(px(13.0)))
}

fn field_look() -> Look {
    Look::new()
        .relative()
        .block()
        .w_full()
        .bg(transparent_black())
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
}

fn field_ring_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .relative()
        .rounded(theme().radius_md)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.ring_color(theme().foreground.opacity(0.15))
                .bg(theme().foreground.opacity(0.04))
        })
}

fn chip_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .flex()
        .h_6()
        .items_center()
        .gap_1()
        .rounded_full()
        .pl_2()
        .pr_0p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const PLACEHOLDER: &str = "orders over 500 from last week to Canada";

fn row_grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[
            Track::Rem(3.0),
            Track::Fr(1.0),
            Track::Rem(4.75),
            Track::Rem(3.5),
        ])
        .items_center()
        .gap_1p5()
        .px_2()
        .at_container(px(576.0), |look| {
            look.gap_2().grid_columns(&[
                Track::Rem(3.5),
                Track::Fr(1.0),
                Track::Rem(6.5),
                Track::Rem(3.5),
                Track::Rem(5.0),
                Track::Rem(4.5),
            ])
        })
}

fn filter_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const START_QUERY: &str = "orders over 500 from last week to Canada";

const EXAMPLES: [&str; 3] = [
    "paid orders under 300",
    "refunded this month",
    "orders to Japan this week",
];

const TODAY: &str = "2026-03-18";

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const CHIP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OrderStatus {
    Paid,
    Pending,
    Shipped,
    Refunded,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Order {
    id: &'static str,
    customer: &'static str,
    country: &'static str,
    placed_on: &'static str,
    amount: f64,
    status: OrderStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PeriodKind {
    Today,
    Yesterday,
    ThisWeek,
    LastWeek,
    Last7Days,
    ThisMonth,
    LastMonth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WeekReading {
    Calendar,
    Rolling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DayRange {
    from: &'static str,
    to: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct Phrase {
    start: usize,
    end: usize,
    text: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum FilterDetail {
    Amount { is_over: bool, value: f64 },
    Period(PeriodKind),
    Country(&'static str),
    Status(OrderStatus),
}

#[derive(Clone, Debug, PartialEq)]
struct ParsedFilter {
    detail: FilterDetail,
    key: String,
    phrase: Phrase,
}

#[derive(Clone, Copy)]
enum Found {
    Fixed(FilterDetail),
    Amount { is_over: bool },
}

struct Matcher {
    leads: &'static [&'static str],
    phrases: &'static [&'static [&'static str]],
    found: Found,
}

const NO_LEADS: &[&str] = &[];

const COUNTRY_LEADS: &[&str] = &["to", "in", "from"];

const fn period_matcher(
    period: PeriodKind,
    phrases: &'static [&'static [&'static str]],
) -> Matcher {
    Matcher {
        leads: NO_LEADS,
        phrases,
        found: Found::Fixed(FilterDetail::Period(period)),
    }
}

const fn country_matcher(
    country: &'static str,
    phrases: &'static [&'static [&'static str]],
) -> Matcher {
    Matcher {
        leads: COUNTRY_LEADS,
        phrases,
        found: Found::Fixed(FilterDetail::Country(country)),
    }
}

const fn status_matcher(
    status: OrderStatus,
    phrases: &'static [&'static [&'static str]],
) -> Matcher {
    Matcher {
        leads: NO_LEADS,
        phrases,
        found: Found::Fixed(FilterDetail::Status(status)),
    }
}

const MATCHERS: [Matcher; 20] = [
    Matcher {
        leads: NO_LEADS,
        phrases: &[
            &["over"],
            &["above"],
            &["more than"],
            &["greater than"],
            &["at least"],
        ],
        found: Found::Amount { is_over: true },
    },
    Matcher {
        leads: NO_LEADS,
        phrases: &[&["under"], &["below"], &["less than"], &["at most"]],
        found: Found::Amount { is_over: false },
    },
    period_matcher(
        PeriodKind::Last7Days,
        &[
            &["last", "7", "days"],
            &["last", "seven", "days"],
            &["past", "7", "days"],
            &["past", "seven", "days"],
        ],
    ),
    period_matcher(PeriodKind::LastWeek, &[&["last", "week"]]),
    period_matcher(PeriodKind::ThisWeek, &[&["this", "week"]]),
    period_matcher(PeriodKind::Today, &[&["today"]]),
    period_matcher(PeriodKind::Yesterday, &[&["yesterday"]]),
    period_matcher(PeriodKind::ThisMonth, &[&["this", "month"]]),
    period_matcher(PeriodKind::LastMonth, &[&["last", "month"]]),
    country_matcher("Canada", &[&["canada"]]),
    country_matcher("Germany", &[&["germany"]]),
    country_matcher("France", &[&["france"]]),
    country_matcher("Japan", &[&["japan"]]),
    country_matcher("Brazil", &[&["brazil"]]),
    country_matcher(
        "United States",
        &[
            &["the", "us"],
            &["the", "usa"],
            &["usa"],
            &["united states"],
        ],
    ),
    status_matcher(OrderStatus::Paid, &[&["paid"]]),
    status_matcher(OrderStatus::Pending, &[&["unpaid"], &["pending"]]),
    status_matcher(OrderStatus::Shipped, &[&["shipped"]]),
    status_matcher(
        OrderStatus::Refunded,
        &[&["refunded"], &["refunds"], &["refund"]],
    ),
    status_matcher(OrderStatus::Cancelled, &[&["cancelled"], &["canceled"]]),
];

const ORDERS: [Order; 10] = [
    Order {
        id: "#1042",
        customer: "Northwind Cafe",
        country: "Canada",
        placed_on: "2026-03-10",
        amount: 640.0,
        status: OrderStatus::Paid,
    },
    Order {
        id: "#1043",
        customer: "Halvorsen Tools",
        country: "Germany",
        placed_on: "2026-03-11",
        amount: 220.0,
        status: OrderStatus::Paid,
    },
    Order {
        id: "#1044",
        customer: "Maple and Rye",
        country: "Canada",
        placed_on: "2026-03-13",
        amount: 890.0,
        status: OrderStatus::Shipped,
    },
    Order {
        id: "#1045",
        customer: "Sora Studio",
        country: "Japan",
        placed_on: "2026-03-14",
        amount: 1240.0,
        status: OrderStatus::Pending,
    },
    Order {
        id: "#1046",
        customer: "Bluefin Market",
        country: "Canada",
        placed_on: "2026-03-16",
        amount: 515.0,
        status: OrderStatus::Paid,
    },
    Order {
        id: "#1047",
        customer: "Atelier Brun",
        country: "France",
        placed_on: "2026-03-16",
        amount: 95.0,
        status: OrderStatus::Refunded,
    },
    Order {
        id: "#1048",
        customer: "Cedar Lane Books",
        country: "Canada",
        placed_on: "2026-03-04",
        amount: 730.0,
        status: OrderStatus::Paid,
    },
    Order {
        id: "#1049",
        customer: "Pampa Coffee",
        country: "Brazil",
        placed_on: "2026-03-17",
        amount: 310.0,
        status: OrderStatus::Shipped,
    },
    Order {
        id: "#1050",
        customer: "Lakeside Outfitters",
        country: "Canada",
        placed_on: "2026-03-17",
        amount: 460.0,
        status: OrderStatus::Pending,
    },
    Order {
        id: "#1051",
        customer: "Kestrel Labs",
        country: "United States",
        placed_on: "2026-03-12",
        amount: 1980.0,
        status: OrderStatus::Paid,
    },
];

fn is_space(character: char) -> bool {
    let is_byte_order_mark = character == '\u{feff}';
    let is_next_line = character == '\u{85}';
    let is_white = character.is_whitespace() && !is_next_line;
    is_white || is_byte_order_mark
}

fn is_word_byte(byte: u8) -> bool {
    let is_underscore = byte == b'_';
    byte.is_ascii_alphanumeric() || is_underscore
}

fn is_digit_or_comma(byte: u8) -> bool {
    let is_comma = byte == b',';
    byte.is_ascii_digit() || is_comma
}

fn is_boundary(bytes: &[u8], index: usize) -> bool {
    let before_index = index.checked_sub(1);
    let before = before_index.and_then(|at| bytes.get(at));
    let after = bytes.get(index);
    let is_word_before = before.is_some_and(|byte| is_word_byte(*byte));
    let is_word_after = after.is_some_and(|byte| is_word_byte(*byte));
    is_word_before != is_word_after
}

fn spaces_end_of(text: &str, index: usize) -> Option<usize> {
    let rest = text.get(index..)?;
    let mut end = index;
    for character in rest.chars() {
        if !is_space(character) {
            break;
        }
        end += character.len_utf8();
    }
    let has_spaces = end > index;
    has_spaces.then_some(end)
}

fn word_end_of(lowered: &str, index: usize, word: &str) -> Option<usize> {
    let rest = lowered.get(index..)?;
    let is_there = rest.starts_with(word);
    let end = index + word.len();
    is_there.then_some(end)
}

fn words_end_of(text: &str, lowered: &str, index: usize, words: &[&str]) -> Option<usize> {
    let mut end = index;
    for (position, word) in words.iter().enumerate() {
        if position > 0 {
            end = spaces_end_of(text, end)?;
        }
        end = word_end_of(lowered, end, word)?;
    }
    Some(end)
}

fn amount_of(digits: &str, has_thousands: bool) -> f64 {
    let plain = digits.replace(',', "");
    let parsed = plain.parse::<f64>();
    let value = parsed.unwrap_or(0.0);
    if has_thousands {
        return value * 1000.0;
    }
    value
}

fn amount_end_of(text: &str, lowered: &str, index: usize) -> Option<(usize, f64)> {
    let bytes = lowered.as_bytes();
    let spaced = spaces_end_of(text, index)?;
    let has_dollar = bytes.get(spaced) == Some(&b'$');
    let digits_start = spaced + usize::from(has_dollar);
    let first = bytes.get(digits_start)?;
    if !first.is_ascii_digit() {
        return None;
    }
    let tail = &bytes[digits_start..];
    let run = tail
        .iter()
        .take_while(|byte| is_digit_or_comma(**byte))
        .count();
    let mut end = digits_start + run;
    while end > digits_start {
        let digits = &lowered[digits_start..end];
        let has_k = bytes.get(end) == Some(&b'k');
        let k_end = end + 1;
        let fits_k = has_k && is_boundary(bytes, k_end);
        if fits_k {
            let value = amount_of(digits, true);
            return Some((k_end, value));
        }
        if is_boundary(bytes, end) {
            let value = amount_of(digits, false);
            return Some((end, value));
        }
        end -= 1;
    }
    None
}

fn tail_of(found: Found, text: &str, lowered: &str, end: usize) -> Option<(usize, FilterDetail)> {
    match found {
        Found::Fixed(detail) => {
            let bytes = lowered.as_bytes();
            let is_whole = is_boundary(bytes, end);
            is_whole.then_some((end, detail))
        }
        Found::Amount { is_over } => {
            let (amount_end, value) = amount_end_of(text, lowered, end)?;
            let detail = FilterDetail::Amount { is_over, value };
            Some((amount_end, detail))
        }
    }
}

fn phrase_match_of(
    matcher: &Matcher,
    text: &str,
    lowered: &str,
    index: usize,
) -> Option<(usize, FilterDetail)> {
    for words in matcher.phrases {
        let Some(end) = words_end_of(text, lowered, index, words) else {
            continue;
        };
        let found = tail_of(matcher.found, text, lowered, end);
        if found.is_some() {
            return found;
        }
    }
    None
}

fn lead_end_of(text: &str, lowered: &str, index: usize, lead: &str) -> Option<usize> {
    let word_end = word_end_of(lowered, index, lead)?;
    spaces_end_of(text, word_end)
}

fn match_at(
    matcher: &Matcher,
    text: &str,
    lowered: &str,
    start: usize,
) -> Option<(usize, FilterDetail)> {
    let bytes = lowered.as_bytes();
    if !is_boundary(bytes, start) {
        return None;
    }
    for lead in matcher.leads {
        let Some(led) = lead_end_of(text, lowered, start, lead) else {
            continue;
        };
        let found = phrase_match_of(matcher, text, lowered, led);
        if found.is_some() {
            return found;
        }
    }
    phrase_match_of(matcher, text, lowered, start)
}

fn first_match_from(
    matcher: &Matcher,
    text: &str,
    lowered: &str,
    from: usize,
) -> Option<(usize, usize, FilterDetail)> {
    let rest = text.get(from..)?;
    for (offset, _) in rest.char_indices() {
        let start = from + offset;
        let Some((end, detail)) = match_at(matcher, text, lowered, start) else {
            continue;
        };
        return Some((start, end, detail));
    }
    None
}

fn matches_of(matcher: &Matcher, text: &str, lowered: &str) -> Vec<(usize, usize, FilterDetail)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some((start, end, detail)) = first_match_from(matcher, text, lowered, from) {
        found.push((start, end, detail));
        from = end;
    }
    found
}

fn overlaps_any(phrase: &Phrase, taken: &[ParsedFilter]) -> bool {
    taken.iter().any(|filter| {
        let starts_before_end = phrase.start < filter.phrase.end;
        let ends_after_start = phrase.end > filter.phrase.start;
        starts_before_end && ends_after_start
    })
}

const fn kind_name_of(detail: FilterDetail) -> &'static str {
    match detail {
        FilterDetail::Amount { .. } => "amount",
        FilterDetail::Period(_) => "period",
        FilterDetail::Country(_) => "country",
        FilterDetail::Status(_) => "status",
    }
}

fn parse_filters(text: &str) -> Vec<ParsedFilter> {
    let lowered = text.to_ascii_lowercase();
    let mut found: Vec<ParsedFilter> = Vec::new();
    for matcher in &MATCHERS {
        for (start, end, detail) in matches_of(matcher, text, &lowered) {
            let phrase_text = text[start..end].to_string();
            let phrase = Phrase {
                start,
                end,
                text: phrase_text,
            };
            if overlaps_any(&phrase, &found) {
                continue;
            }
            let normalized = phrase.text.to_lowercase();
            let key = format!("{}:{normalized}", kind_name_of(detail));
            found.push(ParsedFilter {
                detail,
                key,
                phrase,
            });
        }
    }
    found.sort_by_key(|filter| filter.phrase.start);
    found
}

const fn period_range_of(period: PeriodKind) -> Option<DayRange> {
    match period {
        PeriodKind::Today => Some(DayRange {
            from: "2026-03-18",
            to: "2026-03-18",
        }),
        PeriodKind::Yesterday => Some(DayRange {
            from: "2026-03-17",
            to: "2026-03-17",
        }),
        PeriodKind::ThisWeek => Some(DayRange {
            from: "2026-03-16",
            to: "2026-03-22",
        }),
        PeriodKind::Last7Days => Some(DayRange {
            from: "2026-03-12",
            to: TODAY,
        }),
        PeriodKind::ThisMonth => Some(DayRange {
            from: "2026-03-01",
            to: "2026-03-31",
        }),
        PeriodKind::LastMonth => Some(DayRange {
            from: "2026-02-01",
            to: "2026-02-28",
        }),
        PeriodKind::LastWeek => None,
    }
}

const fn week_range_of(reading: WeekReading) -> DayRange {
    match reading {
        WeekReading::Calendar => DayRange {
            from: "2026-03-09",
            to: "2026-03-15",
        },
        WeekReading::Rolling => DayRange {
            from: "2026-03-12",
            to: TODAY,
        },
    }
}

const fn period_label_of(period: PeriodKind) -> &'static str {
    match period {
        PeriodKind::Today => "Today",
        PeriodKind::Yesterday => "Yesterday",
        PeriodKind::ThisWeek => "This week",
        PeriodKind::Last7Days => "Last 7 days",
        PeriodKind::ThisMonth => "March",
        PeriodKind::LastMonth => "February",
        PeriodKind::LastWeek => "Last week?",
    }
}

const fn week_label_of(reading: WeekReading) -> &'static str {
    match reading {
        WeekReading::Calendar => "Mar 9 to 15",
        WeekReading::Rolling => "Last 7 days",
    }
}

const fn status_label_of(status: OrderStatus) -> &'static str {
    match status {
        OrderStatus::Paid => "Paid",
        OrderStatus::Pending => "Pending",
        OrderStatus::Shipped => "Shipped",
        OrderStatus::Refunded => "Refunded",
        OrderStatus::Cancelled => "Cancelled",
    }
}

const fn status_badge_of(status: OrderStatus) -> BadgeVariant {
    match status {
        OrderStatus::Paid => BadgeVariant::Success,
        OrderStatus::Pending => BadgeVariant::Warning,
        OrderStatus::Shipped => BadgeVariant::Info,
        OrderStatus::Refunded => BadgeVariant::Secondary,
        OrderStatus::Cancelled => BadgeVariant::Destructive,
    }
}

fn money_of(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn day_label_of(iso_day: &str) -> String {
    let mut parts = iso_day.split('-');
    let _year = parts.next();
    let month = parts.next().unwrap_or_default();
    let day = parts.next().unwrap_or_default();
    let month_number = month.parse::<usize>().unwrap_or(0);
    let month_index = month_number.wrapping_sub(1);
    let month = MONTHS.get(month_index);
    let month_name = month.copied().unwrap_or_default();
    let day_number = day.parse::<u32>().unwrap_or(0);
    format!("{month_name} {day_number}")
}

fn is_ambiguous(filter: &ParsedFilter) -> bool {
    filter.detail == FilterDetail::Period(PeriodKind::LastWeek)
}

fn is_asking_of(filter: &ParsedFilter, reading: Option<WeekReading>) -> bool {
    let is_unanswered = reading.is_none();
    is_ambiguous(filter) && is_unanswered
}

fn range_of(filter: &ParsedFilter, reading: Option<WeekReading>) -> Option<DayRange> {
    let FilterDetail::Period(period) = filter.detail else {
        return None;
    };
    if period == PeriodKind::LastWeek {
        let read = reading?;
        return Some(week_range_of(read));
    }
    period_range_of(period)
}

fn label_of_filter(filter: &ParsedFilter, reading: Option<WeekReading>) -> String {
    match filter.detail {
        FilterDetail::Amount { is_over, value } => {
            let amount = money_of(value);
            if is_over {
                return format!("Over {amount}");
            }
            format!("Under {amount}")
        }
        FilterDetail::Country(country) => country.to_string(),
        FilterDetail::Status(status) => status_label_of(status).to_string(),
        FilterDetail::Period(PeriodKind::LastWeek) => {
            let Some(read) = reading else {
                return period_label_of(PeriodKind::LastWeek).to_string();
            };
            week_label_of(read).to_string()
        }
        FilterDetail::Period(period) => period_label_of(period).to_string(),
    }
}

fn is_in_range(order: &Order, range: DayRange) -> bool {
    let is_after_start = order.placed_on >= range.from;
    let is_before_end = order.placed_on <= range.to;
    is_after_start && is_before_end
}

fn keeps_order(order: &Order, filter: &ParsedFilter, reading: Option<WeekReading>) -> bool {
    match filter.detail {
        FilterDetail::Amount { is_over, value } => {
            if is_over {
                return order.amount > value;
            }
            order.amount < value
        }
        FilterDetail::Country(country) => order.country == country,
        FilterDetail::Status(status) => order.status == status,
        FilterDetail::Period(_) => {
            let Some(range) = range_of(filter, reading) else {
                return true;
            };
            is_in_range(order, range)
        }
    }
}

fn live_of(filters: &[ParsedFilter], dismissed: &[String]) -> Vec<ParsedFilter> {
    let mut live = Vec::new();
    for filter in filters {
        let is_dismissed = dismissed.contains(&filter.key);
        if !is_dismissed {
            live.push(filter.clone());
        }
    }
    live
}

fn asking_of(live: &[ParsedFilter], reading: Option<WeekReading>) -> Option<ParsedFilter> {
    let found = live.iter().find(|filter| is_asking_of(filter, reading));
    found.cloned()
}

fn shown_orders_of(live: &[ParsedFilter], reading: Option<WeekReading>) -> Vec<Order> {
    let mut shown = Vec::new();
    for order in ORDERS {
        let is_kept = live
            .iter()
            .all(|filter| keeps_order(&order, filter, reading));
        if is_kept {
            shown.push(order);
        }
    }
    shown
}

fn labels_of(live: &[ParsedFilter], reading: Option<WeekReading>) -> Vec<String> {
    let mut labels = Vec::new();
    for filter in live {
        let label = label_of_filter(filter, reading);
        labels.push(label);
    }
    labels
}

fn keys_of(filters: &[ParsedFilter]) -> Vec<String> {
    let mut keys = Vec::new();
    for filter in filters {
        keys.push(filter.key.clone());
    }
    keys
}

fn announcement_of(
    shown_count: usize,
    total: usize,
    labels: &[String],
    asking: Option<&ParsedFilter>,
) -> String {
    let orders = noun_of(total, "order", None);
    let applied = labels.join(", ");
    let base = format!("{shown_count} of {total} {orders}");
    if let Some(asking) = asking {
        return format!(
            "{base}. “{}” needs an answer: calendar week or the last 7 days",
            asking.phrase.text
        );
    }
    if applied.is_empty() {
        return base;
    }
    format!("{base}: {applied}")
}

fn asking_phrase_of(asking: Option<&ParsedFilter>) -> Option<String> {
    let filter = asking?;
    let text = filter.phrase.text.clone();
    Some(text)
}

fn asking_line_of(phrase: &str) -> String {
    format!("“{phrase}” could mean two things. Calendar week or the last 7 days?")
}

fn no_match_line_of(labels: &[String]) -> String {
    let applied = labels.join(", ");
    format!("No orders match {applied}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PhraseLook {
    Linked,
    Asking,
    Struck,
}

impl PhraseLook {
    fn color(self) -> Hsla {
        match self {
            Self::Struck => theme().foreground.opacity(0.45),
            Self::Asking => theme().warning_foreground.opacity(0.8),
            Self::Linked => theme().primary_ink.opacity(0.45),
        }
    }

    /// How far under the middle of the letters the line is.
    fn drop(self) -> Pixels {
        match self {
            Self::Struck => px(0.5),
            Self::Asking | Self::Linked => px(8.5),
        }
    }
}

const PHRASE_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.4, 0.0, 0.2, 1.0));

const DOT_PX: f32 = 1.0;

const DOT_STEP_PX: f32 = 2.0;

fn paint_dots(line: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let count = (line.size.width / px(DOT_STEP_PX)).floor() as usize;
    for index in 0..count {
        let across = px(index as f32 * DOT_STEP_PX);
        let dot = Bounds {
            origin: point(line.left() + across, line.top()),
            size: size(px(DOT_PX), px(DOT_PX)),
        };
        window.paint_quad(fill(dot, color));
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PhrasePiece {
    range: Range<usize>,
    key: String,
    look: PhraseLook,
}

fn look_of(
    filter: &ParsedFilter,
    dismissed: &[String],
    reading: Option<WeekReading>,
) -> PhraseLook {
    let is_struck = dismissed.contains(&filter.key);
    if is_struck {
        return PhraseLook::Struck;
    }
    if is_asking_of(filter, reading) {
        return PhraseLook::Asking;
    }
    PhraseLook::Linked
}

fn pieces_of_text(
    filters: &[ParsedFilter],
    dismissed: &[String],
    reading: Option<WeekReading>,
) -> Vec<PhrasePiece> {
    let pieces = filters.iter().map(|filter| PhrasePiece {
        range: filter.phrase.start..filter.phrase.end,
        key: filter.key.clone(),
        look: look_of(filter, dismissed, reading),
    });
    pieces.collect()
}

fn chip_tone_of(is_asking: bool) -> Look {
    if is_asking {
        return Look::new()
            .bg(theme().warning.opacity(0.1))
            .text_color(theme().warning_foreground)
            .ring_color(theme().warning.opacity(0.3));
    }
    Look::new()
        .bg(theme().card)
        .text_color(theme().foreground)
        .ring_color(theme().foreground.opacity(0.15))
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

const THREAD_DRAW: Transition = Transition::tween(0.45, EASE_OUT);

const THREAD_LEAVE: Transition = Transition::tween(0.12, EASE_OUT);

const THREAD_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const THREAD_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

fn thread_color_of(is_asking: bool) -> Hsla {
    if is_asking {
        return theme().warning;
    }
    theme().foreground.opacity(0.3)
}

fn thread_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let mut transition = THREAD_DRAW;
    if should_reduce_motion {
        transition = Transition::Instant;
    }
    PresenceMotion {
        initial: THREAD_HIDDEN,
        animate: THREAD_SHOWN,
        exit: THREAD_HIDDEN,
        transition,
        delay: 0.0,
        exit_transition: THREAD_LEAVE,
        exit_delay: 0.0,
    }
}

fn chip_name_of(key: &str) -> String {
    format!("chip={key}")
}

fn chip_motion() -> PresenceMotion {
    let fade = fade_presence();
    PresenceMotion {
        initial: CHIP_HIDDEN,
        animate: CHIP_SHOWN,
        exit: CHIP_HIDDEN,
        transition: fade.transition,
        delay: 0.0,
        exit_transition: fade.transition,
        exit_delay: 0.0,
    }
}

fn count_number_of(count: usize) -> f64 {
    count as f64
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PressKey {
    Week(WeekReading),
    Chip(String),
}

fn is_chip_pressed(pressed: Option<&PressKey>, key: &str) -> bool {
    let Some(PressKey::Chip(held)) = pressed else {
        return false;
    };
    held == key
}

fn is_week_pressed(pressed: Option<&PressKey>, reading: WeekReading) -> bool {
    let held = PressKey::Week(reading);
    pressed == Some(&held)
}

#[derive(Clone)]
struct FilterActions {
    owner: u64,
    type_text: Callback<String>,
    press: Callback<PressKey>,
    answer_week: Callback<WeekReading>,
    remove: Callback<String>,
    reset: Callback<String>,
}

#[derive(Clone, Copy, PartialEq)]
struct AskFilterHandle {
    actions: CopyValue<Option<FilterActions>>,
}

impl AskFilterHandle {
    fn act(&self, run: impl FnOnce(FilterActions)) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        run(actions);
    }

    fn release(&self, owner: u64) {
        let actions = self.actions;
        let Ok(mut current) = actions.try_write() else {
            return;
        };
        let is_own = current.as_ref().is_some_and(|held| held.owner == owner);
        if is_own {
            *current = None;
        }
    }
}

#[track_caller]
fn use_filter_handle(window: &mut Window, cx: &mut App) -> AskFilterHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    AskFilterHandle { actions }
}

static NEXT_FILTER: AtomicU64 = AtomicU64::new(0);

fn next_filter_number() -> u64 {
    NEXT_FILTER.fetch_add(1, Ordering::Relaxed)
}

fn kind_icon_of(detail: FilterDetail) -> AnyElement {
    let look = Look::new().size_3p5().flex_shrink_0().opacity(0.7);
    match detail {
        FilterDetail::Amount { .. } => WalletIcon::new().look(look).into_any_element(),
        FilterDetail::Period(_) => CalendarIcon::new().look(look).into_any_element(),
        FilterDetail::Country(_) => MapPinIcon::new().look(look).into_any_element(),
        FilterDetail::Status(_) => CircleCheckIcon::new().look(look).into_any_element(),
    }
}

struct FilterChip {
    key: Key,
    filter: ParsedFilter,
    reading: Option<WeekReading>,
    on_remove: EventHandler<String>,
    is_remove_pressed: bool,
}

component!(FilterChip);

impl FilterChip {
    #[track_caller]
    pub fn new(filter: ParsedFilter) -> Self {
        Self {
            key: Key::here(),
            filter,
            reading: None,
            on_remove: Callback::new(|_| {}),
            is_remove_pressed: false,
        }
    }

    pub fn reading(mut self, reading: WeekReading) -> Self {
        self.reading = Some(reading);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn is_remove_pressed(mut self, is_remove_pressed: bool) -> Self {
        self.is_remove_pressed = is_remove_pressed;
        self
    }
}

impl RenderOnce for FilterChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            filter,
            reading,
            on_remove,
            is_remove_pressed,
            ..
        } = self;

        let is_asking = is_asking_of(&filter, reading);
        let label = label_of_filter(&filter, reading);
        let looks = cn([chip_look(), chip_tone_of(is_asking)]);
        let remove_label = format!("Remove the filter {label}");
        let pressed_look = pressed_quiet_of(is_remove_pressed);
        let remove_look = cn([Look::new().size_5().rounded_full(), pressed_look]);
        let removed_key = filter.key.clone();
        div()
            .look(looks)
            .child(kind_icon_of(filter.detail))
            .child(WordRoll::new().text(label))
            .child(
                Button::new()
                    .look(remove_look)
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .on_click(move |_| on_remove.call(removed_key.clone()))
                    .child(XIcon::new().look(Look::new().size_3())),
            )
    }
}

struct ChipRow {
    key: Key,
    filter: ParsedFilter,
    presence: PresenceRow,
    slide: LayoutSlide,
    reading: Option<WeekReading>,
    is_remove_pressed: bool,
    on_remove: EventHandler<String>,
}

component!(ChipRow);

impl ChipRow {
    #[track_caller]
    pub fn new(filter: ParsedFilter, presence: PresenceRow, slide: LayoutSlide) -> Self {
        Self {
            key: Key::here(),
            filter,
            presence,
            slide,
            reading: None,
            is_remove_pressed: false,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn reading(mut self, reading: WeekReading) -> Self {
        self.reading = Some(reading);
        self
    }

    pub fn is_remove_pressed(mut self, is_remove_pressed: bool) -> Self {
        self.is_remove_pressed = is_remove_pressed;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ChipRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            filter,
            presence,
            slide,
            reading,
            is_remove_pressed,
            on_remove,
            ..
        } = self;

        let chip_place = page::name_place(chip_name_of(&filter.key));
        let chip_slide = slide.item(&filter.key);
        let presence = use_row_presence(window, cx, presence, chip_motion());
        div()
            .look(presence.look())
            .child(
                FilterChip::new(filter)
                    .when_some(reading, |parent, reading| parent.reading(reading))
                    .on_remove(move |event| on_remove.call(event))
                    .is_remove_pressed(is_remove_pressed),
            )
            .child(chip_place)
            .carried(presence)
            .carried(chip_slide)
    }
}

const THREAD_GAP: Pixels = px(2.0);

/// The part of the curve from its start to `share`.
fn curve_until(points: [Point<Pixels>; 4], share: f32) -> [Point<Pixels>; 4] {
    let between = |from: Point<Pixels>, to: Point<Pixels>| from + (to - from) * share;
    let [start, first, second, end] = points;
    let near = between(start, first);
    let middle = between(first, second);
    let far = between(second, end);
    let near_bend = between(near, middle);
    let far_bend = between(middle, far);
    [start, near, near_bend, between(near_bend, far_bend)]
}

fn paint_thread(
    phrase: Bounds<Pixels>,
    chip: Bounds<Pixels>,
    share: f32,
    color: Hsla,
    window: &mut Window,
) {
    let start = point(phrase.center().x, phrase.bottom() + THREAD_GAP);
    let end = point(chip.center().x, chip.top());
    let bend = (end.y - start.y) / 2.0;
    let first = point(start.x, start.y + bend);
    let second = point(end.x, end.y - bend);
    let [start, first, second, end] = curve_until([start, first, second, end], share);
    let mut thread = PathBuilder::stroke(px(1.0));
    thread.move_to(start);
    thread.cubic_bezier_to(end, first, second);
    if let Ok(thread) = thread.build() {
        window.paint_path(thread, color);
    }
}

/// The thread from a phrase to its filter. It follows both of them.
struct Thread {
    key: Key,
    selector: String,
    filter: ParsedFilter,
    presence: PresenceRow,
    is_asking: bool,
    starts_drawn: bool,
}

component!(Thread);

impl RenderOnce for Thread {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            selector,
            filter,
            presence,
            is_asking,
            starts_drawn,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let drawn_from_start = use_hook(window, cx, || starts_drawn);
        let motion = thread_motion_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let opacity = presence.share() as f32;
        // A thread that leaves fades: it does not go back to its phrase.
        let longest = use_hook(window, cx, || CopyValue::new(0.0_f32));
        longest.set(longest.get().max(opacity));
        let mut drawn = longest.get();
        if drawn_from_start {
            drawn = 1.0;
        }
        let color = thread_color_of(is_asking).opacity(opacity);
        let chip = chip_name_of(&filter.key);
        let words = filter.phrase.start..filter.phrase.end;
        let paint = move |_: Bounds<Pixels>, (), window: &mut Window, cx: &mut App| {
            let lines = page::text_boxes_on(&selector, words, cx);
            let phrase = lines.last();
            let chip = page::place_of(&chip);
            if let (Some(phrase), Some(chip)) = (phrase, chip) {
                paint_thread(*phrase, chip, drawn, color, window);
            }
        };
        canvas(|_, _, _| (), paint).absolute().inset_0()
    }
}

struct OrderRow {
    key: Key,
    order: Order,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(OrderRow);

impl OrderRow {
    #[track_caller]
    pub fn new(order: Order, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            order,
            presence,
            motion,
        }
    }
}

impl RenderOnce for OrderRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            order,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let grid_look = cn([row_grid_look(), Look::new().h_9()]);
        let placed = day_label_of(order.placed_on);
        let status = status_label_of(order.status);
        let amount = money_of(order.amount);
        div()
            .look(cn([
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .overflow_hidden(),
                presence.look(),
            ]))
            .role(Role::Row)
            .child(
                div()
                    .look(grid_look)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Cell)
                            .child(order.id),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .truncate()
                                    .at_container(px(576.0), |look| look.block()),
                            )
                            .role(Role::Cell)
                            .child(order.customer),
                    )
                    .child(
                        div()
                            .look(Look::new().truncate())
                            .role(Role::Cell)
                            .child(order.country),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .tabular()
                                    .at_container(px(576.0), |look| look.block()),
                            )
                            .role(Role::Cell)
                            .child(placed),
                    )
                    .child(
                        div().look(Look::new()).role(Role::Cell).child(
                            Badge::new()
                                .variant(status_badge_of(order.status))
                                .child(status),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().text_right().tabular())
                            .role(Role::Cell)
                            .child(amount),
                    ),
            )
            .carried(presence)
    }
}

struct OrderTable {
    key: Key,
    orders: Vec<Order>,
    motion: PresenceMotion,
}

component!(OrderTable);

impl OrderTable {
    #[track_caller]
    pub fn new(orders: Vec<Order>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            orders,
            motion,
        }
    }
}

impl RenderOnce for OrderTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { orders, motion, .. } = self;

        let total = ORDERS.len();
        let orders_word = noun_of(total, "order", None);
        let count = count_number_of(orders.len());
        let rows = use_presence_list(
            window,
            cx,
            &orders,
            |order: &Order| order.id,
            PresenceMode::Sync,
        );
        let order_rows = rows.rows();
        let head_look = cn([
            row_grid_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .hairline_b()
                .border_color(theme().border)
                .h_8()
                .text_xs()
                .line_height(rems(1.0)),
        ]);
        div()
            .look(Look::new().container().flex().flex_col().gap_1p5())
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(MotionNumber::new().value(count))
                    .child(format!(" of {total} {orders_word}")),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)))
                    .role(Role::Table)
                    .aria_label("Orders")
                    .child(
                        div().look(Look::new()).role(Role::RowGroup).child(
                            div()
                                .look(head_look)
                                .role(Role::Row)
                                .child(
                                    div()
                                        .look(Look::new())
                                        .role(Role::ColumnHeader)
                                        .child("Order"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .at_container(px(576.0), |look| look.block()),
                                        )
                                        .role(Role::ColumnHeader)
                                        .child("Customer"),
                                )
                                .child(
                                    div()
                                        .look(Look::new())
                                        .role(Role::ColumnHeader)
                                        .child("Country"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .at_container(px(576.0), |look| look.block()),
                                        )
                                        .role(Role::ColumnHeader)
                                        .child("Placed"),
                                )
                                .child(
                                    div()
                                        .look(Look::new())
                                        .role(Role::ColumnHeader)
                                        .child("Status"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_right())
                                        .role(Role::ColumnHeader)
                                        .child("Amount"),
                                ),
                        ),
                    )
                    .child(
                        div().look(Look::new()).role(Role::RowGroup).children(
                            order_rows.into_iter().map(|row| {
                                OrderRow::new(row.item, row.presence, motion).key(row.key)
                            }),
                        ),
                    ),
            )
    }
}

/// The line under a phrase that became a filter, or through one that was removed.
struct PhraseLine {
    key: Key,
    selector: String,
    piece: PhrasePiece,
}

component!(PhraseLine);

impl RenderOnce for PhraseLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            selector, piece, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let has_entered = use_entrance(window, cx);
        let is_shown = should_reduce_motion() || has_entered();
        let mut target = 0.0;
        if is_shown {
            target = 1.0;
        }
        let share = use_moving_value(window, cx, target, &PHRASE_FADE, 0.0);
        let color = piece.look.color().opacity(share as f32);
        let is_dotted = piece.look == PhraseLook::Asking;
        let paint = move |frame: Bounds<Pixels>, (), window: &mut Window, cx: &mut App| {
            let mask = ContentMask { bounds: frame };
            let letters = page::text_boxes_on(&selector, piece.range, cx);
            window.with_content_mask(Some(mask), |window| {
                for letters in letters {
                    let top = letters.center().y + piece.look.drop();
                    let line = Bounds {
                        origin: point(letters.left(), top),
                        size: size(letters.size.width, px(1.0)),
                    };
                    if is_dotted {
                        paint_dots(line, color, window);
                    } else {
                        window.paint_quad(fill(line, color));
                    }
                }
            });
        };
        canvas(|_, _, _| (), paint).absolute().inset_0()
    }
}

struct AskFilter {
    key: Key,
    query: Signal<String>,
    handle: AskFilterHandle,
    is_demonstrated: bool,
    look: Look,
}

component!(AskFilter);

impl AskFilter {
    #[track_caller]
    pub fn new(query: Signal<String>, handle: AskFilterHandle) -> Self {
        Self {
            key: Key::here(),
            query,
            handle,
            is_demonstrated: false,
            look: Look::new(),
        }
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AskFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            query,
            handle,
            is_demonstrated,
            look,
            ..
        } = self;

        let dismissed = use_signal(window, cx, Vec::<String>::new);
        let reading = use_signal(window, cx, || None::<WeekReading>);
        let (pressed, press) = use_press::<PressKey>(window, cx);
        let field_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let row_motion = row_presence_of(reduce);
        let value = query();
        let read = reading();
        let gone = dismissed();
        let held = pressed();
        let filters = parse_filters(&value);
        let live = live_of(&filters, &gone);
        let pieces = pieces_of_text(&filters, &gone, read);
        let asking = asking_of(&live, read);
        let shown = shown_orders_of(&live, read);
        let is_empty = shown.is_empty();
        let has_filters = !live.is_empty();
        let applied_labels = labels_of(&live, read);
        let announcement =
            announcement_of(shown.len(), ORDERS.len(), &applied_labels, asking.as_ref());
        let spoken = spoken_unless(is_demonstrated, &announcement).to_string();
        let live_keys = keys_of(&live);
        let thread_keys = live_keys.join("|");
        let autosize = use_autosize(window, cx, &value, MAX_HEIGHT);

        let kept_phrase = use_hook(window, cx, || CopyValue::new(String::new()));
        let asking_phrase = asking_phrase_of(asking.as_ref());
        if let Some(phrase) = asking_phrase {
            kept_phrase.set(phrase);
        }
        let kept_no_match = use_hook(window, cx, || CopyValue::new(String::new()));
        if is_empty {
            kept_no_match.set(no_match_line_of(&applied_labels));
        }
        let asking_line = asking_line_of(&kept_phrase.cloned());
        let no_match_line = kept_no_match.cloned();

        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_drawn = !has_rendered.cloned();

        let slide = use_layout_slide(window, cx);
        let glide = spring_of(reduce);
        slide.follow(&thread_keys, &glide, reduce);
        let chip_list = use_presence_list(
            window,
            cx,
            &live,
            |filter: &ParsedFilter| filter.key.clone(),
            PresenceMode::PopLayout,
        );
        let chip_rows = chip_list.rows();
        let thread_list = use_presence_list(
            window,
            cx,
            &live,
            |filter: &ParsedFilter| filter.key.clone(),
            PresenceMode::Sync,
        );
        let thread_rows = thread_list.rows();
        let asking_presence = use_presence(window, cx, asking.is_some(), row_motion);
        let empty_presence = use_presence(window, cx, is_empty, row_motion);

        let apply_text = use_callback(window, cx, {
            let dismissed = dismissed.clone();
            let query = query.clone();
            let reading = reading.clone();
            move |next: String| {
                let next_filters = parse_filters(&next);
                let next_keys = keys_of(&next_filters);
                query.set(next);
                dismissed.with_mut(|current| current.retain(|key| next_keys.contains(key)));
                let still_asks_week = next_keys
                    .iter()
                    .any(|key| key.starts_with("period:last week"));
                if !still_asks_week {
                    reading.set(None);
                }
            }
        });
        let remove = use_callback(window, cx, {
            let dismissed = dismissed.clone();
            move |key: String| dismissed.with_mut(|current| current.push(key))
        });
        let reset = use_callback(window, cx, {
            let dismissed = dismissed.clone();
            let query = query.clone();
            let reading = reading.clone();
            move |text: String| {
                query.set(text);
                dismissed.set(Vec::new());
                reading.set(None);
            }
        });
        let answer_week = use_callback(window, cx, {
            let reading = reading.clone();
            move |next: WeekReading| reading.set(Some(next))
        });
        let clear_filters = {
            let autosize = autosize.clone();
            let reading = reading.clone();
            move |_: ClickEvent| {
                query.set(String::new());
                dismissed.set(Vec::new());
                reading.set(None);
                page::focus_on(&autosize.selector());
            }
        };
        let owner = use_hook(window, cx, next_filter_number);
        let kept_actions = handle.actions;
        kept_actions.set(Some(FilterActions {
            owner,
            type_text: apply_text.clone(),
            press,
            answer_week,
            remove: remove.clone(),
            reset,
        }));
        use_drop(window, cx, move || handle.release(owner));

        let is_calendar_pressed = is_week_pressed(held.as_ref(), WeekReading::Calendar);
        let calendar_look = pressed_quiet_of(is_calendar_pressed);
        let is_rolling_pressed = is_week_pressed(held.as_ref(), WeekReading::Rolling);
        let rolling_look = pressed_quiet_of(is_rolling_pressed);
        let calendar_label = format!("Calendar week, {}", week_label_of(WeekReading::Calendar));
        let container_look = cn([Look::new().relative().flex().flex_col().gap_3(), look]);
        let own_field_look = cn([field_text_look(), field_look()]);

        div()
            .look(container_look)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(field_id.clone())
                            .child("Show me"),
                    )
                    .child(
                        div()
                            .look(field_ring_look())
                            .children(pieces.into_iter().map(|piece| {
                                let row_key = piece.key.clone();
                                let line = PhraseLine {
                                    key: Key::here(),
                                    selector: autosize.selector(),
                                    piece,
                                };
                                line.key(row_key)
                            }))
                            .child(
                                html::textarea()
                                    .look(own_field_look)
                                    .id(field_id.clone())
                                    .rows(1)
                                    .value(value)
                                    .on_input(move |event: FormEvent| {
                                        apply_text.call(event.value())
                                    })
                                    .on_key_down(move |event: KeyDownEvent| {
                                        if html::key_of(&event) == WebKey::Enter {
                                            prevent_default();
                                        }
                                    })
                                    .data(autosize.data_name(), true)
                                    .grows_to(autosize.grows_to())
                                    .placeholder(PLACEHOLDER),
                            ),
                    ),
            )
            .child(
                AnimatedSize::new()
                    .child(
                        div()
                            .look(
                                Look::new().flex().min_h_6().flex_wrap().gap_1p5().pt_3(),
                            )
                            .role(Role::List)
                            .aria_label("Filters")
                            .children(
                                chip_rows
                                    .into_iter()
                                    .map(|row| {
                                        ChipRow::new(row.item, row.presence, slide)
                                            .key(row.key.clone())
                                            .is_remove_pressed(is_chip_pressed(held.as_ref(), &row.key))
                                            .when_some(read, |parent, reading| parent.reading(reading))
                                            .on_remove({
                                                let remove = remove.clone();
                                                move |event| remove.call(event)
                                            })
                                    }),
                            )
                            .when(
                                !has_filters,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(
                                                    "No filter yet: try an amount, a period, a country or a status",
                                                ),
                                        )
                                },
                            ),
                    )
                    .when(
                        asking_presence.is_mounted(),
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            cn([
                                                Look::new().container().overflow_hidden(),
                                                asking_presence.look(),
                                            ]),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().warning.opacity(0.1))
                                                        .mt_3()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_2()
                                                        .rounded(theme().radius_lg)
                                                        .p_2p5()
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
                                                                .min_w_0()
                                                                .flex_1()
                                                                .text_xs()
                                                                .line_height(rems(1.25)),
                                                        )
                                                        .child(asking_line),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().flex().flex_shrink_0().flex_wrap().gap_1p5(),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .look(calendar_look)
                                                                .r#type("button")
                                                                .variant(ButtonVariant::Outline)
                                                                .size(ButtonSize::Sm)
                                                                .on_click({
                                                                    let reading = reading.clone();
                                                                    move |_| reading.set(Some(WeekReading::Calendar))
                                                                })
                                                                .child(calendar_label),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .look(rolling_look)
                                                                .r#type("button")
                                                                .variant(ButtonVariant::Outline)
                                                                .size(ButtonSize::Sm)
                                                                .on_click(move |_| reading.set(Some(WeekReading::Rolling)))
                                                                .child("Last 7 days"),
                                                        ),
                                                ),
                                        )
                                        .carried(asking_presence),
                                )
                        },
                    ),
            )
            .child(OrderTable::new(shown, row_motion))
            .when(
                empty_presence.is_mounted(),
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    cn([Look::new().overflow_hidden(), empty_presence.look()]),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.03))
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .gap_3()
                                                .rounded(theme().radius_lg)
                                                .px_4()
                                                .py_6()
                                                .text_center()
                                                .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_size(px(13.0))
                                                        .balance(),
                                                )
                                                .child(no_match_line),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .on_click(clear_filters)
                                                .child(XIcon::new())
                                                .child("Clear filters"),
                                        ),
                                )
                                .carried(empty_presence),
                        )
                },
            )
            .children(thread_rows.into_iter().map(|row| {
                let is_asking = is_asking_of(&row.item, read);
                let thread = Thread {
                    key: Key::here(),
                    selector: autosize.selector(),
                    filter: row.item,
                    presence: row.presence,
                    is_asking,
                    starts_drawn,
                };
                thread.key(row.key)
            }))
            .child(LiveRegion::new().message(spoken))
    }
}

#[derive(Clone, Copy)]
struct DemoQuestion {
    text: &'static str,
    removes: &'static str,
}

const DEMO_QUESTIONS: [DemoQuestion; 2] = [
    DemoQuestion {
        text: "paid orders to Canada last week",
        removes: "status:paid",
    },
    DemoQuestion {
        text: "orders from last week to Japan",
        removes: "country:to japan",
    },
];

fn question_of(round: usize) -> DemoQuestion {
    let index = round % DEMO_QUESTIONS.len();
    DEMO_QUESTIONS[index]
}

fn steps_of(filter: AskFilterHandle, question: DemoQuestion) -> Vec<AutoplayStep> {
    let removed_chip = PressKey::Chip(question.removes.to_string());
    let mut steps = vec![AutoplayStep::new(1800.0, {
        let filter = filter.clone();
        move || filter.act(|actions| actions.type_text.call(String::new()))
    })];
    let prefixes = prefixes_of(question.text);
    for (index, typed) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, 700, 52) as f64;
        steps.push(AutoplayStep::new(after, {
            let filter = filter.clone();
            move || filter.act(|actions| actions.type_text.call(typed.clone()))
        }));
    }
    steps.extend([
        AutoplayStep::new(1100.0, {
            let filter = filter.clone();
            move || filter.act(|actions| actions.press.call(PressKey::Week(WeekReading::Rolling)))
        }),
        AutoplayStep::new(PRESS_LEAD, {
            let filter = filter.clone();
            move || filter.act(|actions| actions.answer_week.call(WeekReading::Rolling))
        }),
        AutoplayStep::new(1900.0, {
            let filter = filter.clone();
            move || filter.act(|actions| actions.press.call(removed_chip.clone()))
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            filter.act(|actions| actions.remove.call(question.removes.to_string()))
        }),
        AutoplayStep::new(1700.0, hold),
    ]);
    steps
}

pub struct Prompt08 {
    key: Key,
}

component!(Prompt08);
ndekoui_gpui::default_new!(Prompt08);

#[allow(dead_code)]
impl Prompt08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, || String::from(START_QUERY));
        let example_round = use_signal(window, cx, || 0usize);
        let round = use_signal(window, cx, || 0usize);
        let filter = use_filter_handle(window, cx);
        let question = question_of(round());
        let steps = steps_of(filter, question);
        let options = AutoplayOptions::new().loop_after(2400.0).on_reset({
            let filter = filter.clone();
            move || {
                filter.act(|actions| actions.reset.call(START_QUERY.to_string()));
                round.with_mut(|current| *current += 1);
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let filter_round = example_round();

        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(40.0))
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                AskFilter::new(query, filter)
                    .key(filter_round)
                    .look(filter_card_look())
                    .is_demonstrated(autoplay.is_autoplaying()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_1p5()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Try"),
                    )
                    .children(EXAMPLES.into_iter().map(|example| {
                        Button::new()
                            .key(example)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .h_6()
                                    .px_2(),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let example_round = example_round.clone();
                                let query = query.clone();
                                move |_| {
                                    query.set(example.to_string());
                                    example_round.with_mut(|current| *current += 1);
                                }
                            })
                            .child(example)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_size(px(11.0)),
                    )
                    .child("Today is Wednesday, March 18 in this demo"),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
