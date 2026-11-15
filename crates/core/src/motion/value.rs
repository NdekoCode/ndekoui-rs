//! A value moved frame by frame on the page's main thread, as motion's
//! `MotionValue` and `JSAnimation` move the `x` and `y` of a drag: the
//! speed of the value, measured from its last changes, and a transition
//! played from where the value is with that speed.
//!
//! Ported from `motion-dom` 14.9.1 (`value/index.mjs` and
//! `animation/JSAnimation.mjs`), MIT License, Copyright (c) 2024 Motion
//! B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use super::spring::{Spring, SpringSample};
use super::transition::{CubicBezier, MILLISECONDS_PER_SECOND, Transition};

/// How recent a value's last change must be, in milliseconds, to give it a
/// speed, as motion's `MAX_VELOCITY_DELTA`.
const VELOCITY_WINDOW: f64 = 30.0;

/// How fast a value moves, as motion's `MotionValue` measures it: from its
/// last change and the last change of an earlier frame, while the last is
/// under 30 ms old.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueVelocity {
    current: f64,
    updated_at: f64,
    previous: Option<f64>,
    previous_at: f64,
}

impl ValueVelocity {
    /// A value that is `value` from `time` on, in milliseconds.
    pub fn new(value: f64, time: f64) -> Self {
        Self {
            current: value,
            updated_at: time,
            previous: None,
            previous_at: time,
        }
    }

    /// The value as last set.
    pub fn current(&self) -> f64 {
        self.current
    }

    /// Sets the value at `time`, in milliseconds. The changes of one frame
    /// share its time, and the speed reads the last of them.
    pub fn set(&mut self, value: f64, time: f64) {
        let is_new_frame = self.updated_at != time;
        if is_new_frame {
            self.previous = Some(self.current);
            self.previous_at = self.updated_at;
        }
        self.current = value;
        self.updated_at = time;
    }

    /// How fast the value moves at `time`, in units per second.
    pub fn velocity(&self, time: f64) -> f64 {
        let Some(previous) = self.previous else {
            return 0.0;
        };
        let age = time - self.updated_at;
        let is_stale = age > VELOCITY_WINDOW;
        if is_stale {
            return 0.0;
        }
        let gap = self.updated_at - self.previous_at;
        let span = gap.min(VELOCITY_WINDOW);
        if span == 0.0 {
            return 0.0;
        }
        let change = self.current - previous;
        let frames_per_second = MILLISECONDS_PER_SECOND / span;
        change * frames_per_second
    }
}

/// A value moving to a target as motion's `JSAnimation` moves it, sampled
/// once a frame: at once, along an easing for a tween's duration, or on a
/// spring that starts with the value's speed. The time of a sample is
/// rounded to the millisecond, as motion rounds the time of a frame, and
/// the value lands on its target once the glide has lasted its duration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    to: f64,
    path: GlidePath,
    /// Infinite for a spring that still moves after 20 s.
    duration: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum GlidePath {
    Instant,
    Tween { from: f64, ease: CubicBezier },
    Spring(Spring),
}

impl Glide {
    /// The glide from `from` to `to` that `transition` describes, for a
    /// value moving at `velocity` units per second.
    pub fn new(transition: &Transition, from: f64, to: f64, velocity: f64) -> Self {
        match transition {
            Transition::Instant => Self {
                to,
                path: GlidePath::Instant,
                duration: 0.0,
            },
            Transition::Tween { duration, ease } => {
                let milliseconds = duration * MILLISECONDS_PER_SECOND;
                let path = GlidePath::Tween { from, ease: *ease };
                Self {
                    to,
                    path,
                    duration: milliseconds,
                }
            }
            Transition::Spring(options) => {
                let spring = Spring::new(options, from, to, velocity);
                let settle_time = spring.settle_time();
                let duration = settle_time.unwrap_or(f64::INFINITY);
                let path = GlidePath::Spring(spring);
                Self { to, path, duration }
            }
        }
    }

    /// How long the glide lasts, in milliseconds: infinite for a spring
    /// that still moves after 20 s.
    pub fn duration(&self) -> f64 {
        self.duration
    }

    /// Where the value is `elapsed` milliseconds in, and whether the glide
    /// is over.
    pub fn sample(&self, elapsed: f64) -> SpringSample {
        let rounded = elapsed.round();
        let time = rounded.max(0.0);
        let is_measured = self.duration.is_finite();
        let has_lasted = time >= self.duration;
        let is_over = is_measured && has_lasted;
        if is_over {
            return SpringSample {
                value: self.to,
                is_done: true,
            };
        }
        match self.path {
            GlidePath::Instant => SpringSample {
                value: self.to,
                is_done: true,
            },
            GlidePath::Tween { from, ease } => {
                let progress = time / self.duration;
                let eased = ease.ease(progress);
                let span = self.to - from;
                let moved = span * eased;
                SpringSample {
                    value: from + moved,
                    is_done: false,
                }
            }
            GlidePath::Spring(spring) => {
                let sample = spring.sample(time);
                let is_done = !is_measured && sample.is_done;
                SpringSample {
                    value: sample.value,
                    is_done,
                }
            }
        }
    }
}
