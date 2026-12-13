//! Frames at thirty a second at most, for a background drawn on a canvas.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::effect::{Timer, start_timeout};

const FRAMES_PER_SECOND: f64 = 30.0;

const FRAME_MS: f64 = 1000.0 / FRAMES_PER_SECOND;

/// The timer between two frames ends this long before the next one is
/// due, so the frame it asks for lands on the screen refresh that is due
/// and not on the one after.
const REFRESH_LEAD_MS: f64 = 5.0;

const TIMER_MS: f64 = FRAME_MS - REFRESH_LEAD_MS;

/// A frame that comes late, after a long task, moves the picture no
/// further than this long would.
const MAX_STEP_S: f64 = 0.05;

/// What a frame answers while the picture still moves: the next one comes
/// as soon as the cap allows.
pub const NEXT_FRAME: f64 = 0.0;

/// What a frame answers once the picture has come to rest: nothing is
/// asked for until `wake`.
pub const AT_REST: f64 = f64::INFINITY;

/// The page's clock in milliseconds, as `performance.now()` reads it: the
/// clock of animation frames.
pub fn clock_now() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

struct Pending {
    frame: Option<AnimationFrameRequestHandle>,
    timer: Option<Timer>,
    is_started: bool,
    last_frame_at: f64,
}

/// Draws one frame, `seconds` after the last one, at `now`, and answers
/// how many milliseconds it can wait for the next.
type FrameHandler = Box<dyn FnMut(f64, f64) -> f64>;

struct Looping {
    pending: RefCell<Pending>,
    on_frame: RefCell<FrameHandler>,
}

/// Frames at thirty a second at most. Between two frames there is one
/// timer and no animation frame, so a 120 Hz screen does not run four
/// rounds of main-thread work for one frame drawn. Stopped or at rest, the
/// loop holds no timer and asks for no frame.
#[derive(Clone)]
pub struct FrameLoop {
    looping: Rc<Looping>,
}

impl FrameLoop {
    pub fn new(on_frame: impl FnMut(f64, f64) -> f64 + 'static) -> Self {
        let pending = Pending {
            frame: None,
            timer: None,
            is_started: false,
            last_frame_at: 0.0,
        };
        let on_frame: FrameHandler = Box::new(on_frame);
        let looping = Looping {
            pending: RefCell::new(pending),
            on_frame: RefCell::new(on_frame),
        };
        let looping = Rc::new(looping);
        Self { looping }
    }

    pub fn start(&self) {
        let mut pending = self.looping.pending.borrow_mut();
        if pending.is_started {
            return;
        }
        let now = clock_now();
        pending.is_started = true;
        pending.last_frame_at = now - FRAME_MS;
        drop(pending);
        schedule(&self.looping, NEXT_FRAME);
    }

    pub fn stop(&self) {
        self.looping.pending.borrow_mut().is_started = false;
        clear_pending(&self.looping);
    }

    pub fn wake(&self) {
        let pending = self.looping.pending.borrow();
        let is_frame_coming = pending.frame.is_some();
        let is_started = pending.is_started;
        drop(pending);
        if !is_started || is_frame_coming {
            return;
        }
        schedule(&self.looping, NEXT_FRAME);
    }
}

fn clear_pending(looping: &Looping) {
    let mut pending = looping.pending.borrow_mut();
    let frame = pending.frame.take();
    let timer = pending.timer.take();
    drop(pending);
    if let Some(frame) = frame {
        frame.cancel();
    }
    if let Some(timer) = timer {
        timer.clear();
    }
}

fn ask_for_frame(looping: &Rc<Looping>) {
    let ticking = looping.clone();
    let requested = request_animation_frame_with_handle(move || tick(&ticking));
    let mut pending = looping.pending.borrow_mut();
    pending.timer = None;
    pending.frame = requested.ok();
}

fn schedule(looping: &Rc<Looping>, wait: f64) {
    clear_pending(looping);
    let now = clock_now();
    let last_frame_at = looping.pending.borrow().last_frame_at;
    let since_frame = now - last_frame_at;
    let until_cap = TIMER_MS - since_frame;
    let delay = wait.max(until_cap);
    if delay <= 0.0 {
        ask_for_frame(looping);
        return;
    }
    let asking = looping.clone();
    let delay_ms = delay as u64;
    let timer = start_timeout(move || ask_for_frame(&asking), delay_ms);
    looping.pending.borrow_mut().timer = Some(timer);
}

fn tick(looping: &Rc<Looping>) {
    let now = clock_now();
    let mut pending = looping.pending.borrow_mut();
    pending.frame = None;
    let elapsed_ms = now - pending.last_frame_at;
    let elapsed = elapsed_ms / 1000.0;
    let forward = elapsed.max(0.0);
    let seconds = forward.min(MAX_STEP_S);
    pending.last_frame_at = now;
    drop(pending);
    let mut on_frame = looping.on_frame.borrow_mut();
    let wait = on_frame(seconds, now);
    drop(on_frame);
    let is_resting = wait == AT_REST;
    let is_started = looping.pending.borrow().is_started;
    if is_resting || !is_started {
        return;
    }
    schedule(looping, wait);
}
