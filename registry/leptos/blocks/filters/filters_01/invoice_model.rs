use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use super::data::{
    AMOUNT_BOUNDS, AmountRange, HISTOGRAM_BIN_COUNT, Invoice, StatusFilter, WORKSPACE,
    status_value_of,
};

/// One bar of the amount histogram.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct HistogramBin {
    pub count: usize,
    /// Share of the tallest bin, from 0 to 1.
    pub share: f64,
    pub is_in_range: bool,
}

pub const FULL_RANGE: AmountRange = (AMOUNT_BOUNDS.min, AMOUNT_BOUNDS.max);

pub const CURRENCY_LOCALE: NumberLocale = NumberLocale::EnIe;

pub const CURRENCY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Eur),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

pub fn format_amount(amount: f64) -> String {
    let format = NumberFormat::new(CURRENCY_LOCALE, &CURRENCY_FORMAT);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

pub fn is_full_range(range: AmountRange) -> bool {
    let starts_at_minimum = range.0 == AMOUNT_BOUNDS.min;
    let ends_at_maximum = range.1 == AMOUNT_BOUNDS.max;
    starts_at_minimum && ends_at_maximum
}

pub fn range_label_of(range: AmountRange) -> String {
    let lowest = format_amount(range.0);
    let highest = format_amount(range.1);
    if range.1 == AMOUNT_BOUNDS.max {
        return format!("{lowest} and over");
    }
    if range.0 == AMOUNT_BOUNDS.min {
        return format!("Up to {highest}");
    }
    format!("{lowest} – {highest}")
}

pub fn matches_status(invoice: &Invoice, status: StatusFilter) -> bool {
    let StatusFilter::Of(wanted) = status else {
        return true;
    };
    invoice.status == wanted
}

fn is_in_range(amount: f64, range: AmountRange) -> bool {
    let is_above_start = amount >= range.0;
    let is_below_end = amount <= range.1;
    is_above_start && is_below_end
}

pub fn invoices_in_range(
    invoices: &[&'static Invoice],
    range: AmountRange,
) -> Vec<&'static Invoice> {
    let kept = invoices
        .iter()
        .filter(|invoice| is_in_range(invoice.amount, range));
    kept.copied().collect()
}

pub fn total_of(invoices: &[&'static Invoice]) -> f64 {
    let mut total = 0.0;
    for invoice in invoices {
        total += invoice.amount;
    }
    total
}

pub fn invoice_count_label(count: usize) -> &'static str {
    if count == 1 {
        return "invoice";
    }
    "invoices"
}

fn bin_index_of(amount: f64, bin_width: f64) -> usize {
    let offset = amount - AMOUNT_BOUNDS.min;
    let position = offset / bin_width;
    let index = position.floor() as usize;
    index.min(HISTOGRAM_BIN_COUNT - 1)
}

fn tallest_of(counts: &[usize]) -> usize {
    let tallest = counts.iter().max().copied();
    let tallest = tallest.unwrap_or(0);
    tallest.max(1)
}

/// A bin lights up when its middle sits inside the range, so a thumb
/// dragged across a bin flips it once.
pub fn histogram_of(invoices: &[&'static Invoice], range: AmountRange) -> Vec<HistogramBin> {
    let span = AMOUNT_BOUNDS.max - AMOUNT_BOUNDS.min;
    let bin_width = span / HISTOGRAM_BIN_COUNT as f64;
    let mut counts = [0_usize; HISTOGRAM_BIN_COUNT];
    for invoice in invoices {
        let index = bin_index_of(invoice.amount, bin_width);
        counts[index] += 1;
    }
    let tallest = tallest_of(&counts) as f64;
    let mut bins = Vec::with_capacity(HISTOGRAM_BIN_COUNT);
    for (index, count) in counts.into_iter().enumerate() {
        let slot = index as f64 + 0.5;
        let middle = AMOUNT_BOUNDS.min + bin_width * slot;
        let share = count as f64 / tallest;
        let bin = HistogramBin {
            count,
            share,
            is_in_range: is_in_range(middle, range),
        };
        bins.push(bin);
    }
    bins
}

fn status_phrase_of(status: StatusFilter) -> String {
    if status == StatusFilter::All {
        return "No invoice".to_string();
    }
    let word = status_value_of(status);
    format!("No {word} invoice")
}

fn range_phrase_of(range: AmountRange) -> String {
    let start = format_amount(range.0);
    let end = format_amount(range.1);
    if range.1 == AMOUNT_BOUNDS.max {
        return format!("of {start} or more");
    }
    if range.0 == AMOUNT_BOUNDS.min {
        return format!("up to {end}");
    }
    format!("between {start} and {end}")
}

pub fn empty_line_of(status: StatusFilter, range: AmountRange) -> String {
    let subject = status_phrase_of(status);
    if is_full_range(range) {
        return format!("{subject} in {}", WORKSPACE.period);
    }
    let range_phrase = range_phrase_of(range);
    format!("{subject} {range_phrase}")
}
