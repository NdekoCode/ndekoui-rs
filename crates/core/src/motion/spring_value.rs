//! A number that follows its target on a spring, as motion's `useSpring`
//! does with `FollowAnimation`: a new target steers the running spring from
//! where it is, at the speed it has. Times are in milliseconds.
//!
//! Ported from `motion-dom` 14.9.1, MIT License, Copyright (c) 2024 Motion
//! B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use super::spring::{Spring, SpringOptions};

/// How near its target, and how slow, a following spring stops when its
/// options do not say.
const REST_DELTA: f64 = 0.001;
const REST_SPEED: f64 = 0.01;

/// A number on a spring. A flavour calls `tick` at each frame while
/// `is_moving`, and draws `current`.
#[derive(Clone, Debug, PartialEq)]
pub struct SpringValue {
    options: SpringOptions,
    current: f64,
    run: Option<Run>,
    /// A target set since the last tick, which the next one steers to.
    next_target: Option<f64>,
}

/// The spring that runs, and when it started.
#[derive(Clone, Debug, PartialEq)]
struct Run {
    spring: Spring,
    started_at: f64,
}

impl SpringValue {
    /// A number that rests at `value`.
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
            current: value,
            run: None,
            next_target: None,
        }
    }

    pub fn current(&self) -> f64 {
        self.current
    }

    pub fn is_moving(&self) -> bool {
        self.run.is_some()
    }

    /// Sends the number to `target`, from rest or from where it moves.
    pub fn aim(&mut self, target: f64, now: f64) {
        if self.is_moving() {
            self.next_target = Some(target);
            return;
        }
        if self.current == target {
            return;
        }
        self.start(target, 0.0, now);
    }

    /// Puts the number at `value`, at rest.
    pub fn jump(&mut self, value: f64) {
        self.current = value;
        self.run = None;
        self.next_target = None;
    }

    /// Moves the number to where its spring is at `now`.
    pub fn tick(&mut self, now: f64) {
        let Some(run) = &self.run else {
            return;
        };
        let elapsed = now - run.started_at;
        let time = elapsed.max(0.0);
        let sample = run.spring.sample(time);
        let velocity = run.spring.velocity(time);
        self.current = sample.value;
        if let Some(target) = self.next_target.take() {
            self.start(target, velocity, now);
            return;
        }
        if sample.is_done {
            self.run = None;
        }
    }

    fn start(&mut self, target: f64, velocity: f64, now: f64) {
        let spring = Spring::new(&self.options, self.current, target, velocity);
        let run = Run {
            spring,
            started_at: now,
        };
        self.run = Some(run);
    }
}

#[cfg(test)]
mod tests {
    use super::{SpringOptions, SpringValue};

    #[test]
    fn follows_its_target_and_rests_on_it() {
        let options = SpringOptions::timed(1.0, 0.0);
        let mut value = SpringValue::new(0.0, options);
        value.aim(100.0, 0.0);
        value.tick(200.0);
        let early = value.current();
        assert!(early > 0.0);
        assert!(early < 100.0);
        value.tick(1000.0);
        assert_eq!(value.current(), 100.0);
        assert!(!value.is_moving());
    }

    #[test]
    fn steers_from_where_it_is() {
        let options = SpringOptions::physical(280.0, 18.0, 0.3);
        let mut value = SpringValue::new(0.0, options);
        value.aim(10.0, 0.0);
        value.tick(50.0);
        let reached = value.current();
        value.aim(0.0, 55.0);
        value.tick(60.0);
        assert!(value.current() >= reached);
        assert!(value.is_moving());
        value.tick(5000.0);
        assert_eq!(value.current(), 0.0);
    }
}
