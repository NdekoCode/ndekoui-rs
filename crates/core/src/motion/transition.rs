use super::spring::{MAX_SETTLE_TIME, Spring, SpringOptions};
use crate::js::{js_number, js_round};

const EASING_SCALE: f64 = 100.0;
const LINEAR_RESOLUTION: f64 = 10.0;
const MIN_LINEAR_POINTS: f64 = 2.0;
const POINT_PRECISION: f64 = 10_000.0;
const DURATION_PRECISION: f64 = 1000.0;
pub(super) const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const LINEAR: &str = "linear";
const EASE_OUT: &str = "ease-out";
const ENTRY_SEPARATOR: &str = ", ";
const BEZIER_PRECISION: f64 = 1e-28;
const BEZIER_MAX_STEPS: u32 = 40;
const BEZIER_SLOPE_STEP: f64 = 1e-7;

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

    pub fn css(&self) -> String {
        let Self { x1, y1, x2, y2 } = *self;
        format!("cubic-bezier({x1}, {y1}, {x2}, {y2})")
    }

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

fn bezier_at(time: f64, first: f64, second: f64) -> f64 {
    let rest = 1.0 - time;
    let weighted = rest * first + time * second;
    let tripled = 3.0 * rest;
    let inner = tripled * weighted + time * time;
    time * inner
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Transition {
    Instant,
    Tween { duration: f64, ease: CubicBezier },
    Spring(SpringOptions),
}

impl Transition {
    pub const fn tween(duration: f64, ease: CubicBezier) -> Self {
        Self::Tween { duration, ease }
    }

    pub const fn spring(duration: f64, bounce: f64) -> Self {
        let options = SpringOptions::timed(duration, bounce);
        Self::Spring(options)
    }

    pub fn css_timing(&self) -> CssTiming {
        match self {
            Self::Instant => instant_timing(),
            Self::Tween { duration, ease } => tween_timing(*duration, ease),
            Self::Spring(options) => spring_timing(options),
        }
    }

    pub fn css_fallback_timing(&self) -> Option<CssTiming> {
        let Self::Spring(options) = self else {
            return None;
        };
        let timing = spring_fallback_timing(options);
        Some(timing)
    }

    pub fn milliseconds(&self) -> f64 {
        match self {
            Self::Instant => 0.0,
            Self::Tween { duration, .. } => duration * MILLISECONDS_PER_SECOND,
            Self::Spring(options) => spring_milliseconds(options),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssTiming {
    pub duration: String,
    pub easing: String,
}

impl CssTiming {
    pub fn transition(&self, property: &str) -> String {
        let duration = &self.duration;
        let easing = &self.easing;
        format!("{property} {duration} {easing}")
    }
}

pub(super) fn transition_declarations(
    properties: &[&str],
    transition: &Transition,
    delay: f64,
) -> Vec<String> {
    let mut moves = Vec::new();
    for property in properties {
        moves.push((*property, transition));
    }
    property_transition_declarations(&moves, delay)
}

pub(super) fn property_transition_declarations(
    moves: &[(&str, &Transition)],
    delay: f64,
) -> Vec<String> {
    let mut declarations = Vec::new();
    let mut fallbacks = Vec::new();
    let mut timings = Vec::new();
    let mut has_fallback = false;
    for (property, transition) in moves {
        let timing = transition.css_timing();
        let fallback = transition.css_fallback_timing();
        if fallback.is_some() {
            has_fallback = true;
        }
        let fallback_timing = fallback.unwrap_or_else(|| timing.clone());
        fallbacks.push((*property, fallback_timing));
        timings.push((*property, timing));
    }
    if has_fallback {
        let declaration = transition_declaration(&fallbacks, delay);
        declarations.push(declaration);
    }
    let declaration = transition_declaration(&timings, delay);
    declarations.push(declaration);
    declarations
}

fn transition_declaration(timings: &[(&str, CssTiming)], delay: f64) -> String {
    let delay_text = delay_text(delay);
    let mut entries = Vec::new();
    for (property, timing) in timings {
        let entry = timing.transition(property);
        let delayed = format!("{entry}{delay_text}");
        entries.push(delayed);
    }
    let joined = entries.join(ENTRY_SEPARATOR);
    format!("transition:{joined}")
}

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

fn spring_timing(options: &SpringOptions) -> CssTiming {
    let spring = easing_spring(options);
    let duration = css_duration(&spring);
    let easing = linear_easing(&spring, duration);
    CssTiming {
        duration: css_milliseconds(duration),
        easing,
    }
}

fn easing_spring(options: &SpringOptions) -> Spring {
    Spring::new(options, 0.0, EASING_SCALE, 0.0)
}

fn css_duration(spring: &Spring) -> f64 {
    let settle_time = spring.settle_time();
    settle_time.unwrap_or(MAX_SETTLE_TIME)
}

fn spring_milliseconds(options: &SpringOptions) -> f64 {
    let spring = easing_spring(options);
    css_duration(&spring)
}

fn spring_fallback_timing(options: &SpringOptions) -> CssTiming {
    let milliseconds = spring_milliseconds(options);
    CssTiming {
        duration: css_milliseconds(milliseconds),
        easing: EASE_OUT.to_string(),
    }
}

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

fn point_count(duration: f64) -> usize {
    let steps = duration / LINEAR_RESOLUTION;
    let rounded = js_round(steps);
    let count = rounded.max(MIN_LINEAR_POINTS);
    count as usize
}

fn linear_point(value: f64) -> String {
    let scaled = value * POINT_PRECISION;
    let rounded = js_round(scaled) / POINT_PRECISION;
    js_number(rounded)
}

fn css_milliseconds(milliseconds: f64) -> String {
    let scaled = milliseconds * DURATION_PRECISION;
    let rounded = scaled.round() / DURATION_PRECISION;
    format!("{rounded}ms")
}
