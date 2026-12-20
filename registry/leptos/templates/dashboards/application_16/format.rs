use ndekoui_leptos::number_format::{
    Currency, Notation, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

pub const COUNT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

pub const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

pub const PRECISE_MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

pub const COMPACT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    notation: Notation::Compact,
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

/// `value` written with `options`, as `Intl.NumberFormat('en-US', options)` writes it.
pub fn format_with(options: &NumberFormatOptions, value: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub fn format_count(value: f64) -> String {
    format_with(&COUNT_FORMAT, value)
}

pub fn percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

/// A start at zero has no percentage to grow from: it reads as no change.
pub fn percent_change_of(current: f64, previous: f64) -> f64 {
    if previous == 0.0 {
        return 0.0;
    }
    let difference = current - previous;
    let ratio = difference / previous.abs();
    let percent = ratio * 100.0;
    percent.round()
}

pub fn change_words_of(percent: f64, reference: &str) -> String {
    if percent == 0.0 {
        return format!("level with {reference}");
    }
    let size = percent.abs();
    if percent > 0.0 {
        return format!("up {size}% on {reference}");
    }
    format!("down {size}% on {reference}")
}
