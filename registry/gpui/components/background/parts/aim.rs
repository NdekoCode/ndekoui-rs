use gpui::{Point, Size, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Glide, Pace};

const WALK_CURVE: Curve = Curve::Bezier(0.45, 0.0, 0.55, 1.0);

/// A place in shares of the room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct AimOptions {
    pub waypoints: &'static [Aim],
    pub step_ms: f64,
    pub glide_ms: f64,
    pub follow_ms: f64,
}

/// Walks from one waypoint to the next, and follows the pointer while there is one.
#[derive(Clone, Copy)]
pub struct AimWalk {
    options: AimOptions,
    index: usize,
    x: Glide,
    y: Glide,
    next_step_at: f64,
    is_following: bool,
}

impl AimWalk {
    pub fn new(options: AimOptions) -> Self {
        let first = options.waypoints[0];
        Self {
            options,
            index: 0,
            x: Glide::resting_at(first.x),
            y: Glide::resting_at(first.y),
            next_step_at: 0.0,
            is_following: false,
        }
    }

    fn step_on(&mut self, now: f64) {
        let options = self.options;
        self.index = (self.index + 1) % options.waypoints.len();
        let goal = options.waypoints[self.index];
        self.x.aim(goal.x, options.glide_ms, WALK_CURVE, now);
        self.y.aim(goal.y, options.glide_ms, WALK_CURVE, now);
        self.next_step_at = now + options.step_ms;
    }

    pub fn follow(&mut self, at: Point<f64>, room: Size<f64>, now: f64) {
        let x = at.x / room.width;
        let y = at.y / room.height;
        let follow_ms = self.options.follow_ms;
        self.is_following = true;
        self.x.aim(x, follow_ms, Curve::OutStrong, now);
        self.y.aim(y, follow_ms, Curve::OutStrong, now);
    }

    pub fn release(&mut self, now: f64) {
        self.is_following = false;
        self.step_on(now);
    }

    pub fn step(&mut self, now: f64) -> Pace {
        let is_moving = self.x.is_moving(now);
        if self.is_following && is_moving {
            return Pace::Smooth;
        }
        if self.is_following {
            return Pace::Rest;
        }
        let is_due = now >= self.next_step_at;
        if is_due {
            self.step_on(now);
            return Pace::Frame;
        }
        if is_moving {
            return Pace::Frame;
        }
        Pace::In(self.next_step_at - now)
    }

    pub fn place(&self, now: f64) -> Point<f64> {
        point(self.x.at(now), self.y.at(now))
    }
}
