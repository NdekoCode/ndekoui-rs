#![allow(dead_code, reason = "each chart uses only some of the formats")]

use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::number_format::{
    Currency, Notation, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle, SignDisplay,
};

pub const COUNT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

pub const SIGNED_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    sign_display: SignDisplay::ExceptZero,
    ..NumberFormatOptions::new()
};

pub const USD_COMPACT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    notation: Notation::Compact,
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const COMPACT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    notation: Notation::Compact,
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

pub const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Digits written past the ones a fixed number keeps, enough to tell an exact half from a near one.
const EXACT_DIGITS: usize = 80;

/// A number written as `Intl.NumberFormat` writes it in English.
pub fn formatted(value: f64, options: &NumberFormatOptions) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, options);
    let Ok(format) = format else {
        return js_number(value);
    };
    format.format(value)
}

pub fn format_count(value: f64) -> String {
    formatted(value, &COUNT_FORMAT)
}

pub fn format_signed(value: f64) -> String {
    formatted(value, &SIGNED_FORMAT)
}

pub fn format_compact(value: f64) -> String {
    formatted(value, &COMPACT_FORMAT)
}

pub fn format_usd(value: f64) -> String {
    formatted(value, &USD_COMPACT_FORMAT)
}

pub fn format_share(share: f64) -> String {
    let percent = js_round(share * 100.0);
    let text = js_number(percent);
    format!("{text}%")
}

/// A start at zero has no percentage to grow from: it reads as no change.
pub fn percent_change_of(current: f64, previous: f64) -> f64 {
    if previous == 0.0 {
        return 0.0;
    }
    let difference = current - previous;
    let ratio = difference / previous.abs();
    js_round(ratio * 100.0)
}

pub fn change_words_of(percent: f64, reference: &str) -> String {
    if percent == 0.0 {
        return format!("level with {reference}");
    }
    let size = js_number(percent.abs());
    if percent > 0.0 {
        return format!("up {size}% on {reference}");
    }
    format!("down {size}% on {reference}")
}

pub fn noun_of<'a>(count: f64, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1.0 {
        return singular;
    }
    plural
}

/// One label per day, or per `every_days` days for a weekly series, as `Mar 3`. Days are counted
/// from the date itself, so the server and the browser write the same label.
pub fn day_labels_of(first_day: &str, count: usize, every_days: i64) -> Vec<String> {
    let start = CalendarDate::parse_iso(first_day);
    let Some(start) = start else {
        return Vec::new();
    };
    (0..count)
        .map(|index| {
            let elapsed = index as i64 * every_days;
            let day = start.add_days(elapsed);
            day_label_of(day)
        })
        .collect()
}

fn day_label_of(day: CalendarDate) -> String {
    let month_index = day.month() as usize - 1;
    let month = SHORT_MONTH_NAMES[month_index];
    let day_of_month = day.day();
    format!("{month} {day_of_month}")
}

/// `Math.round`: a half goes up, toward positive infinity.
pub fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    let fraction = value - floor;
    if fraction >= 0.5 {
        return floor + 1.0;
    }
    floor
}

/// A number as JavaScript prints it in a template, where a negative zero reads as 0.
pub fn js_number(value: f64) -> String {
    let positive_zero = value + 0.0;
    format!("{positive_zero}")
}

/// A pixel length as React writes a numeric style: a bare 0, anything else in px.
pub fn px_of(value: f64) -> String {
    if value == 0.0 {
        return String::from("0");
    }
    let text = js_number(value);
    format!("{text}px")
}

/// True when the digits after the kept ones are exactly a half: a 5 then only zeros.
fn is_exact_half(exact: &str, digits: usize) -> bool {
    let Some(point) = exact.find('.') else {
        return false;
    };
    let fraction = &exact[point + 1..];
    let rest = &fraction[digits..];
    let Some(after_five) = rest.strip_prefix('5') else {
        return false;
    };
    after_five.chars().all(|digit| digit == '0')
}

/// `Number.prototype.toFixed`: an exact half goes away from zero, where Rust would go to the even digit.
pub fn to_fixed(value: f64, digits: usize) -> String {
    let positive_zero = value + 0.0;
    let size = positive_zero.abs();
    let exact = format!("{size:.EXACT_DIGITS$}");
    let is_half = is_exact_half(&exact, digits);
    if !is_half {
        return format!("{positive_zero:.digits$}");
    }
    let exponent = digits as i32 + 1;
    let nudge = 10f64.powi(-exponent);
    let push = positive_zero.signum() * nudge;
    let away = positive_zero + push;
    format!("{away:.digits$}")
}
