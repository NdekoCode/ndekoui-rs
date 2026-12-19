use std::sync::OnceLock;

use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use super::data::{MAX_VOLUME, PLANS, Plan, STOPS};

/// A place on the track where another plan becomes the cheapest.
pub struct Notch {
    #[allow(
        dead_code,
        reason = "React keys the notches with it, this flavour does not"
    )]
    pub volume: f64,
    pub position: f64,
    pub plan: &'static Plan,
}

/// The stretch of the track where one plan is the cheapest.
pub struct Zone {
    pub plan: &'static Plan,
    pub from: f64,
    pub to: f64,
}

pub const LAST_POSITION: usize = STOPS.len() - 1;

const FIRST_STOP: f64 = STOPS[0];

pub const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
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

const VOLUME_FORMAT: NumberFormatOptions = NumberFormatOptions::new();

fn format_with(value: f64, options: &NumberFormatOptions) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub fn format_price(amount: f64) -> String {
    format_with(amount, &PRICE_FORMAT)
}

pub fn format_rate(amount: f64) -> String {
    format_with(amount, &RATE_FORMAT)
}

pub fn format_volume(volume: f64) -> String {
    format_with(volume, &VOLUME_FORMAT)
}

/// The number in a typed text, whatever separators came with it; `None`
/// while nothing is typed.
pub fn volume_of_text(text: &str) -> Option<f64> {
    let kept = text.chars().filter(char::is_ascii_digit);
    let digits = kept.collect::<String>();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<f64>().ok()
}

pub fn clamp_volume(volume: f64) -> f64 {
    let at_least_zero = volume.max(0.0);
    at_least_zero.min(MAX_VOLUME)
}

pub fn cost_of(plan: &Plan, volume: f64) -> f64 {
    let over = volume - plan.included_requests;
    let billable = over.max(0.0);
    let thousands = billable / 1_000.0;
    let overage = thousands * plan.price_per_thousand;
    plan.base_price + overage
}

/// The plan that costs the least for this volume. A tie goes to the
/// smaller plan.
pub fn cheapest_plan_at(volume: f64) -> &'static Plan {
    let mut cheapest = &PLANS[0];
    let mut lowest = cost_of(cheapest, volume);
    for plan in PLANS {
        let cost = cost_of(plan, volume);
        if cost < lowest {
            cheapest = plan;
            lowest = cost;
        }
    }
    cheapest
}

/// Where a volume sits on the track: on a stop, or between two stops on a
/// log scale.
pub fn position_of(volume: f64) -> f64 {
    if volume <= FIRST_STOP {
        return 0.0;
    }
    for (index, pair) in STOPS.windows(2).enumerate() {
        let low = pair[0];
        let high = pair[1];
        if volume <= high {
            let covered_ratio = volume / low;
            let covered = covered_ratio.ln();
            let span_ratio = high / low;
            let span = span_ratio.ln();
            let along = covered / span;
            return index as f64 + along;
        }
    }
    LAST_POSITION as f64
}

pub fn volume_at(position: f64) -> f64 {
    let index = position.round();
    let at_least_first = index.max(0.0);
    let bounded = at_least_first.min(LAST_POSITION as f64);
    STOPS[bounded as usize]
}

pub fn share_of(position: f64) -> f64 {
    position / LAST_POSITION as f64
}

/// The arrow keys go from stop to stop, starting from any typed volume.
pub fn stop_above(volume: f64) -> f64 {
    let mut stops = STOPS.iter().copied();
    let stop = stops.find(|candidate| *candidate > volume);
    let Some(stop) = stop else {
        return MAX_VOLUME;
    };
    stop
}

/// Under the first stop there is nowhere lower to go, so a typed 300 stays
/// 300 instead of rising to it.
pub fn stop_below(volume: f64) -> f64 {
    let stops = STOPS.iter().copied();
    let mut lower = stops.filter(|candidate| *candidate < volume);
    let stop = lower.next_back();
    let Some(stop) = stop else {
        return volume;
    };
    stop
}

/// The smallest volume past `low` where the cheapest plan is no longer the
/// one at `low`.
fn first_volume_of_change(low: f64, high: f64) -> f64 {
    let before = cheapest_plan_at(low);
    let mut below = low;
    let mut above = high;
    while above - below > 1.0 {
        let sum = below + above;
        let half = sum / 2.0;
        let middle = half.floor();
        let plan = cheapest_plan_at(middle);
        if plan.id == before.id {
            below = middle;
        } else {
            above = middle;
        }
    }
    above
}

fn notches_of() -> Vec<Notch> {
    let mut notches = Vec::new();
    for pair in STOPS.windows(2) {
        let low = pair[0];
        let high = pair[1];
        let low_plan = cheapest_plan_at(low);
        let high_plan = cheapest_plan_at(high);
        if low_plan.id == high_plan.id {
            continue;
        }
        let volume = first_volume_of_change(low, high);
        let position = position_of(volume);
        notches.push(Notch {
            volume,
            position,
            plan: high_plan,
        });
    }
    notches
}

fn zones_of(notches: &[Notch]) -> Vec<Zone> {
    let mut zones = Vec::new();
    let mut from = 0.0;
    let mut plan = cheapest_plan_at(FIRST_STOP);
    for notch in notches {
        zones.push(Zone {
            plan,
            from,
            to: notch.position,
        });
        from = notch.position;
        plan = notch.plan;
    }
    zones.push(Zone {
        plan,
        from,
        to: LAST_POSITION as f64,
    });
    zones
}

static NOTCHES: OnceLock<Vec<Notch>> = OnceLock::new();

static ZONES: OnceLock<Vec<Zone>> = OnceLock::new();

/// The prices are fixed, so the places where the cheapest plan changes are
/// worked out once.
pub fn notches() -> &'static [Notch] {
    NOTCHES.get_or_init(notches_of)
}

pub fn zones() -> &'static [Zone] {
    let notches = notches();
    ZONES.get_or_init(|| zones_of(notches))
}
