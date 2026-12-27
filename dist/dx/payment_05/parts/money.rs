#![allow(dead_code, reason = "each screen uses only some of the parts")]

use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

pub const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

pub fn money_of(value: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &MONEY);
    let Ok(format) = format else {
        return format!("${value:.2}");
    };
    format.format(value)
}

pub fn cents_of(value: f64) -> i64 {
    let cents = value * 100.0;
    cents.round() as i64
}

pub fn money_of_cents(cents: i64) -> String {
    let value = cents as f64 / 100.0;
    money_of(value)
}

pub fn number_from(text: &str) -> f64 {
    let parsed = text.parse::<f64>();
    parsed.unwrap_or(0.0)
}

pub fn money_text_of(typed: &str) -> String {
    let mut cleaned = String::new();
    let mut decimals: Option<usize> = None;
    for character in typed.replace(',', ".").chars() {
        let starts_fraction = character == '.' && decimals.is_none();
        if starts_fraction {
            decimals = Some(0);
            cleaned.push(character);
            continue;
        }
        if !character.is_ascii_digit() {
            continue;
        }
        if let Some(count) = decimals {
            if count >= 2 {
                continue;
            }
            decimals = Some(count + 1);
        }
        cleaned.push(character);
    }
    cleaned
}
