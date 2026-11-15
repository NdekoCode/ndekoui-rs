//! Transitions as motion takes them: at once, a tween along a cubic Bézier,
//! or a spring. CSS plays each with a duration and a timing function. A
//! spring's timing function is the `linear()` curve motion hands the browser
//! for it, sampled the same way, so CSS and motion draw the same movement.
//!
//! Ported from `motion-dom` 14.9.1, MIT License, Copyright (c) 2024 Motion
//! B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use super::spring::{MAX_SETTLE_TIME, Spring, SpringOptions};

/// The scale motion samples a spring on to turn it into an easing.
const EASING_SCALE: f64 = 100.0;
/// One `linear()` point every this many milliseconds.
const LINEAR_RESOLUTION: f64 = 10.0;
/// A `linear()` curve has at least its two ends.
const MIN_LINEAR_POINTS: f64 = 2.0;
/// `linear()` points keep four decimal places.
const POINT_PRECISION: f64 = 10_000.0;
/// CSS durations keep three decimal places of a millisecond.
const DURATION_PRECISION: f64 = 1000.0;
pub(super) const MILLISECONDS_PER_SECOND: f64 = 1000.0;
/// The timing function of a change that lands at once.
const LINEAR: &str = "linear";
/// What motion hands the browser for a spring where `linear()` is missing.
const EASE_OUT: &str = "ease-out";
/// What separates the entries of one `transition`.
const ENTRY_SEPARATOR: &str = ", ";
/// How close the curve's x must come to the progress, squared, as motion
/// asks.
const BEZIER_PRECISION: f64 = 1e-28;
/// How many Newton steps motion takes at most.
const BEZIER_MAX_STEPS: u32 = 40;
/// The step motion measures the curve's slope over.
const BEZIER_SLOPE_STEP: f64 = 1e-7;

/// A cubic Bézier easing, as motion's four-number `ease` and CSS's
/// `cubic-bezier()` give it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

impl CubicBezier {
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self { x1, y1, x2, y2 }
    }

    /// The easing as motion writes it for the browser:
    /// `cubic-bezier(0.23, 1, 0.32, 1)`.
    pub fn css(&self) -> String {
        let Self { x1, y1, x2, y2 } = *self;
        format!("cubic-bezier({x1}, {y1}, {x2}, {y2})")
    }

    /// The eased progress at `progress`, as motion's `cubicBezier` finds
    /// it: Newton steps on the curve's x, kept inside a bracket that halves
    /// where a step would leave it.
    pub fn ease(&self, progress: f64) -> f64 {
        let is_linear = self.x1 == self.y1 && self.x2 == self.y2;
        if is_linear {
            return progress;
        }
        let mut lower = 0.0;
        let mut upper = 1.0;
        let mut time = progress;
        let mut iteration = 0;
        loop {
            let is_inside = time >= lower && time <= upper;
            if !is_inside {
                time = (lower + upper) / 2.0;
            }
            let gap = bezier_at(time, self.x1, self.x2) - progress;
            let squared = gap * gap;
            let is_close = squared < BEZIER_PRECISION;
            let is_last = iteration == BEZIER_MAX_STEPS;
            if is_close || is_last {
                break;
            }
            if gap > 0.0 {
                upper = time;
            } else {
                lower = time;
            }
            let ahead = time + BEZIER_SLOPE_STEP;
            let gap_ahead = bezier_at(ahead, self.x1, self.x2) - progress - gap;
            let shift = gap * BEZIER_SLOPE_STEP;
            time -= shift / gap_ahead;
            iteration += 1;
        }
        bezier_at(time, self.y1, self.y2)
    }
}

/// One coordinate of the curve at `time`, from the control points' same
/// coordinates, in the Bernstein form motion writes: exactly 0 at 0 and 1
/// at 1.
fn bezier_at(time: f64, first: f64, second: f64) -> f64 {
    let rest = 1.0 - time;
    let weighted = rest * first + time * second;
    let tripled = 3.0 * rest;
    let inner = tripled * weighted + time * time;
    time * inner
}

/// How a value moves to its next look, as motion's `Transition`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Transition {
    /// The change lands at once, as `{ duration: 0 }`.
    Instant,
    /// `duration` seconds along `ease`, as `{ duration, ease }`.
    Tween { duration: f64, ease: CubicBezier },
    /// A spring, as `{ type: 'spring', ... }`.
    Spring(SpringOptions),
}

impl Transition {
    /// `duration` seconds along `ease`.
    pub const fn tween(duration: f64, ease: CubicBezier) -> Self {
        Self::Tween { duration, ease }
    }

    /// A spring that moves for `duration` seconds with `bounce`, as
    /// `{ type: 'spring', duration, bounce }`.
    pub const fn spring(duration: f64, bounce: f64) -> Self {
        let options = SpringOptions::timed(duration, bounce);
        Self::Spring(options)
    }

    /// What CSS needs to play the transition.
    pub fn css_timing(&self) -> CssTiming {
        match self {
            Self::Instant => instant_timing(),
            Self::Tween { duration, ease } => tween_timing(*duration, ease),
            Self::Spring(options) => spring_timing(options),
        }
    }

    /// What CSS plays where `linear()` is missing, before Chrome 113,
    /// Firefox 112 and Safari 17.2: a spring eases out for as long as it
    /// moves, as motion falls back for the browser. The other transitions
    /// need none.
    pub fn css_fallback_timing(&self) -> Option<CssTiming> {
        let Self::Spring(options) = self else {
            return None;
        };
        let timing = spring_fallback_timing(options);
        Some(timing)
    }

    /// How long CSS plays the transition, in milliseconds.
    pub fn milliseconds(&self) -> f64 {
        match self {
            Self::Instant => 0.0,
            Self::Tween { duration, .. } => duration * MILLISECONDS_PER_SECOND,
            Self::Spring(options) => spring_milliseconds(options),
        }
    }
}

/// What CSS needs to play a transition, as `transition-duration` and
/// `transition-timing-function` take it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssTiming {
    /// Such as `300ms`.
    pub duration: String,
    /// `cubic-bezier(…)` for a tween, `linear(…)` for a spring, or `linear`
    /// for a change that lands at once.
    pub easing: String,
}

impl CssTiming {
    /// The `transition` entry for `property`, such as
    /// `opacity 200ms cubic-bezier(0.23, 1, 0.32, 1)`.
    pub fn transition(&self, property: &str) -> String {
        let duration = &self.duration;
        let easing = &self.easing;
        format!("{property} {duration} {easing}")
    }
}

/// `transition` for `properties`, each starting `delay` seconds late, as
/// motion's `delay`. A spring first gives its fallback, which an engine that
/// reads `linear()` replaces with the next declaration.
pub(super) fn transition_declarations(
    properties: &[&str],
    transition: &Transition,
    delay: f64,
) -> Vec<String> {
    let mut declarations = Vec::new();
    let fallback = transition.css_fallback_timing();
    if let Some(timing) = fallback {
        let declaration = transition_declaration(properties, &timing, delay);
        declarations.push(declaration);
    }
    let timing = transition.css_timing();
    let declaration = transition_declaration(properties, &timing, delay);
    declarations.push(declaration);
    declarations
}

fn transition_declaration(properties: &[&str], timing: &CssTiming, delay: f64) -> String {
    let delay_text = delay_text(delay);
    let mut entries = Vec::new();
    for property in properties {
        let entry = timing.transition(property);
        let delayed = format!("{entry}{delay_text}");
        entries.push(delayed);
    }
    let joined = entries.join(ENTRY_SEPARATOR);
    format!("transition:{joined}")
}

/// ` 70ms` for a delay of 0.07 seconds, as the last part of a `transition`
/// entry. Nothing without a delay, so such an entry reads as before.
fn delay_text(delay: f64) -> String {
    let has_delay = delay != 0.0;
    if !has_delay {
        return String::new();
    }
    let milliseconds = delay * MILLISECONDS_PER_SECOND;
    let duration = css_milliseconds(milliseconds);
    format!(" {duration}")
}

fn instant_timing() -> CssTiming {
    CssTiming {
        duration: css_milliseconds(0.0),
        easing: LINEAR.to_string(),
    }
}

fn tween_timing(duration: f64, ease: &CubicBezier) -> CssTiming {
    let milliseconds = duration * MILLISECONDS_PER_SECOND;
    CssTiming {
        duration: css_milliseconds(milliseconds),
        easing: ease.css(),
    }
}

/// A spring as motion hands it to the browser: sampled from 0 to 100 for as
/// long as it moves, at most 20 s, then written as a `linear()` curve.
fn spring_timing(options: &SpringOptions) -> CssTiming {
    let spring = easing_spring(options);
    let duration = css_duration(&spring);
    let easing = linear_easing(&spring, duration);
    CssTiming {
        duration: css_milliseconds(duration),
        easing,
    }
}

/// The spring motion samples for the browser: from 0 to 100, from rest.
fn easing_spring(options: &SpringOptions) -> Spring {
    Spring::new(options, 0.0, EASING_SCALE, 0.0)
}

/// How long CSS plays a spring, in milliseconds: until it settles, at most
/// 20 s.
fn css_duration(spring: &Spring) -> f64 {
    let settle_time = spring.settle_time();
    settle_time.unwrap_or(MAX_SETTLE_TIME)
}

fn spring_milliseconds(options: &SpringOptions) -> f64 {
    let spring = easing_spring(options);
    css_duration(&spring)
}

/// A spring's duration with `ease-out`.
fn spring_fallback_timing(options: &SpringOptions) -> CssTiming {
    let milliseconds = spring_milliseconds(options);
    CssTiming {
        duration: css_milliseconds(milliseconds),
        easing: EASE_OUT.to_string(),
    }
}

/// CSS's `linear()` through the spring's progress, one point every 10 ms of
/// `duration`, as motion's `generateLinearEasing` writes it.
fn linear_easing(spring: &Spring, duration: f64) -> String {
    let count = point_count(duration);
    let last = (count - 1) as f64;
    let mut points = Vec::with_capacity(count);
    for index in 0..count {
        let progress = index as f64 / last;
        let time = duration * progress;
        let sample = spring.sample(time);
        let value = sample.value / EASING_SCALE;
        let point = linear_point(value);
        points.push(point);
    }
    let joined = points.join(", ");
    format!("linear({joined})")
}

/// How many points the curve of `duration` milliseconds takes.
fn point_count(duration: f64) -> usize {
    let steps = duration / LINEAR_RESOLUTION;
    let rounded = js_round(steps);
    let count = rounded.max(MIN_LINEAR_POINTS);
    count as usize
}

/// A point of the curve, rounded to four places and printed as JavaScript
/// prints it.
fn linear_point(value: f64) -> String {
    let scaled = value * POINT_PRECISION;
    let rounded = js_round(scaled) / POINT_PRECISION;
    js_number(rounded)
}

/// `Math.round`: a half goes up, toward positive infinity.
fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    let fraction = value - floor;
    let goes_up = fraction >= 0.5;
    if goes_up {
        return floor + 1.0;
    }
    floor
}

/// Below this magnitude, and from the next one on, JavaScript prints a
/// number with an exponent.
const SMALLEST_PLAIN_NUMBER: f64 = 1e-6;
const LARGEST_PLAIN_NUMBER: f64 = 1e21;

/// A number as JavaScript prints it: the shortest form that reads back the
/// same, 0 for -0, and an exponent below a millionth and from 1e21 on.
pub(super) fn js_number(value: f64) -> String {
    let is_zero = value == 0.0;
    if is_zero {
        return "0".to_string();
    }
    let is_infinite = value.is_infinite();
    if is_infinite {
        return infinity_of(value);
    }
    let magnitude = value.abs();
    let is_tiny = magnitude < SMALLEST_PLAIN_NUMBER;
    if is_tiny {
        return format!("{value:e}");
    }
    let is_huge = magnitude >= LARGEST_PLAIN_NUMBER;
    if is_huge {
        let written = format!("{value:e}");
        return written.replace('e', "e+");
    }
    format!("{value}")
}

fn infinity_of(value: f64) -> String {
    let is_negative = value < 0.0;
    if is_negative {
        return "-Infinity".to_string();
    }
    "Infinity".to_string()
}

/// A duration as CSS takes it, to a thousandth of a millisecond: `300ms`.
fn css_milliseconds(milliseconds: f64) -> String {
    let scaled = milliseconds * DURATION_PRECISION;
    let rounded = scaled.round() / DURATION_PRECISION;
    format!("{rounded}ms")
}
