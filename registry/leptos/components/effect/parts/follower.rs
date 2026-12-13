use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;

/// A frame that comes late, after a long task, moves the values no further
/// than this would.
const MAX_ELAPSED_S: f64 = 0.05;

/// The spring is worked out in steps this short, so a stiff spring stays
/// steady on a slow frame.
const STEP_S: f64 = 1.0 / 120.0;

/// How a follower moves.
#[derive(Clone, Copy)]
pub struct FollowerOptions {
    /// How hard each value is pulled to its target: about 120 glides, 700
    /// trails a pointer closely.
    pub stiffness: f64,
    /// How close to its target a value counts as arrived, in its own unit.
    pub precision: f64,
}

type Draw = Rc<dyn Fn(&[f64])>;

struct Springs {
    values: Vec<f64>,
    speeds: Vec<f64>,
    targets: Vec<f64>,
    precision: f64,
    stiffness: f64,
    frame: Option<AnimationFrameRequestHandle>,
    last_at: f64,
    draw: Draw,
}

impl Springs {
    fn has_arrived(&self) -> bool {
        let settled_speed = self.precision * self.stiffness.sqrt() * 2.0;
        for index in 0..self.values.len() {
            let gap = (self.targets[index] - self.values[index]).abs();
            let speed = self.speeds[index].abs();
            let is_far = gap > self.precision;
            let is_fast = speed > settled_speed;
            let is_moving = is_far || is_fast;
            if is_moving {
                return false;
            }
        }
        true
    }

    fn land(&mut self) {
        for index in 0..self.values.len() {
            self.values[index] = self.targets[index];
            self.speeds[index] = 0.0;
        }
    }

    fn advance(&mut self, seconds: f64) {
        let damping = 2.0 * self.stiffness.sqrt();
        for index in 0..self.values.len() {
            let gap = self.targets[index] - self.values[index];
            let force = self.stiffness * gap - damping * self.speeds[index];
            self.speeds[index] += force * seconds;
            self.values[index] += self.speeds[index] * seconds;
        }
    }

    fn aim(&mut self, next: &[f64]) {
        for index in 0..self.targets.len() {
            let target = next.get(index).copied();
            self.targets[index] = target.unwrap_or_default();
        }
    }
}

/// Values that follow their targets like a spring that does not bounce.
/// Each frame hands them to `draw`, which writes them to the page; no frame
/// is asked for once they have all arrived.
#[derive(Clone)]
pub struct Follower {
    springs: Rc<RefCell<Springs>>,
}

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn draw_all(springs: &Rc<RefCell<Springs>>) {
    let state = springs.borrow();
    let draw = state.draw.clone();
    let values = state.values.clone();
    drop(state);
    draw(&values);
}

fn tick(springs: &Rc<RefCell<Springs>>) {
    let now = now_of();
    let mut state = springs.borrow_mut();
    state.frame = None;
    let elapsed_ms = now - state.last_at;
    state.last_at = now;
    let forward = (elapsed_ms / 1000.0).max(0.0);
    let mut left = forward.min(MAX_ELAPSED_S);
    while left > 0.0 {
        let step = left.min(STEP_S);
        state.advance(step);
        left -= step;
    }
    let has_arrived = state.has_arrived();
    if has_arrived {
        state.land();
    }
    drop(state);
    draw_all(springs);
    if !has_arrived {
        request_frame(springs);
    }
}

fn request_frame(springs: &Rc<RefCell<Springs>>) {
    let ticking = springs.clone();
    let requested = request_animation_frame_with_handle(move || tick(&ticking));
    springs.borrow_mut().frame = requested.ok();
}

impl Follower {
    /// Sends the values towards new targets. Frames run until every value
    /// has arrived, then stop.
    pub fn follow(&self, targets: &[f64]) {
        let mut state = self.springs.borrow_mut();
        state.aim(targets);
        let is_running = state.frame.is_some();
        if is_running {
            return;
        }
        state.last_at = now_of();
        drop(state);
        request_frame(&self.springs);
    }

    /// Puts the values on new targets at once and draws them, with no
    /// movement.
    pub fn place(&self, targets: &[f64]) {
        self.stop();
        let mut state = self.springs.borrow_mut();
        state.aim(targets);
        state.land();
        drop(state);
        draw_all(&self.springs);
    }

    pub fn set_stiffness(&self, stiffness: f64) {
        self.springs.borrow_mut().stiffness = stiffness;
    }

    /// Asks for no more frames. The values stay where they are.
    pub fn stop(&self) {
        let frame = self.springs.borrow_mut().frame.take();
        if let Some(frame) = frame {
            frame.cancel();
        }
    }
}

/// `count` values at 0 that follow their targets, drawn by `draw`.
pub fn create_follower(
    count: usize,
    draw: impl Fn(&[f64]) + 'static,
    options: FollowerOptions,
) -> Follower {
    let springs = Springs {
        values: vec![0.0; count],
        speeds: vec![0.0; count],
        targets: vec![0.0; count],
        precision: options.precision,
        stiffness: options.stiffness,
        frame: None,
        last_at: 0.0,
        draw: Rc::new(draw),
    };
    let springs = Rc::new(RefCell::new(springs));
    Follower { springs }
}
