#![allow(dead_code, reason = "each chart uses only some of the scale helpers")]

use super::format::{js_number, js_round};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain {
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub ticks: Vec<f64>,
}

impl Scale {
    pub fn domain(&self) -> Domain {
        Domain {
            min: self.min,
            max: self.max,
        }
    }
}

const NICE_FACTORS: [f64; 4] = [1.0, 2.0, 5.0, 10.0];

const EMPTY_DOMAIN: Domain = Domain { min: 0.0, max: 0.0 };

pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let at_least_min = value.max(min);
    at_least_min.min(max)
}

pub fn clamp_index(value: usize, min: usize, max: usize) -> usize {
    let at_least_min = value.max(min);
    at_least_min.min(max)
}

pub fn lerp(from: f64, to: f64, amount: f64) -> f64 {
    let span = to - from;
    from + span * amount
}

pub fn sum_of(values: &[f64]) -> f64 {
    let mut total = 0.0;
    for value in values {
        total += value;
    }
    total
}

pub fn extent_of(values: &[f64]) -> Domain {
    let Some(first) = values.first() else {
        return EMPTY_DOMAIN;
    };
    let mut min = *first;
    let mut max = *first;
    for value in values {
        min = min.min(*value);
        max = max.max(*value);
    }
    Domain { min, max }
}

pub fn with_zero(domain: Domain) -> Domain {
    let min = domain.min.min(0.0);
    let max = domain.max.max(0.0);
    Domain { min, max }
}

pub fn ratio_of(value: f64, domain: Domain) -> f64 {
    let span = domain.max - domain.min;
    if span == 0.0 {
        return 0.0;
    }
    let offset = value - domain.min;
    offset / span
}

fn span_of(domain: Domain) -> f64 {
    let span = domain.max - domain.min;
    if span > 0.0 {
        return span;
    }
    let size = domain.max.abs();
    size.max(1.0)
}

fn nice_step_of(rough_step: f64) -> f64 {
    let logarithm = rough_step.log10();
    let exponent = logarithm.floor();
    let magnitude = 10f64.powf(exponent);
    let factor = NICE_FACTORS.iter().find(|candidate| {
        let candidate_step = *candidate * magnitude;
        candidate_step >= rough_step
    });
    let safe_factor = factor.copied().unwrap_or(10.0);
    safe_factor * magnitude
}

fn decimals_of(step: f64) -> f64 {
    let logarithm = step.log10();
    let exponent = logarithm.floor();
    let decimals = -exponent;
    decimals.max(0.0)
}

fn rounded_to(value: f64, decimals: f64) -> f64 {
    let factor = 10f64.powf(decimals);
    let scaled = js_round(value * factor);
    let rounded = scaled / factor;
    rounded + 0.0
}

pub fn nice_scale_of(domain: Domain, max_lines: f64) -> Scale {
    let span = span_of(domain);
    let rough_step = span / max_lines;
    let step = nice_step_of(rough_step);
    let decimals = decimals_of(step);
    let steps_below = (domain.min / step).floor();
    let lowest = steps_below * step;
    let highest_wanted = domain.max.max(lowest + step);
    let steps_above = (highest_wanted / step).ceil();
    let line_count = steps_above - steps_below;
    let tick_count = line_count as usize + 1;
    let ticks: Vec<f64> = (0..tick_count)
        .map(|index| {
            let tick = lowest + index as f64 * step;
            rounded_to(tick, decimals)
        })
        .collect();
    let min = ticks.first().copied().unwrap_or(0.0);
    let max = ticks.last().copied().unwrap_or(0.0);
    Scale {
        min,
        max,
        step,
        ticks,
    }
}

pub fn column_center_of(index: usize, count: usize) -> f64 {
    let center = index as f64 + 0.5;
    center / count as f64
}

pub fn column_index_at(ratio: f64, count: usize) -> usize {
    let raw_index = (ratio * count as f64).floor();
    let last_index = count.saturating_sub(1);
    let clamped = clamp(raw_index, 0.0, last_index as f64);
    clamped as usize
}

pub fn percent_of(share: f64) -> String {
    let percent = share * 100.0;
    let text = js_number(percent);
    format!("{text}%")
}

pub fn positions_to(from: usize, to: usize) -> Vec<usize> {
    if to >= from {
        return (from + 1..=to).collect();
    }
    (to..from).rev().collect()
}
