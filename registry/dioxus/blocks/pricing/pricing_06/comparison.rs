use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::button::ButtonVariant;

use super::data::{Cell, GROUPS, Group, PLANS, Plan, Row};

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

pub fn format_price(amount: i32) -> String {
    let value = f64::from(amount);
    let options = PRICE_FORMAT;
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

/// The featured plan carries the one primary action of the block.
pub fn action_variant_of(plan: &Plan) -> ButtonVariant {
    if plan.is_featured {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

/// A check and a dash compare by kind, a value by its text.
fn signature_of(cell: Cell) -> &'static str {
    match cell {
        Cell::Check => "check",
        Cell::Dash => "dash",
        Cell::Value(text) => text,
    }
}

fn is_same_in_every_plan(row: &Row) -> bool {
    let first_cell = row.cells.of(PLANS[0].id);
    let first = signature_of(first_cell);
    PLANS.iter().all(|plan| {
        let cell = row.cells.of(plan.id);
        signature_of(cell) == first
    })
}

fn is_different(row: &Row) -> bool {
    !is_same_in_every_plan(row)
}

/// With Only differences on, a row every plan shares folds away; a group
/// left with no row folds its title too.
pub fn visible_rows_of(group: &'static Group, is_only_differences: bool) -> Vec<&'static Row> {
    let rows = group.rows.iter();
    if !is_only_differences {
        return rows.collect();
    }
    let different = rows.filter(|row| is_different(row));
    different.collect()
}

fn shared_row_count() -> usize {
    let mut count = 0;
    for group in GROUPS {
        let rows = group.rows.iter();
        let shared = rows.filter(|row| is_same_in_every_plan(row));
        count += shared.count();
    }
    count
}

fn row_count() -> usize {
    let mut count = 0;
    for group in GROUPS {
        count += group.rows.len();
    }
    count
}

fn hidden_summary_of(count: usize) -> String {
    let rows = count_of(count, "row", None);
    let verb = noun_of(count, "is", Some("are"));
    format!("{rows} every plan shares {verb} hidden")
}

/// The line under the switch, and what a screen reader hears when a person
/// flips it.
pub fn filter_summary_of(is_only_differences: bool) -> String {
    if is_only_differences {
        let shared = shared_row_count();
        return hidden_summary_of(shared);
    }
    let count = row_count();
    format!("All {count} features shown")
}
