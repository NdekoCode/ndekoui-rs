use std::f64::consts::{FRAC_PI_2, PI, TAU};

use ndekoui_gpui::prelude::*;

use super::canvas::Spoke;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SoundRingSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingSpec {
    pub px: f64,
    pub bars: usize,
    pub inner: f64,
    pub length: f64,
    pub width: f64,
}

pub fn ring_spec_of(size: SoundRingSize) -> RingSpec {
    match size {
        SoundRingSize::Sm => RingSpec {
            px: 20.0,
            bars: 24,
            inner: 6.0,
            length: 4.0,
            width: 1.0,
        },
        SoundRingSize::Md => RingSpec {
            px: 40.0,
            bars: 24,
            inner: 12.0,
            length: 8.0,
            width: 2.0,
        },
        SoundRingSize::Lg => RingSpec {
            px: 96.0,
            bars: 32,
            inner: 28.8,
            length: 19.2,
            width: 4.0,
        },
    }
}

const LAP_MS: f64 = 1800.0;

const REST_SCALE: f64 = 0.22;

const REST_OPACITY: f64 = 0.32;

const REACH_BARS: f64 = 5.0;

const PEAK_LIFT: f64 = 0.88;

const ECHO_LIFT: f64 = 0.36;

const ECHO_SHARE_OF_LAP: f64 = 0.5;

const STILL_PEAK_SHARE: f64 = 0.15;

fn wrapped_gap(first: f64, second: f64, bars: f64) -> f64 {
    let difference = (first - second).abs();
    let gap = difference % bars;
    let other = bars - gap;
    gap.min(other)
}

fn hump_of(distance: f64) -> f64 {
    if distance >= REACH_BARS {
        return 0.0;
    }
    let share = distance / REACH_BARS;
    let angle = PI * share;
    let cosine = angle.cos();
    let lifted = 1.0 + cosine;
    lifted / 2.0
}

fn lift_at(place: f64, bars: f64) -> f64 {
    let echo_offset = bars * ECHO_SHARE_OF_LAP;
    let echo_center = REACH_BARS + echo_offset;
    let peak_gap = wrapped_gap(place, REACH_BARS, bars);
    let echo_gap = wrapped_gap(place, echo_center, bars);
    let peak_hump = hump_of(peak_gap);
    let echo_hump = hump_of(echo_gap);
    let peak = PEAK_LIFT * peak_hump;
    let echo = ECHO_LIFT * echo_hump;
    let total = peak + echo;
    total.min(1.0)
}

fn lifted_from(rest: f64, lift: f64) -> f64 {
    let span = 1.0 - rest;
    let climb = span * lift;
    rest + climb
}

/// A bar of the ring: where it starts and ends on its ray, and how strong it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingBar {
    pub spoke: Spoke,
    pub opacity: f64,
}

fn angle_of(index: usize, bars: usize) -> f64 {
    let share = index as f64 / bars as f64;
    share * TAU - FRAC_PI_2
}

/// The round ends of the line are part of the length of the bar.
pub fn ring_bar_of(index: usize, spec: RingSpec, lift: f64) -> RingBar {
    let scale = lifted_from(REST_SCALE, lift);
    let opacity = lifted_from(REST_OPACITY, lift);
    let half_width = spec.width / 2.0;
    let from = spec.inner + half_width;
    let reached = spec.inner + spec.length * scale - half_width;
    let spoke = Spoke {
        angle: angle_of(index, spec.bars),
        from,
        to: reached.max(from),
    };
    RingBar { spoke, opacity }
}

fn lap_delay_of(index: usize, bars: usize) -> f64 {
    let share = index as f64 / bars as f64;
    share * LAP_MS
}

/// The lift of a bar at a moment of the laps. A bar waits for its delay before it moves.
pub fn lap_lift_of(index: usize, bars: usize, lap: f64) -> f64 {
    let elapsed = lap - lap_delay_of(index, bars);
    let is_waiting = elapsed < 0.0;
    if is_waiting {
        return 0.0;
    }
    let share = (elapsed / LAP_MS).fract();
    let count = bars as f64;
    lift_at(share * count, count)
}

pub fn still_lift_of(index: usize, bars: usize) -> f64 {
    let count = bars as f64;
    let peak_bar = STILL_PEAK_SHARE * count;
    let from_peak = index as f64 - peak_bar;
    let place = REACH_BARS - from_peak;
    lift_at(place, count)
}

pub fn ring_style_of(spec: RingSpec) -> Look {
    let side = px(spec.px as f32);
    Look::new().size(side)
}
