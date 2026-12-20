use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CalendarIcon, CircleCheckIcon, MapPinIcon, WalletIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::use_autosize::use_autosize;
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, key_delay_of, prefixes_of, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::motion_presets::{fade_presence, row_presence_of, spring_of};
use crate::components::words::noun_of;
use crate::components::animated_size::AnimatedSize;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const MAX_HEIGHT: f64 = 160.0;

const FIELD_TEXT: &str = "border border-transparent px-2.5 py-2 text-base leading-6 md:text-[13px]";

const MIRROR: &str = "pointer-events-none absolute inset-0 overflow-hidden break-words whitespace-pre-wrap text-transparent";

const FIELD: &str = "placeholder:text-muted-foreground/75 relative block w-full resize-none bg-transparent outline-none";

const FIELD_RING: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[textarea:focus]:ring-ring/25 dark:bg-foreground/[0.04] relative rounded-md shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-shadow duration-150 has-[textarea:focus]:ring-[3px]";

const PHRASE: &str =
    "rounded-[2px] transition-[text-decoration-color] duration-300 starting:decoration-transparent";

const CHIP: &str = "hairline-ring flex h-6 items-center gap-1 rounded-full ps-2 pe-0.5 text-xs transition-colors duration-200";

const PLACEHOLDER: &str = "orders over 500 from last week to Canada";

/// In a narrow card the customer and the day step aside, so the country
/// takes the free width.
const ROW_GRID: &str = "grid grid-cols-[3rem_minmax(0,1fr)_4.75rem_3.5rem] items-center gap-1.5 px-2 @xl:gap-2 @xl:grid-cols-[3.5rem_minmax(0,1fr)_6.5rem_3.5rem_5rem_4.5rem]";

const FILTER_CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

/// motion's default `easeOut`, which the threads take.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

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

/// A thread that joins later starts undrawn, as `pathLength: 0`.
const THREAD_UNDRAWN: Target = Target {
    opacity: Some(0.0),
    css: &[("stroke-dasharray", "0 1")],
    ..Target::NONE
};

/// Then draws itself whole, as `pathLength: 1`.
const THREAD_DRAWN: Target = Target {
    opacity: Some(1.0),
    css: &[("stroke-dasharray", "1 1")],
    ..Target::NONE
};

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
    /// ISO day, 2026-03-10.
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

/// What a matcher reads after its words.
#[derive(Clone, Copy)]
enum Found {
    /// A word boundary, then this filter.
    Fixed(FilterDetail),
    /// Spaces, an optional `$`, a digit then digits and commas, an optional
    /// `k`, then a word boundary: an amount over or under.
    Amount { is_over: bool },
}

/// A phrase of the question that a filter reads, as a case-blind pattern
/// that starts and ends on a word boundary.
struct Matcher {
    /// Words one of which may lead the phrase, then spaces.
    leads: &'static [&'static str],
    /// The phrases tried in order, each a list of words with spaces between
    /// them.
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

/// JavaScript's `\s`.
fn is_space(character: char) -> bool {
    let is_byte_order_mark = character == '\u{feff}';
    let is_next_line = character == '\u{85}';
    let is_white = character.is_whitespace() && !is_next_line;
    is_white || is_byte_order_mark
}

/// JavaScript's `\w`.
fn is_word_byte(byte: u8) -> bool {
    let is_underscore = byte == b'_';
    byte.is_ascii_alphanumeric() || is_underscore
}

fn is_digit_or_comma(byte: u8) -> bool {
    let is_comma = byte == b',';
    byte.is_ascii_digit() || is_comma
}

/// JavaScript's `\b` at `index` of `bytes`.
fn is_boundary(bytes: &[u8], index: usize) -> bool {
    let before_index = index.checked_sub(1);
    let before = before_index.and_then(|at| bytes.get(at));
    let after = bytes.get(index);
    let is_word_before = before.is_some_and(|byte| is_word_byte(*byte));
    let is_word_after = after.is_some_and(|byte| is_word_byte(*byte));
    is_word_before != is_word_after
}

/// The end of the spaces that start at `index`, or `None` when none does.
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

/// The end of `word` at `index` of the lowered text.
fn word_end_of(lowered: &str, index: usize, word: &str) -> Option<usize> {
    let rest = lowered.get(index..)?;
    let is_there = rest.starts_with(word);
    let end = index + word.len();
    is_there.then_some(end)
}

/// The end of `words` from `index`, with spaces between them.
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

/// The end of an amount from `index`, and its value: spaces, an optional
/// `$`, a digit then digits and commas, an optional `k`, then a word
/// boundary, giving digits back until the boundary holds.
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

/// What the matcher reads after its words end at `end`.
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

/// The first of the matcher's phrases that matches at `index`, with what
/// follows it.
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

/// The end of a lead word and its spaces at `index`.
fn lead_end_of(text: &str, lowered: &str, index: usize, lead: &str) -> Option<usize> {
    let word_end = word_end_of(lowered, index, lead)?;
    spaces_end_of(text, word_end)
}

/// Where the matcher's phrase that starts at `start` ends, and what it
/// finds: with a lead word first when one fits, else without.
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

/// The first match of the matcher from `from` on.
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

/// Every match of the matcher, one after another, as `matchAll` finds them.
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

/// The filters the question asks for, in the order it names them. A phrase
/// that overlaps one an earlier matcher took is left out.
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

/// An amount in dollars, without cents.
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

/// `2026-03-10` reads `Mar 10`.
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

/// A filter that still waits for its answer.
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

/// A filter that still waits for an answer keeps nothing out: the question
/// comes first.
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

fn phrase_class_of(look: PhraseLook) -> &'static str {
    match look {
        PhraseLook::Struck => "line-through decoration-foreground/45",
        PhraseLook::Asking => {
            "underline decoration-dotted decoration-warning-foreground/80 underline-offset-4"
        }
        PhraseLook::Linked => "underline decoration-primary-ink/45 underline-offset-4",
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PhrasePiece {
    text: String,
    key: Option<String>,
    look: PhraseLook,
}

fn plain_piece_of(text: &str) -> PhrasePiece {
    PhrasePiece {
        text: text.to_string(),
        key: None,
        look: PhraseLook::Linked,
    }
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

/// The question cut into its plain text and the phrases the filters read,
/// for the layer behind the field that marks them.
fn pieces_of_text(
    text: &str,
    filters: &[ParsedFilter],
    dismissed: &[String],
    reading: Option<WeekReading>,
) -> Vec<PhrasePiece> {
    let mut pieces = Vec::new();
    let mut cursor = 0;
    for filter in filters {
        let before = text.get(cursor..filter.phrase.start).unwrap_or_default();
        if !before.is_empty() {
            pieces.push(plain_piece_of(before));
        }
        let look = look_of(filter, dismissed, reading);
        pieces.push(PhrasePiece {
            text: filter.phrase.text.clone(),
            key: Some(filter.key.clone()),
            look,
        });
        cursor = filter.phrase.end;
    }
    let rest = text.get(cursor..).unwrap_or_default();
    if !rest.is_empty() {
        pieces.push(plain_piece_of(rest));
    }
    pieces
}

/// The key of a piece: its place, and the filter of a phrase.
fn piece_key_of(index: usize, piece: &PhrasePiece) -> String {
    let Some(key) = &piece.key else {
        return format!("text:{index}");
    };
    format!("{index}:{key}")
}

fn chip_tone_of(is_asking: bool) -> &'static str {
    if is_asking {
        return "bg-warning/10 text-warning-foreground ring-warning/30";
    }
    "bg-card text-foreground ring-foreground/15 dark:bg-foreground/[0.06]"
}

fn thread_tone_of(is_asking: bool) -> &'static str {
    if is_asking {
        return "stroke-warning";
    }
    "stroke-foreground/30"
}

fn thread_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    THREAD_DRAW
}

/// A thread of the first render rests drawn; one that joins later fades in
/// as it draws itself.
fn thread_motion_of(starts_drawn: bool, should_reduce_motion: bool) -> PresenceMotion {
    let transition = thread_transition_of(should_reduce_motion);
    let mut motion = PresenceMotion {
        initial: THREAD_UNDRAWN,
        animate: THREAD_DRAWN,
        exit: THREAD_HIDDEN,
        transition,
        delay: 0.0,
        exit_transition: THREAD_LEAVE,
        exit_delay: 0.0,
    };
    if starts_drawn {
        motion.initial = THREAD_HIDDEN;
        motion.animate = THREAD_SHOWN;
    }
    motion
}

/// The chips fade and grow in and out with `fadePresence`'s transition.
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

/// Draws each thread from its phrase in the field to its chip, again as the
/// piece changes size, and at each frame for 500ms when `follows`, while the
/// chips glide. Each run of the follow ends the one before.
const PLACE_THREADS: &str = r#"
const [selector, follows] = await dioxus.recv();
const field = document.querySelector(selector);
// The field sits in its ring, in the column under its label, in the piece.
const container = field?.parentElement?.parentElement?.parentElement;
if (!container) {
  return;
}
function threadPathOf(box, phrase, chip) {
  const phraseCentre = phrase.left + phrase.width / 2;
  const chipCentre = chip.left + chip.width / 2;
  const startX = phraseCentre - box.left;
  const startY = phrase.bottom - box.top + 2;
  const endX = chipCentre - box.left;
  const endY = chip.top - box.top;
  const bend = (endY - startY) / 2;
  const firstControlY = startY + bend;
  const secondControlY = endY - bend;
  return `M ${startX} ${startY} C ${startX} ${firstControlY}, ${endX} ${secondControlY}, ${endX} ${endY}`;
}
function lastLineOf(element) {
  const lines = element.getClientRects();
  const last = lines[lines.length - 1];
  return last ?? element.getBoundingClientRect();
}
function placeThreads(root) {
  const box = root.getBoundingClientRect();
  const threads = root.querySelectorAll('[data-thread]');
  threads.forEach((thread) => {
    const key = thread.dataset.thread ?? '';
    const escapedKey = CSS.escape(key);
    const phrase = root.querySelector(`[data-phrase="${escapedKey}"]`);
    const chip = root.querySelector(`[data-chip="${escapedKey}"]`);
    if (!phrase) {
      return;
    }
    if (!chip) {
      return;
    }
    const phraseRect = lastLineOf(phrase);
    const chipRect = chip.getBoundingClientRect();
    const path = threadPathOf(box, phraseRect, chipRect);
    thread.setAttribute('d', path);
  });
}
placeThreads(container);
if (!container.ndekouiThreadWatch) {
  const watch = new ResizeObserver(() => placeThreads(container));
  watch.observe(container);
  container.ndekouiThreadWatch = watch;
}
if (!follows) {
  return;
}
const until = performance.now() + 500;
const run = (container.ndekouiThreadRun ?? 0) + 1;
container.ndekouiThreadRun = run;
function follow(now) {
  if (container.ndekouiThreadRun !== run) {
    return;
  }
  placeThreads(container);
  if (now < until) {
    requestAnimationFrame(follow);
  }
}
requestAnimationFrame(follow);
"#;

/// Scrolls the mirror with the field the sent selector finds.
const SYNC_MIRROR: &str = r#"
const selector = await dioxus.recv();
const field = document.querySelector(selector);
const mirror = field?.previousElementSibling;
if (mirror) {
  mirror.scrollTop = field.scrollTop;
}
"#;

/// Focuses the field the sent selector finds.
const FOCUS_FIELD: &str = r#"
const selector = await dioxus.recv();
document.querySelector(selector)?.focus();
"#;

fn place_threads(selector: String, follows: bool) {
    let script = document::eval(PLACE_THREADS);
    let _ = script.send((selector, follows));
}

fn sync_mirror(selector: String) {
    let script = document::eval(SYNC_MIRROR);
    let _ = script.send(selector);
}

fn focus_field(selector: String) {
    let script = document::eval(FOCUS_FIELD);
    let _ = script.send(selector);
}

/// A control a demonstration holds down.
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

#[derive(Clone, Copy)]
struct FilterActions {
    /// The filter that gave them.
    owner: u64,
    /// Replaces the question, as typing in the field does.
    type_text: Callback<String>,
    press: Callback<PressKey>,
    answer_week: Callback<WeekReading>,
    /// Removes a filter by its key, as the cross of its chip does.
    remove: Callback<String>,
    /// A new question with nothing removed and nothing answered yet.
    reset: Callback<String>,
}

/// Runs what the field, the chips and the question do, for a
/// demonstration.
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

    /// Forgets the actions of the filter `owner`, unless a newer filter has
    /// taken the handle since.
    fn release(&self, owner: u64) {
        let mut actions = self.actions;
        let Ok(mut current) = actions.try_write() else {
            return;
        };
        let is_own = current.as_ref().is_some_and(|held| held.owner == owner);
        if is_own {
            *current = None;
        }
    }
}

fn use_filter_handle() -> AskFilterHandle {
    let actions = use_hook(|| CopyValue::new(None));
    AskFilterHandle { actions }
}

static NEXT_FILTER: AtomicU64 = AtomicU64::new(0);

fn next_filter_number() -> u64 {
    NEXT_FILTER.fetch_add(1, Ordering::Relaxed)
}

fn kind_icon_of(detail: FilterDetail) -> Element {
    let class = "size-3.5 shrink-0 opacity-70";
    match detail {
        FilterDetail::Amount { .. } => rsx! {
            WalletIcon { class }
        },
        FilterDetail::Period(_) => rsx! {
            CalendarIcon { class }
        },
        FilterDetail::Country(_) => rsx! {
            MapPinIcon { class }
        },
        FilterDetail::Status(_) => rsx! {
            CircleCheckIcon { class }
        },
    }
}

/// A filter read from the question: its kind, its label, and a cross that
/// removes it.
#[component]
fn FilterChip(
    filter: ParsedFilter,
    reading: Option<WeekReading>,
    on_remove: EventHandler<String>,
    is_remove_pressed: bool,
) -> Element {
    let is_asking = is_asking_of(&filter, reading);
    let label = label_of_filter(&filter, reading);
    let classes = cn(&[CHIP, chip_tone_of(is_asking)]);
    let remove_label = format!("Remove the filter {label}");
    let pressed_look = pressed_quiet_of(is_remove_pressed);
    let remove_class = cn(&["size-5 rounded-full", pressed_look]);
    let chip_key = filter.key.clone();
    let removed_key = filter.key.clone();
    rsx! {
        span { "data-chip": chip_key, class: classes,
            {kind_icon_of(filter.detail)}
            WordRoll { text: label }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: remove_label,
                onclick: move |_| on_remove.call(removed_key.clone()),
                class: remove_class,
                XIcon { class: "size-3" }
            }
        }
    }
}

/// One chip of the list, fading and growing in and out of its place.
#[component]
fn ChipRow(
    filter: ParsedFilter,
    presence: PresenceRow,
    reading: Option<WeekReading>,
    is_remove_pressed: bool,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, chip_motion());
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            FilterChip {
                filter,
                reading,
                on_remove,
                is_remove_pressed,
            }
        }
    }
}

/// The thread from a phrase of the question to its chip. Its path is
/// placed from the page once both are drawn.
#[component]
fn ThreadPath(
    filter_key: String,
    presence: PresenceRow,
    is_asking: bool,
    starts_drawn: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    // Whether the thread was in the first render, as it mounted.
    let drawn_from_start = use_hook(|| starts_drawn);
    let motion = thread_motion_of(drawn_from_start, should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        path {
            "data-thread": filter_key,
            "fill": "none",
            "stroke-width": "1",
            class: thread_tone_of(is_asking),
            "pathLength": "1",
            "stroke-dashoffset": "0",
            "stroke-dasharray": "1 1",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
        }
    }
}

/// One order of the table, its height and opacity changing as it comes and
/// goes.
#[component]
fn OrderRow(order: Order, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let grid_class = cn(&[ROW_GRID, "h-9"]);
    let placed = day_label_of(order.placed_on);
    let status = status_label_of(order.status);
    let amount = money_of(order.amount);
    rsx! {
        div {
            role: "row",
            class: "hairline-b border-border overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: grid_class,
                span {
                    role: "cell",
                    class: "text-muted-foreground font-mono text-xs",
                    "{order.id}"
                }
                span { role: "cell", class: "hidden truncate @xl:block", "{order.customer}" }
                span { role: "cell", class: "truncate", "{order.country}" }
                span {
                    role: "cell",
                    class: "text-muted-foreground hidden tabular-nums @xl:block",
                    "{placed}"
                }
                span { role: "cell",
                    Badge { variant: status_badge_of(order.status), "{status}" }
                }
                span { role: "cell", class: "text-end tabular-nums", "{amount}" }
            }
        }
    }
}

/// The orders the filters keep, with their count.
#[component]
fn OrderTable(orders: Vec<Order>, motion: PresenceMotion) -> Element {
    let total = ORDERS.len();
    let orders_word = noun_of(total, "order", None);
    let count = count_number_of(orders.len());
    let rows = use_presence_list(&orders, |order: &Order| order.id, PresenceMode::Sync);
    let order_rows = rows.rows();
    let head_class = cn(&[
        ROW_GRID,
        "text-muted-foreground hairline-b border-border h-8 text-xs",
    ]);
    rsx! {
        div { class: "@container flex flex-col gap-1.5",
            p { class: "text-muted-foreground px-2 text-xs",
                MotionNumber { value: count }
                " of {total} {orders_word}"
            }
            div { role: "table", aria_label: "Orders", class: "text-[13px]",
                div { role: "rowgroup",
                    div { role: "row", class: head_class,
                        span { role: "columnheader", "Order" }
                        span { role: "columnheader", class: "hidden @xl:block", "Customer" }
                        span { role: "columnheader", "Country" }
                        span { role: "columnheader", class: "hidden @xl:block", "Placed" }
                        span { role: "columnheader", "Status" }
                        span { role: "columnheader", class: "text-end", "Amount" }
                    }
                }
                div { role: "rowgroup",
                    for row in order_rows {
                        OrderRow {
                            key: "{row.key}",
                            order: row.item,
                            presence: row.presence,
                            motion,
                        }
                    }
                }
            }
        }
    }
}

/// One piece of the layer behind the field: plain text, or a phrase a
/// filter reads, marked.
#[component]
fn MirrorPiece(piece: PhrasePiece) -> Element {
    let text = piece.text.clone();
    let Some(phrase_key) = piece.key.clone() else {
        return rsx! {
            span { "{text}" }
        };
    };
    let phrase_class = cn(&[PHRASE, phrase_class_of(piece.look)]);
    rsx! {
        span { "data-phrase": phrase_key, class: phrase_class, "{text}" }
    }
}

fn keyed_pieces_of(pieces: Vec<PhrasePiece>) -> Vec<(String, PhrasePiece)> {
    let mut keyed = Vec::new();
    for (index, piece) in pieces.into_iter().enumerate() {
        let key = piece_key_of(index, &piece);
        keyed.push((key, piece));
    }
    keyed
}

/// A question typed in plain words that becomes filters on a table of
/// orders: each phrase it reads is marked in the field, threaded to its
/// chip, and an ambiguous week is asked about.
#[component]
fn AskFilter(
    query: Signal<String>,
    handle: AskFilterHandle,
    /// A demonstration drives the piece: its counts are not read aloud.
    is_demonstrated: bool,
    class: &'static str,
) -> Element {
    let mut query = query;
    let mut dismissed = use_signal(Vec::<String>::new);
    let mut reading = use_signal(|| None::<WeekReading>);
    let (pressed, press) = use_press::<PressKey>();
    let field_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let row_motion = row_presence_of(reduce);
    let value = query();
    let read = reading();
    let gone = dismissed();
    let held = pressed();
    let filters = parse_filters(&value);
    let live = live_of(&filters, &gone);
    let pieces = pieces_of_text(&value, &filters, &gone, read);
    let asking = asking_of(&live, read);
    let shown = shown_orders_of(&live, read);
    let is_empty = shown.is_empty();
    let has_filters = !live.is_empty();
    let applied_labels = labels_of(&live, read);
    let announcement = announcement_of(shown.len(), ORDERS.len(), &applied_labels, asking.as_ref());
    let spoken = spoken_unless(is_demonstrated, &announcement).to_string();
    let live_keys = keys_of(&live);
    let thread_keys = live_keys.join("|");
    let mut is_mounted = use_signal(|| false);
    let starting_text = use_hook(|| value.clone());
    let autosize = use_autosize(&value, MAX_HEIGHT);

    // A row that leaves keeps the words it had.
    let mut kept_phrase = use_hook(|| CopyValue::new(String::new()));
    let asking_phrase = asking_phrase_of(asking.as_ref());
    if let Some(phrase) = asking_phrase {
        kept_phrase.set(phrase);
    }
    let mut kept_no_match = use_hook(|| CopyValue::new(String::new()));
    if is_empty {
        kept_no_match.set(no_match_line_of(&applied_labels));
    }
    let asking_line = asking_line_of(&kept_phrase.cloned());
    let no_match_line = kept_no_match.cloned();

    // A thread that joins after the first render draws itself.
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    use_effect(move || has_rendered.set(true));
    let starts_drawn = !has_rendered.cloned();

    // The threads follow the question as it changes, and the piece as its
    // size changes.
    let place = use_reactive((&value,), move |(_value,)| {
        let has_mounted = autosize.mark().is_some();
        if !has_mounted {
            return;
        }
        place_threads(autosize.selector(), false);
    });
    use_effect(place);

    // The chips glide to their new place when a filter comes, goes or gets
    // its answer: the threads follow them for that long, and only then.
    let follow = use_reactive((&thread_keys, &read), move |(_keys, _read)| {
        let has_mounted = autosize.mark().is_some();
        if !has_mounted {
            return;
        }
        place_threads(autosize.selector(), true);
    });
    use_effect(follow);

    let slide = use_layout_slide();
    let glide = spring_of(reduce);
    // Measures the chips before the list below changes the page.
    slide.follow(&thread_keys, &glide, reduce);
    let chip_list = use_presence_list(
        &live,
        |filter: &ParsedFilter| filter.key.clone(),
        PresenceMode::PopLayout,
    );
    let chip_rows = chip_list.rows();
    let thread_list = use_presence_list(
        &live,
        |filter: &ParsedFilter| filter.key.clone(),
        PresenceMode::Sync,
    );
    let thread_rows = thread_list.rows();
    let asking_presence = use_presence(asking.is_some(), row_motion);
    let empty_presence = use_presence(is_empty, row_motion);

    let apply_text = use_callback(move |next: String| {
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
    });
    let remove = use_callback(move |key: String| dismissed.with_mut(|current| current.push(key)));
    let reset = use_callback(move |text: String| {
        query.set(text);
        dismissed.set(Vec::new());
        reading.set(None);
    });
    let answer_week = use_callback(move |next: WeekReading| reading.set(Some(next)));
    let clear_filters = move |_: MouseEvent| {
        query.set(String::new());
        dismissed.set(Vec::new());
        reading.set(None);
        focus_field(autosize.selector());
    };
    let owner = use_hook(next_filter_number);
    let mut kept_actions = handle.actions;
    kept_actions.set(Some(FilterActions {
        owner,
        type_text: apply_text,
        press,
        answer_week,
        remove,
        reset,
    }));
    use_drop(move || handle.release(owner));

    let is_calendar_pressed = is_week_pressed(held.as_ref(), WeekReading::Calendar);
    let calendar_class = pressed_quiet_of(is_calendar_pressed).to_string();
    let is_rolling_pressed = is_week_pressed(held.as_ref(), WeekReading::Rolling);
    let rolling_class = pressed_quiet_of(is_rolling_pressed).to_string();
    let calendar_label = format!("Calendar week, {}", week_label_of(WeekReading::Calendar));
    let shown_value = is_mounted().then_some(value.clone());
    let container_class = cn(&["relative flex flex-col gap-3", class]);
    let mirror_class = cn(&[FIELD_TEXT, MIRROR]);
    let field_class = cn(&[FIELD_TEXT, FIELD]);
    let keyed_pieces = keyed_pieces_of(pieces);

    rsx! {
        div { class: container_class,
            div { class: "flex flex-col gap-1.5",
                label { r#for: field_id.clone(), class: "text-[13px] font-medium", "Show me" }
                div { class: FIELD_RING,
                    div { "aria-hidden": "true", class: mirror_class,
                        for (row_key, piece) in keyed_pieces {
                            MirrorPiece { key: "{row_key}", piece }
                        }
                    }
                    textarea {
                        id: field_id.clone(),
                        rows: "1",
                        value: shown_value,
                        oninput: move |event: FormEvent| apply_text.call(event.value()),
                        onkeydown: move |event: KeyboardEvent| {
                            if event.key() == Key::Enter {
                                event.prevent_default();
                            }
                        },
                        onscroll: move |_| sync_mirror(autosize.selector()),
                        onmounted: move |_: MountedEvent| {
                            is_mounted.set(true);
                            autosize.on_mounted();
                        },
                        "data-ndekoui-autosize": autosize.mark(),
                        placeholder: PLACEHOLDER,
                        spellcheck: "false",
                        class: field_class,
                        {starting_text}
                    }
                }
            }
            svg {
                "aria-hidden": "true",
                class: "pointer-events-none absolute inset-0 size-full overflow-visible",
                for row in thread_rows {
                    ThreadPath {
                        key: "{row.key}",
                        is_asking: is_asking_of(&row.item, read),
                        starts_drawn,
                        filter_key: row.key.clone(),
                        presence: row.presence,
                    }
                }
            }
            AnimatedSize {
                ul {
                    aria_label: "Filters",
                    class: "flex min-h-6 flex-wrap gap-1.5 pt-3",
                    "data-ndekoui-slide": slide.mark(),
                    onmounted: move |event| slide.on_mounted(event),
                    for row in chip_rows {
                        ChipRow {
                            key: "{row.key}",
                            is_remove_pressed: is_chip_pressed(held.as_ref(), &row.key),
                            reading: read,
                            on_remove: remove,
                            filter: row.item,
                            presence: row.presence,
                        }
                    }
                    if !has_filters {
                        li { class: "text-muted-foreground text-xs",
                            "No filter yet: try an amount, a period, a country or a status"
                        }
                    }
                }
                if asking_presence.is_mounted() {
                    div {
                        class: "@container overflow-hidden",
                        style: asking_presence.style(),
                        "data-ndekoui-presence": asking_presence.mark(),
                        onmounted: move |event| asking_presence.on_mounted(event),
                        div { class: "bg-warning/10 mt-3 flex flex-col gap-2 rounded-lg p-2.5 @lg:flex-row @lg:items-center",
                            p { class: "text-warning-foreground min-w-0 flex-1 text-xs leading-5",
                                "{asking_line}"
                            }
                            div { class: "flex shrink-0 flex-wrap gap-1.5",
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| reading.set(Some(WeekReading::Calendar)),
                                    class: calendar_class,
                                    "{calendar_label}"
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| reading.set(Some(WeekReading::Rolling)),
                                    class: rolling_class,
                                    "Last 7 days"
                                }
                            }
                        }
                    }
                }
            }
            OrderTable { orders: shown, motion: row_motion }
            if empty_presence.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: empty_presence.style(),
                    "data-ndekoui-presence": empty_presence.mark(),
                    onmounted: move |event| empty_presence.on_mounted(event),
                    div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-3 rounded-lg px-4 py-6 text-center",
                        p { class: "text-muted-foreground text-[13px] text-balance",
                            "{no_match_line}"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: clear_filters,
                            XIcon {}
                            "Clear filters"
                        }
                    }
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

#[derive(Clone, Copy)]
struct DemoQuestion {
    text: &'static str,
    /// The key of the filter the demonstration removes at the end.
    removes: &'static str,
}

/// A round types one of these questions, a different one each time. Both
/// leave the week to be asked.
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
    let mut steps = vec![AutoplayStep::new(1800.0, move || {
        filter.act(|actions| actions.type_text.call(String::new()))
    })];
    let prefixes = prefixes_of(question.text);
    for (index, typed) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, 700, 52) as f64;
        steps.push(AutoplayStep::new(after, move || {
            filter.act(|actions| actions.type_text.call(typed.clone()))
        }));
    }
    steps.extend([
        AutoplayStep::new(1100.0, move || {
            filter.act(|actions| actions.press.call(PressKey::Week(WeekReading::Rolling)))
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            filter.act(|actions| actions.answer_week.call(WeekReading::Rolling))
        }),
        AutoplayStep::new(1900.0, move || {
            filter.act(|actions| actions.press.call(removed_chip.clone()))
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            filter.act(|actions| actions.remove.call(question.removes.to_string()))
        }),
        AutoplayStep::new(1700.0, hold),
    ]);
    steps
}

/// Filters for a table of orders typed as a question in plain words: each
/// phrase the filter reads is marked and threaded to its chip, and "last
/// week" asks which week it means.
#[component]
pub fn Prompt08() -> Element {
    let mut query = use_signal(|| String::from(START_QUERY));
    let mut example_round = use_signal(|| 0usize);
    let mut round = use_signal(|| 0usize);
    let filter = use_filter_handle();
    let question = question_of(round());
    let steps = steps_of(filter, question);
    let options = AutoplayOptions::new().loop_after(2400.0).on_reset(move || {
        filter.act(|actions| actions.reset.call(START_QUERY.to_string()));
        round.with_mut(|current| *current += 1);
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    // A new example starts a new filter, as React's `key` remounts it.
    let filter_round = example_round();

    rsx! {
        div {
            class: "flex w-full max-w-[40rem] flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            AskFilter {
                key: "{filter_round}",
                query,
                handle: filter,
                is_demonstrated: autoplay.is_autoplaying(),
                class: FILTER_CARD,
            }
            div { class: "flex flex-wrap items-center gap-1.5 px-1",
                span { class: "text-muted-foreground text-xs", "Try" }
                for example in EXAMPLES {
                    Button {
                        key: "{example}",
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            query.set(example.to_string());
                            example_round.with_mut(|current| *current += 1);
                        },
                        class: "text-muted-foreground h-6 px-2",
                        "{example}"
                    }
                }
            }
            p { class: "text-muted-foreground px-1 text-[11px]",
                "Today is Wednesday, March 18 in this demo"
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
