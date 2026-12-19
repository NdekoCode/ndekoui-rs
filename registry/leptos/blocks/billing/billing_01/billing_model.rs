use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use super::data::{CAP_BOUNDS, METERS, Meter};

/// How close a meter is to the limit of the plan.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MeterTone {
    Calm,
    Near,
    Over,
}

/// The monthly cap on on-demand spending, and whether it applies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpendCap {
    pub amount: f64,
    pub is_capped: bool,
}

pub const MONEY_LOCALE: NumberLocale = NumberLocale::EnIe;

pub const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Eur),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

pub const WHOLE_MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Eur),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const NEAR_LIMIT_SHARE: f64 = 0.8;

/// `value` as `Intl.NumberFormat(locale, options)` writes it.
fn formatted(value: f64, locale: NumberLocale, options: &NumberFormatOptions) -> String {
    let format = NumberFormat::new(locale, options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub fn format_money(amount: f64) -> String {
    formatted(amount, MONEY_LOCALE, &MONEY_FORMAT)
}

pub fn format_whole_money(amount: f64) -> String {
    formatted(amount, MONEY_LOCALE, &WHOLE_MONEY_FORMAT)
}

pub fn format_quantity(value: f64, decimals: u8) -> String {
    let options = NumberFormatOptions {
        minimum_fraction_digits: Some(decimals),
        maximum_fraction_digits: Some(decimals),
        ..NumberFormatOptions::new()
    };
    formatted(value, NumberLocale::EnUs, &options)
}

pub fn overage_of(meter: &Meter) -> f64 {
    let extra = meter.used - meter.included;
    extra.max(0.0)
}

pub fn overage_cost_of(meter: &Meter) -> f64 {
    let Some(overage_price) = meter.overage_price else {
        return 0.0;
    };
    let extra = overage_of(meter);
    extra * overage_price
}

pub fn on_demand_total() -> f64 {
    let mut total = 0.0;
    for meter in METERS {
        total += overage_cost_of(meter);
    }
    total
}

pub fn tone_of(meter: &Meter) -> MeterTone {
    let share = meter.used / meter.included;
    if share > 1.0 {
        return MeterTone::Over;
    }
    if share >= NEAR_LIMIT_SHARE {
        return MeterTone::Near;
    }
    MeterTone::Calm
}

/// The share of the bar to fill, never past its end: the overage is told in
/// words beside it.
pub fn fill_of(meter: &Meter) -> f64 {
    let share = meter.used / meter.included;
    share.min(1.0)
}

pub fn share_of_cap_range(amount: f64) -> f64 {
    let span = CAP_BOUNDS.max - CAP_BOUNDS.min;
    let share = (amount - CAP_BOUNDS.min) / span;
    let at_most = share.min(1.0);
    at_most.max(0.0)
}

pub fn is_cap_reached(cap: SpendCap, spent: f64) -> bool {
    if !cap.is_capped {
        return false;
    }
    spent >= cap.amount
}

pub fn same_cap(first: SpendCap, second: SpendCap) -> bool {
    let same_amount = first.amount == second.amount;
    let same_switch = first.is_capped == second.is_capped;
    same_amount && same_switch
}

pub fn days_label_of(days: u32) -> String {
    if days == 1 {
        return "1 day".to_string();
    }
    format!("{days} days")
}
