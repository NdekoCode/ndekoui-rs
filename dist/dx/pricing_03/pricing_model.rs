use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use super::data::{BillingPeriod, HOUR_RANGE, PLANS, Plan, Range, SEAT_RANGE};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Usage {
    pub seats: f64,
    pub hours_per_person: f64,
    pub period: BillingPeriod,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estimate {
    pub plan: &'static Plan,
    pub seats: f64,
    pub seat_price: f64,
    pub seat_cost: f64,
    pub recorded_hours: f64,
    pub included_hours: f64,
    pub extra_hours: f64,
    pub extra_cost: f64,
    pub total: f64,
}

/// A place on a slider where the plan that fits changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// The plan it leads to, counted, so a tick glides when the other
    /// number moves instead of being born again.
    pub key: String,
    pub value: f64,
    pub plan: &'static Plan,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapNotice {
    pub plan: &'static Plan,
    pub seats: f64,
    pub total: f64,
}

const MONTHS_PER_YEAR: f64 = 12.0;

/// The seat range ends at its cap, so this plan only answers for a number
/// no slider can reach.
const LARGEST_PLAN: &Plan = &PLANS[PLANS.len() - 1];

pub const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const RATE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const COUNT_FORMAT: NumberFormatOptions = NumberFormatOptions::new();

/// Monthly comes first, so a phrase that changes with the period rolls up
/// to yearly and down back.
pub fn period_order_of(period: BillingPeriod) -> f64 {
    match period {
        BillingPeriod::Monthly => 0.0,
        BillingPeriod::Yearly => 1.0,
    }
}

fn format_with(value: f64, options: &NumberFormatOptions) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub fn format_money(amount: f64) -> String {
    format_with(amount, &MONEY_FORMAT)
}

pub fn format_rate(amount: f64) -> String {
    format_with(amount, &RATE_FORMAT)
}

pub fn format_count(count: f64) -> String {
    format_with(count, &COUNT_FORMAT)
}

pub fn seat_price_of(plan: &Plan, period: BillingPeriod) -> f64 {
    if period == BillingPeriod::Yearly {
        return plan.yearly_seat_price;
    }
    plan.monthly_seat_price
}

/// Extra hours are rounded to whole dollars once, so the lines of an
/// estimate always add up to its total.
pub fn estimate_of(plan: &'static Plan, usage: Usage) -> Estimate {
    let seat_price = seat_price_of(plan, usage.period);
    let seat_cost = seat_price * usage.seats;
    let recorded_hours = usage.seats * usage.hours_per_person;
    let included_hours = usage.seats * plan.included_hours_per_seat;
    let hours_over = recorded_hours - included_hours;
    let extra_hours = hours_over.max(0.0);
    let exact_extra_cost = extra_hours * plan.price_per_extra_hour;
    let extra_cost = exact_extra_cost.round();
    let total = seat_cost + extra_cost;
    Estimate {
        plan,
        seats: usage.seats,
        seat_price,
        seat_cost,
        recorded_hours,
        included_hours,
        extra_hours,
        extra_cost,
        total,
    }
}

fn holds_seats(plan: &Plan, seats: f64) -> bool {
    seats <= plan.max_seats
}

fn cheaper_of(current: Option<Estimate>, candidate: Estimate) -> Estimate {
    let Some(current) = current else {
        return candidate;
    };
    if candidate.total < current.total {
        return candidate;
    }
    current
}

/// The cheapest plan that holds every seat. A tie goes to the smaller plan.
pub fn fitting_plan_of(usage: Usage) -> &'static Plan {
    let mut best = None;
    for plan in PLANS {
        let holds = holds_seats(plan, usage.seats);
        if !holds {
            continue;
        }
        let estimate = estimate_of(plan, usage);
        let cheaper = cheaper_of(best, estimate);
        best = Some(cheaper);
    }
    let Some(best) = best else {
        return LARGEST_PLAN;
    };
    best.plan
}

/// The plan one step down would cost less for these numbers but holds fewer
/// seats than the team has: the notice offers to stay on it with as many
/// seats as it holds.
pub fn cap_notice_of(usage: Usage, fit: &'static Plan) -> Option<CapNotice> {
    let fit_index = PLANS.iter().position(|plan| plan.id == fit.id)?;
    let smaller_index = fit_index.checked_sub(1)?;
    let smaller = &PLANS[smaller_index];
    let holds = holds_seats(smaller, usage.seats);
    if holds {
        return None;
    }
    let smaller_estimate = estimate_of(smaller, usage);
    let fit_estimate = estimate_of(fit, usage);
    let costs_less = smaller_estimate.total < fit_estimate.total;
    if !costs_less {
        return None;
    }
    let seats = smaller.max_seats;
    let capped_usage = Usage { seats, ..usage };
    let capped_estimate = estimate_of(smaller, capped_usage);
    let total = capped_estimate.total;
    Some(CapNotice {
        plan: smaller,
        seats,
        total,
    })
}

fn values_of(range: Range) -> Vec<f64> {
    let mut values = Vec::new();
    let mut value = range.min;
    while value <= range.max {
        values.push(value);
        value += range.step;
    }
    values
}

fn key_of_tick(ticks: &[Tick], plan: &Plan) -> String {
    let earlier = ticks.iter().filter(|tick| tick.plan.id == plan.id);
    let count = earlier.count();
    format!("{}-{count}", plan.id)
}

fn ticks_along(values: &[f64], usage_at: impl Fn(f64) -> Usage) -> Vec<Tick> {
    let mut ticks = Vec::new();
    let mut previous: Option<&'static Plan> = None;
    for &value in values {
        let usage = usage_at(value);
        let plan = fitting_plan_of(usage);
        let is_change = previous.is_some_and(|last| last.id != plan.id);
        if is_change {
            let key = key_of_tick(&ticks, plan);
            ticks.push(Tick { key, value, plan });
        }
        previous = Some(plan);
    }
    ticks
}

pub fn seat_ticks_of(usage: Usage) -> Vec<Tick> {
    let values = values_of(SEAT_RANGE);
    ticks_along(&values, |seats| Usage { seats, ..usage })
}

pub fn hour_ticks_of(usage: Usage) -> Vec<Tick> {
    let values = values_of(HOUR_RANGE);
    ticks_along(&values, |hours_per_person| Usage {
        hours_per_person,
        ..usage
    })
}

/// What yearly billing takes off the seats over twelve months. Extra hours
/// are billed as they come.
pub fn yearly_saving_of(plan: &Plan, seats: f64) -> f64 {
    let per_seat = plan.monthly_seat_price - plan.yearly_seat_price;
    let per_month = per_seat * seats;
    per_month * MONTHS_PER_YEAR
}

pub fn yearly_seat_bill_of(estimate: &Estimate) -> f64 {
    estimate.seat_cost * MONTHS_PER_YEAR
}
