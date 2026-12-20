//! A value that follows another on a spring, as motion's `useSpring`: each
//! new target steers the running spring from where it is, with the speed it
//! has.
//!
//! Ported from `motion-dom` 14.9.1 (`animation/FollowAnimation.mjs` and
//! `value/utils/follow.mjs`), MIT License, Copyright (c) 2024 Motion B.V.
//! THIRD_PARTY_NOTICES.md holds the full notice.

use super::spring::{Spring, SpringOptions};

/// When a follower is done, unless its options say otherwise.
const REST_DELTA: f64 = 0.001;
const REST_SPEED: f64 = 0.01;
/// A spring whose first frame comes later than this, in milliseconds,
/// starts at that frame.
const MAX_START_DELAY: f64 = 40.0;

/// A value on a spring towards its latest target. Times are in
/// milliseconds, on the clock of the animation frames.
#[derive(Clone, Copy, Debug)]
pub struct SpringFollow {
    options: SpringOptions,
    value: f64,
    run: Option<Run>,
}

/// The move a follower plays.
#[derive(Clone, Copy, Debug)]
struct Run {
    spring: Spring,
    started_at: f64,
    /// The speed the spring was given, which it has until time passes.
    start_velocity: f64,
    has_ticked: bool,
    /// A target set since the last frame, taken at the next one.
    next_target: Option<f64>,
}

impl Run {
    fn new(options: &SpringOptions, from: f64, to: f64, velocity: f64, now: f64) -> Self {
        let spring = Spring::new(options, from, to, velocity);
        Self {
            spring,
            started_at: now,
            start_velocity: velocity,
            has_ticked: false,
            next_target: None,
        }
    }

    fn velocity_at(&self, elapsed: f64) -> f64 {
        if elapsed <= 0.0 {
            return self.start_velocity;
        }
        self.spring.velocity(elapsed)
    }
}

impl SpringFollow {
    /// A follower at rest on `value`.
    pub fn new(value: f64, options: SpringOptions) -> Self {
        let rest_delta = options.rest_delta.or(Some(REST_DELTA));
        let rest_speed = options.rest_speed.or(Some(REST_SPEED));
        let options = SpringOptions {
            rest_delta,
            rest_speed,
            ..options
        };
        Self {
            options,
            value,
            run: None,
        }
    }

    /// Whether the value still moves, and needs a `tick` at the next frame.
    pub fn is_moving(&self) -> bool {
        self.run.is_some()
    }

    /// Heads for `target`, set at `now`.
    pub fn aim(&mut self, target: f64, now: f64) {
        if let Some(run) = &mut self.run {
            run.next_target = Some(target);
            return;
        }
        let is_there = self.value == target;
        if is_there {
            return;
        }
        let run = Run::new(&self.options, self.value, target, 0.0, now);
        self.run = Some(run);
    }

    /// The value at the frame of `now`.
    pub fn tick(&mut self, now: f64) -> f64 {
        let Some(mut run) = self.run.take() else {
            return self.value;
        };
        if !run.has_ticked {
            run.started_at = start_time_of(run.started_at, now);
            run.has_ticked = true;
        }
        let since_start = now - run.started_at;
        let elapsed = since_start.round().max(0.0);
        let sample = run.spring.sample(elapsed);
        self.value = sample.value;
        if let Some(target) = run.next_target {
            let velocity = run.velocity_at(elapsed);
            let mut steered = Run::new(&self.options, sample.value, target, velocity, now);
            steered.has_ticked = true;
            self.run = Some(steered);
            return self.value;
        }
        if !sample.is_done {
            self.run = Some(run);
        }
        self.value
    }
}

/// When a spring asked for at `started_at` starts, its first frame coming
/// at `now`.
fn start_time_of(started_at: f64, now: f64) -> f64 {
    let lag = now - started_at;
    if lag > MAX_START_DELAY {
        return now;
    }
    started_at
}
