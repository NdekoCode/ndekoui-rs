use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

/// An amount in cents, written in US dollars: `$1,284.50`.
pub fn money_of(cents: f64) -> String {
    let dollars = cents / 100.0;
    let format = NumberFormat::new(NumberLocale::EnUs, &MONEY_FORMAT);
    let Ok(format) = format else {
        return dollars.to_string();
    };
    format.format(dollars)
}

/// Two decimals, always: the cents of a dollar amount.
pub const CENTS_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};
