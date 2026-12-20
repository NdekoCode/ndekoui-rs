use super::spring::{Spring, SpringSample};
use super::transition::{CubicBezier, MILLISECONDS_PER_SECOND, Transition};

const VELOCITY_WINDOW: f64 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueVelocity {
    current: f64,
    updated_at: f64,
    previous: Option<f64>,
    previous_at: f64,
}

impl ValueVelocity {
    pub fn new(value: f64, time: f64) -> Self {
        Self {
            current: value,
            updated_at: time,
            previous: None,
            previous_at: time,
        }
    }

    pub fn current(&self) -> f64 {
        self.current
    }

    pub fn set(&mut self, value: f64, time: f64) {
        let is_new_frame = self.updated_at != time;
        if is_new_frame {
            self.previous = Some(self.current);
            self.previous_at = self.updated_at;
        }
        self.current = value;
        self.updated_at = time;
    }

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    to: f64,
    path: GlidePath,
    duration: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum GlidePath {
    Instant,
    Tween { from: f64, ease: CubicBezier },
    Spring(Spring),
}

impl Glide {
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

    pub fn duration(&self) -> f64 {
        self.duration
    }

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
