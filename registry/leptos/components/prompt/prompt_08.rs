use leptos::ev;
use leptos::html::{Div, Textarea};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, Element};
use ndekoui_leptos::icons::{CalendarIcon, CircleCheckIcon, MapPinIcon, WalletIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_measured_size, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::use_autosize::use_autosize;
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

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const MAX_HEIGHT: f64 = 160.0;

/// How long the threads follow the chips after a filter comes, goes or gets
/// its answer, in milliseconds.
const FOLLOW_LAYOUT_MS: f64 = 500.0;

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

fn keyed_pieces_of(pieces: &[PhrasePiece]) -> Vec<(String, usize)> {
    let mut keyed = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        let key = piece_key_of(index, piece);
        keyed.push((key, index));
    }
    keyed
}

fn piece_text_of(pieces: &[PhrasePiece], index: usize) -> String {
    let piece = pieces.get(index);
    let text = piece.map(|found| found.text.clone());
    text.unwrap_or_default()
}

fn piece_class_of(pieces: &[PhrasePiece], index: usize) -> String {
    let piece = pieces.get(index);
    let look = piece.map_or(PhraseLook::Linked, |found| found.look);
    cn(&[PHRASE, phrase_class_of(look)])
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

/// The path of a thread from under the last line of a phrase down to the
/// top of its chip.
fn thread_path_of(container: &DomRect, phrase: &DomRect, chip: &DomRect) -> String {
    let phrase_centre = phrase.left() + phrase.width() / 2.0;
    let chip_centre = chip.left() + chip.width() / 2.0;
    let start_x = phrase_centre - container.left();
    let start_y = phrase.bottom() - container.top() + 2.0;
    let end_x = chip_centre - container.left();
    let end_y = chip.top() - container.top();
    let bend = (end_y - start_y) / 2.0;
    let first_control_y = start_y + bend;
    let second_control_y = end_y - bend;
    format!(
        "M {start_x} {start_y} C {start_x} {first_control_y}, {end_x} {second_control_y}, {end_x} {end_y}"
    )
}

/// The box of the element's last line, for a phrase that wraps.
fn last_line_of(element: &Element) -> DomRect {
    let lines = element.get_client_rects();
    let count = lines.length();
    let last_index = count.checked_sub(1);
    let last = last_index.and_then(|index| lines.get(index));
    last.unwrap_or_else(|| element.get_bounding_client_rect())
}

/// The elements under `container` that carry `attribute`.
fn marked_elements_of(container: &Element, attribute: &str) -> Vec<Element> {
    let selector = format!("[{attribute}]");
    let Ok(found) = container.query_selector_all(&selector) else {
        return Vec::new();
    };
    let mut elements = Vec::new();
    for index in 0..found.length() {
        let Some(node) = found.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<Element>() else {
            continue;
        };
        elements.push(element);
    }
    elements
}

/// The first element under `container` whose `attribute` is `key`.
fn marked_of(container: &Element, attribute: &str, key: &str) -> Option<Element> {
    let elements = marked_elements_of(container, attribute);
    elements.into_iter().find(|element| {
        let value = element.get_attribute(attribute);
        value.as_deref() == Some(key)
    })
}

/// Draws each thread from its phrase in the field to its chip.
fn place_threads(container: &Element) {
    let container_box = container.get_bounding_client_rect();
    for thread in marked_elements_of(container, "data-thread") {
        let key = thread.get_attribute("data-thread").unwrap_or_default();
        let Some(phrase) = marked_of(container, "data-phrase", &key) else {
            continue;
        };
        let Some(chip) = marked_of(container, "data-chip", &key) else {
            continue;
        };
        let phrase_box = last_line_of(&phrase);
        let chip_box = chip.get_bounding_client_rect();
        let path = thread_path_of(&container_box, &phrase_box, &chip_box);
        let _ = thread.set_attribute("d", &path);
    }
}

fn page_time_ms() -> f64 {
    let performance = window().performance();
    performance.map_or(0.0, |clock| clock.now())
}

/// Places the threads at each frame until `until`, while `run` is still the
/// latest follow.
fn follow_layout(container: Element, until: f64, run: u64, latest: StoredValue<u64>) {
    request_animation_frame(move || {
        let is_latest = latest.try_get_value() == Some(run);
        if !is_latest {
            return;
        }
        place_threads(&container);
        let now = page_time_ms();
        if now < until {
            follow_layout(container, until, run, latest);
        }
    });
}

/// A control a demonstration holds down.
#[derive(Clone, Debug, PartialEq, Eq)]
enum PressKey {
    Week(WeekReading),
    Chip(String),
}

#[derive(Clone, Copy)]
struct FilterActions {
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
#[derive(Clone, Copy)]
struct AskFilterHandle {
    actions: StoredValue<Option<FilterActions>>,
}

impl Default for AskFilterHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl AskFilterHandle {
    fn act(&self, run: impl FnOnce(FilterActions)) {
        let stored = self.actions.try_get_value().flatten();
        let Some(actions) = stored else {
            return;
        };
        run(actions);
    }
}

fn kind_icon_of(detail: FilterDetail) -> AnyView {
    let class = "size-3.5 shrink-0 opacity-70";
    match detail {
        FilterDetail::Amount { .. } => view! { <WalletIcon class=class /> }.into_any(),
        FilterDetail::Period(_) => view! { <CalendarIcon class=class /> }.into_any(),
        FilterDetail::Country(_) => view! { <MapPinIcon class=class /> }.into_any(),
        FilterDetail::Status(_) => view! { <CircleCheckIcon class=class /> }.into_any(),
    }
}

/// A filter read from the question: its kind, its label, and a cross that
/// removes it.
#[component]
fn FilterChip(
    filter: ParsedFilter,
    reading: RwSignal<Option<WeekReading>>,
    on_remove: Callback<String>,
    #[prop(into)] is_remove_pressed: Signal<bool>,
) -> impl IntoView {
    let is_asking_filter = is_ambiguous(&filter);
    let is_asking = move || {
        let is_unanswered = reading.get().is_none();
        is_asking_filter && is_unanswered
    };
    let icon = kind_icon_of(filter.detail);
    let chip_key = filter.key.clone();
    let removed_key = filter.key.clone();
    let label = Signal::derive(move || label_of_filter(&filter, reading.get()));
    let classes = move || cn(&[CHIP, chip_tone_of(is_asking())]);
    let remove_label = move || format!("Remove the filter {}", label.get());
    let remove_class = Signal::derive(move || {
        let pressed_look = pressed_quiet_of(is_remove_pressed.get());
        cn(&["size-5 rounded-full", pressed_look])
    });
    view! {
        <span data-chip=chip_key class=classes>
            {icon}
            <WordRoll text=label />
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=Callback::new(move |_| on_remove.run(removed_key.clone()))
                class=remove_class
            >
                <XIcon class="size-3" />
            </Button>
        </span>
    }
    .into_any()
}

/// One chip of the list, fading and growing in and out of its place.
#[component]
fn ChipRow(
    filter: ParsedFilter,
    presence: PresenceRow,
    reading: RwSignal<Option<WeekReading>>,
    #[prop(into)] pressed: Signal<Option<PressKey>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, Signal::stored(chip_motion()));
    let held = PressKey::Chip(filter.key.clone());
    let is_remove_pressed = Signal::derive(move || pressed.with(|key| key.as_ref() == Some(&held)));
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <FilterChip
                filter=filter
                reading=reading
                on_remove=on_remove
                is_remove_pressed=is_remove_pressed
            />
        </li>
    }
    .into_any()
}

/// The thread from a phrase of the question to its chip. Its path is
/// placed from the page once both are drawn.
#[component]
fn ThreadPath(
    filter: ParsedFilter,
    presence: PresenceRow,
    reading: RwSignal<Option<WeekReading>>,
    starts_drawn: bool,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || thread_motion_of(starts_drawn, should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let is_asking_filter = is_ambiguous(&filter);
    let tone = move || {
        let is_unanswered = reading.get().is_none();
        let is_asking = is_asking_filter && is_unanswered;
        thread_tone_of(is_asking)
    };
    view! {
        <path
            data-thread=filter.key
            fill="none"
            stroke-width="1"
            class=tone
            pathLength="1"
            stroke-dashoffset="0"
            stroke-dasharray="1 1"
            style=move || presence.style()
            node_ref=presence.node()
        ></path>
    }
    .into_any()
}

/// One order of the table, its height and opacity changing as it comes and
/// goes.
#[component]
fn OrderRow(
    order: Order,
    presence: PresenceRow,
    #[prop(into)] motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let grid_class = cn(&[ROW_GRID, "h-9"]);
    view! {
        <div
            role="row"
            class="hairline-b border-border overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class=grid_class>
                <span role="cell" class="text-muted-foreground font-mono text-xs">
                    {order.id}
                </span>
                <span role="cell" class="hidden truncate @xl:block">
                    {order.customer}
                </span>
                <span role="cell" class="truncate">
                    {order.country}
                </span>
                <span role="cell" class="text-muted-foreground hidden tabular-nums @xl:block">
                    {day_label_of(order.placed_on)}
                </span>
                <span role="cell">
                    <Badge variant=status_badge_of(order.status)>
                        {status_label_of(order.status)}
                    </Badge>
                </span>
                <span role="cell" class="text-end tabular-nums">
                    {money_of(order.amount)}
                </span>
            </div>
        </div>
    }
    .into_any()
}

/// The orders the filters keep, with their count.
#[component]
fn OrderTable(
    #[prop(into)] orders: Signal<Vec<Order>>,
    #[prop(into)] motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let total = ORDERS.len();
    let orders_word = noun_of(total, "order", None);
    let count = Signal::derive(move || {
        let shown = orders.with(Vec::len);
        count_number_of(shown)
    });
    let rows = use_presence_list(orders, |order: &Order| order.id, PresenceMode::Sync);
    let head_class = cn(&[
        ROW_GRID,
        "text-muted-foreground hairline-b border-border h-8 text-xs",
    ]);
    let tail = format!(" of {total} {orders_word}");
    view! {
        <div class="@container flex flex-col gap-1.5">
            <p class="text-muted-foreground px-2 text-xs">
                <MotionNumber value=count />
                {tail}
            </p>
            <div role="table" aria-label="Orders" class="text-[13px]">
                <div role="rowgroup">
                    <div role="row" class=head_class>
                        <span role="columnheader">"Order"</span>
                        <span role="columnheader" class="hidden @xl:block">
                            "Customer"
                        </span>
                        <span role="columnheader">"Country"</span>
                        <span role="columnheader" class="hidden @xl:block">
                            "Placed"
                        </span>
                        <span role="columnheader">"Status"</span>
                        <span role="columnheader" class="text-end">
                            "Amount"
                        </span>
                    </div>
                </div>
                <div role="rowgroup">
                    <For each=move || rows.rows() key=|row| row.key let:row>
                        <OrderRow order=row.item presence=row.presence motion=motion />
                    </For>
                </div>
            </div>
        </div>
    }
    .into_any()
}

/// The layer behind the field that marks the phrases the filters read.
#[component]
fn PhraseMirror(pieces: Memo<Vec<PhrasePiece>>, mirror: NodeRef<Div>) -> impl IntoView {
    let mirror_class = cn(&[FIELD_TEXT, MIRROR]);
    let rows = move || pieces.with(|all| keyed_pieces_of(all));
    let piece = move |(row_key, index): (String, usize)| {
        let text = move || pieces.with(|all| piece_text_of(all, index));
        let split = row_key.split_once(':');
        let phrase_key = split.map(|(_, key)| key.to_string());
        let is_plain = row_key.starts_with("text:");
        if is_plain {
            return view! { <span>{text}</span> }.into_any();
        }
        let class = move || pieces.with(|all| piece_class_of(all, index));
        view! {
            <span data-phrase=phrase_key class=class>
                {text}
            </span>
        }
        .into_any()
    };
    view! {
        <div node_ref=mirror aria-hidden="true" class=mirror_class>
            <For each=rows key=|(row_key, _)| row_key.clone() children=piece />
        </div>
    }
    .into_any()
}

/// A question typed in plain words that becomes filters on a table of
/// orders: each phrase it reads is marked in the field, threaded to its
/// chip, and an ambiguous week is asked about.
#[component]
fn AskFilter(
    query: RwSignal<String>,
    handle: AskFilterHandle,
    /// A demonstration drives the piece: its counts are not read aloud.
    #[prop(into)]
    is_demonstrated: Signal<bool>,
    class: &'static str,
) -> impl IntoView {
    let dismissed = RwSignal::new(Vec::<String>::new());
    let reading = RwSignal::new(None::<WeekReading>);
    let (pressed, press) = use_press::<PressKey>();
    let container = NodeRef::<Div>::new();
    let field = NodeRef::<Textarea>::new();
    let mirror = NodeRef::<Div>::new();
    let field_id = use_id();
    let label_for = field_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let filters = Memo::new(move |_| query.with(|text| parse_filters(text)));
    let live = Memo::new(move |_| {
        let gone = dismissed.get();
        filters.with(|all| live_of(all, &gone))
    });
    let pieces = Memo::new(move |_| {
        let gone = dismissed.get();
        let read = reading.get();
        let text = query.get();
        filters.with(|all| pieces_of_text(&text, all, &gone, read))
    });
    let asking = Memo::new(move |_| {
        let read = reading.get();
        live.with(|kept| asking_of(kept, read))
    });
    let shown = Memo::new(move |_| {
        let read = reading.get();
        live.with(|kept| shown_orders_of(kept, read))
    });
    let applied_labels = Memo::new(move |_| {
        let read = reading.get();
        live.with(|kept| labels_of(kept, read))
    });
    let is_empty = Signal::derive(move || shown.with(Vec::is_empty));
    let has_filters = move || live.with(|kept| !kept.is_empty());
    let is_asking = Signal::derive(move || asking.with(Option::is_some));
    let spoken = Signal::derive(move || {
        let shown_count = shown.with(Vec::len);
        let found = asking.get();
        let line = applied_labels
            .with(|labels| announcement_of(shown_count, ORDERS.len(), labels, found.as_ref()));
        spoken_unless(is_demonstrated.get(), &line).to_string()
    });
    // A row that leaves keeps the words it had.
    let asking_phrase = Memo::new(move |previous: Option<&String>| {
        let current = asking.with(|found| asking_phrase_of(found.as_ref()));
        let kept = previous.cloned();
        current.or(kept).unwrap_or_default()
    });
    let no_match_line = Memo::new(move |previous: Option<&String>| {
        let kept = previous.cloned();
        if !is_empty.get() {
            return kept.unwrap_or_default();
        }
        applied_labels.with(|labels| no_match_line_of(labels))
    });
    let thread_keys = Memo::new(move |_| {
        let keys = live.with(|kept| keys_of(kept));
        keys.join("|")
    });
    use_autosize(field, query.into(), MAX_HEIGHT);

    // Effects run after mount, and never on the server. A thread that
    // joins after the first render draws itself.
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let is_first_render = move || !has_rendered.get_value();

    // The threads follow the question as it changes, and the piece as its
    // size changes.
    let measured = use_measured_size();
    Effect::new(move |_| {
        query.track();
        let _ = measured.size();
        let Some(root) = container.get() else {
            return;
        };
        place_threads(&root);
    });

    // The chips glide to their new place when a filter comes, goes or gets
    // its answer: the threads follow them for that long, and only then.
    let latest_follow = StoredValue::new(0u64);
    Effect::new(move |_| {
        thread_keys.track();
        reading.track();
        let Some(root) = container.get() else {
            return;
        };
        latest_follow.update_value(|run| *run += 1);
        let run = latest_follow.get_value();
        let until = page_time_ms() + FOLLOW_LAYOUT_MS;
        let element: Element = root.into();
        follow_layout(element, until, run, latest_follow);
    });

    let slide = use_layout_slide();
    let drawn = RwSignal::new(live.get_untracked());
    // The chips are measured before the page shows the new list, then
    // slide there.
    Effect::new(move |_| {
        let next = live.get();
        let next_keys = keys_of(&next);
        let drawn_keys = drawn.with_untracked(|shown_chips| keys_of(shown_chips));
        if next_keys == drawn_keys {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        let glide = spring_of(reduce);
        slide.slide_on_change(glide, reduce);
        drawn.set(next);
    });
    let chips = use_presence_list(
        drawn,
        |filter: &ParsedFilter| filter.key.clone(),
        PresenceMode::PopLayout,
    );
    let threads = use_presence_list(
        live,
        |filter: &ParsedFilter| filter.key.clone(),
        PresenceMode::Sync,
    );
    let asking_presence = use_presence(is_asking, row_motion);
    let empty_presence = use_presence(is_empty, row_motion);

    let apply_text = move |next: String| {
        let next_filters = parse_filters(&next);
        let next_keys = keys_of(&next_filters);
        query.set(next);
        dismissed.update(|current| current.retain(|key| next_keys.contains(key)));
        let still_asks_week = next_keys
            .iter()
            .any(|key| key.starts_with("period:last week"));
        if !still_asks_week {
            reading.set(None);
        }
    };
    let remove = move |key: String| dismissed.update(|current| current.push(key));
    let reset = move |text: String| {
        query.set(text);
        dismissed.set(Vec::new());
        reading.set(None);
    };
    let clear_filters = move || {
        query.set(String::new());
        dismissed.set(Vec::new());
        reading.set(None);
        let Some(element) = field.get_untracked() else {
            return;
        };
        let _ = element.focus();
    };
    let change_text = move |event: ev::Event| apply_text(event_target_value(&event));
    let block_new_line = move |event: ev::KeyboardEvent| {
        if event.key() == "Enter" {
            event.prevent_default();
        }
    };
    let follow_scroll = move |_: ev::Event| {
        let Some(element) = field.get_untracked() else {
            return;
        };
        let Some(layer) = mirror.get_untracked() else {
            return;
        };
        layer.set_scroll_top(element.scroll_top());
    };
    handle.actions.set_value(Some(FilterActions {
        type_text: Callback::new(apply_text),
        press,
        answer_week: Callback::new(move |read: WeekReading| reading.set(Some(read))),
        remove: Callback::new(remove),
        reset: Callback::new(reset),
    }));
    on_cleanup(move || {
        let _ = handle.actions.try_update_value(|actions| *actions = None);
    });
    let remove_callback = Callback::new(remove);
    let is_week_pressed = move |read: WeekReading| {
        let held = PressKey::Week(read);
        pressed.with(|key| key.as_ref() == Some(&held))
    };
    let calendar_class = Signal::derive(move || {
        let is_pressed = is_week_pressed(WeekReading::Calendar);
        pressed_quiet_of(is_pressed).to_string()
    });
    let rolling_class = Signal::derive(move || {
        let is_pressed = is_week_pressed(WeekReading::Rolling);
        pressed_quiet_of(is_pressed).to_string()
    });
    let calendar_label = format!("Calendar week, {}", week_label_of(WeekReading::Calendar));
    let calendar_label = StoredValue::new(calendar_label);
    let starting_text = query.get_untracked();
    let container_class = cn(&["relative flex flex-col gap-3", class]);
    let field_class = cn(&[FIELD_TEXT, FIELD]);

    let field_block = view! {
        <div class="flex flex-col gap-1.5">
            <label for=label_for class="text-[13px] font-medium">
                "Show me"
            </label>
            <div class=FIELD_RING>
                <PhraseMirror pieces=pieces mirror=mirror />
                <textarea
                    node_ref=field
                    id=field_id
                    rows="1"
                    prop:value=move || query.get()
                    on:input=change_text
                    on:keydown=block_new_line
                    on:scroll=follow_scroll
                    placeholder=PLACEHOLDER
                    spellcheck="false"
                    class=field_class
                >
                    {starting_text}
                </textarea>
            </div>
        </div>
    }
    .into_any();
    let thread_layer = view! {
        <svg
            node_ref=measured.node()
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 size-full overflow-visible"
        >
            <For each=move || threads.rows() key=|row| row.key.clone() let:row>
                <ThreadPath
                    filter=row.item
                    presence=row.presence
                    reading=reading
                    starts_drawn=is_first_render()
                />
            </For>
        </svg>
    }
    .into_any();
    let chip_list = view! {
        <ul aria-label="Filters" class="flex min-h-6 flex-wrap gap-1.5 pt-3" node_ref=slide.node()>
            <For each=move || chips.rows() key=|row| row.key.clone() let:row>
                <ChipRow
                    filter=row.item
                    presence=row.presence
                    reading=reading
                    pressed=pressed
                    on_remove=remove_callback
                />
            </For>
            <Show when=move || !has_filters()>
                <li class="text-muted-foreground text-xs">
                    "No filter yet: try an amount, a period, a country or a status"
                </li>
            </Show>
        </ul>
    }
    .into_any();
    let asking_row = view! {
        <Show when=move || asking_presence.is_mounted()>
            <div
                class="@container overflow-hidden"
                style=move || asking_presence.style()
                node_ref=asking_presence.node()
            >
                <div class="bg-warning/10 mt-3 flex flex-col gap-2 rounded-lg p-2.5 @lg:flex-row @lg:items-center">
                    <p class="text-warning-foreground min-w-0 flex-1 text-xs leading-5">
                        {move || asking_line_of(&asking_phrase.get())}
                    </p>
                    <div class="flex shrink-0 flex-wrap gap-1.5">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=Callback::new(move |_| reading.set(Some(WeekReading::Calendar)))
                            class=calendar_class
                        >
                            {calendar_label.get_value()}
                        </Button>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=Callback::new(move |_| reading.set(Some(WeekReading::Rolling)))
                            class=rolling_class
                        >
                            "Last 7 days"
                        </Button>
                    </div>
                </div>
            </div>
        </Show>
    }
    .into_any();
    let empty_row = view! {
        <Show when=move || empty_presence.is_mounted()>
            <div
                class="overflow-hidden"
                style=move || empty_presence.style()
                node_ref=empty_presence.node()
            >
                <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-3 rounded-lg px-4 py-6 text-center">
                    <p class="text-muted-foreground text-[13px] text-balance">
                        {move || no_match_line.get()}
                    </p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=Callback::new(move |_| clear_filters())
                    >
                        <XIcon />
                        "Clear filters"
                    </Button>
                </div>
            </div>
        </Show>
    }
    .into_any();

    view! {
        <div node_ref=container class=container_class>
            {field_block}
            {thread_layer}
            <AnimatedSize>
                {chip_list}
                {asking_row}
            </AnimatedSize>
            <OrderTable orders=shown motion=row_motion />
            {empty_row}
            <LiveRegion message=spoken />
        </div>
    }
    .into_any()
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
        filter.act(|actions| actions.type_text.run(String::new()))
    })];
    let prefixes = prefixes_of(question.text);
    for (index, typed) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, 700, 52) as f64;
        steps.push(AutoplayStep::new(after, move || {
            filter.act(|actions| actions.type_text.run(typed.clone()))
        }));
    }
    steps.extend([
        AutoplayStep::new(1100.0, move || {
            filter.act(|actions| actions.press.run(PressKey::Week(WeekReading::Rolling)))
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            filter.act(|actions| actions.answer_week.run(WeekReading::Rolling))
        }),
        AutoplayStep::new(1900.0, move || {
            filter.act(|actions| actions.press.run(removed_chip.clone()))
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            filter.act(|actions| actions.remove.run(question.removes.to_string()))
        }),
        AutoplayStep::new(1700.0, hold),
    ]);
    steps
}

/// Filters for a table of orders typed as a question in plain words: each
/// phrase the filter reads is marked and threaded to its chip, and "last
/// week" asks which week it means.
#[component]
pub fn Prompt08() -> impl IntoView {
    let query = RwSignal::new(String::from(START_QUERY));
    let example_round = RwSignal::new(0usize);
    let round = RwSignal::new(0usize);
    let filter = AskFilterHandle::default();
    let try_example = move |example: &'static str| {
        query.set(example.to_string());
        example_round.update(|current| *current += 1);
    };
    let reset_demo = move || {
        filter.act(|actions| actions.reset.run(START_QUERY.to_string()));
        round.update(|current| *current += 1);
    };
    let steps = Signal::derive(move || {
        let question = question_of(round.get());
        steps_of(filter, question)
    });
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let is_autoplaying = demo.is_autoplaying;
    // A new example starts a new filter, as React's `key` remounts it.
    let ask_filter = move || {
        example_round.track();
        view! {
            <AskFilter
                query=query
                handle=filter
                is_demonstrated=is_autoplaying
                class=FILTER_CARD
            />
        }
    };
    let examples = move || {
        let buttons = EXAMPLES.into_iter().map(|example| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=Callback::new(move |_| try_example(example))
                    class="text-muted-foreground h-6 px-2"
                >
                    {example}
                </Button>
            }
        });
        buttons.collect_view()
    };

    view! {
        <div node_ref=demo.node_ref class="flex w-full max-w-[40rem] flex-col gap-3">
            {ask_filter}
            <div class="flex flex-wrap items-center gap-1.5 px-1">
                <span class="text-muted-foreground text-xs">"Try"</span>
                {examples}
            </div>
            <p class="text-muted-foreground px-1 text-[11px]">
                "Today is Wednesday, March 18 in this demo"
            </p>
        </div>
    }
}
