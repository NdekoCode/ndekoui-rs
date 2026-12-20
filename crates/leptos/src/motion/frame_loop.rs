//! A loop of animation frames that runs only while something moves, as
//! motion's `useAnimationFrame` and the frame loop behind its springs.
//!
//! ```ignore
//! use_frame_loop(is_moving, move |now, delta| advance(now, delta));
//! ```

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use leptos::leptos_dom::helpers::{
    AnimationFrameRequestHandle, request_animation_frame_with_handle,
};
use leptos::prelude::*;

/// How long the first frame of a loop counts for, in milliseconds.
const FIRST_FRAME: f64 = 1000.0 / 60.0;
/// The most and the least any other frame counts for, so that a tab coming
/// back does not throw everything forward.
const LONGEST_FRAME: f64 = 40.0;
const SHORTEST_FRAME: f64 = 1.0;

/// What a loop runs at each frame, with the time of the frame and how long
/// it counts for, in milliseconds. It says whether the loop goes on.
type FrameTask = Box<dyn FnMut(f64, f64) -> bool>;

struct LoopState {
    task: RefCell<FrameTask>,
    pending: Cell<Option<AnimationFrameRequestHandle>>,
    last_frame_at: Cell<Option<f64>>,
}

impl Drop for LoopState {
    fn drop(&mut self) {
        if let Some(pending) = self.pending.take() {
            pending.cancel();
        }
    }
}

/// A loop of animation frames. It stops when its last handle is dropped.
#[derive(Clone)]
pub(super) struct FrameLoop {
    state: Rc<LoopState>,
}

impl FrameLoop {
    /// A loop at rest, which runs `task` at each frame once started.
    pub(super) fn new(task: impl FnMut(f64, f64) -> bool + 'static) -> Self {
        let state = LoopState {
            task: RefCell::new(Box::new(task)),
            pending: Cell::new(None),
            last_frame_at: Cell::new(None),
        };
        Self {
            state: Rc::new(state),
        }
    }

    /// Runs from the next frame on, unless it runs already.
    pub(super) fn start(&self) {
        let is_running = self.state.pending.get().is_some();
        if is_running {
            return;
        }
        self.state.last_frame_at.set(None);
        request_frame(&self.state);
    }

    pub(super) fn stop(&self) {
        if let Some(pending) = self.state.pending.take() {
            pending.cancel();
        }
    }
}

fn request_frame(state: &Rc<LoopState>) {
    let ticking: Weak<LoopState> = Rc::downgrade(state);
    let requested = request_animation_frame_with_handle(move || {
        let Some(state) = ticking.upgrade() else {
            return;
        };
        run_frame(&state);
    });
    state.pending.set(requested.ok());
}

fn run_frame(state: &Rc<LoopState>) {
    state.pending.set(None);
    let now = clock_now();
    let delta = frame_delta(state.last_frame_at.get(), now);
    state.last_frame_at.set(Some(now));
    let mut task = state.task.borrow_mut();
    let goes_on = task(now, delta);
    drop(task);
    if goes_on {
        request_frame(state);
    }
}

fn frame_delta(last_frame_at: Option<f64>, now: f64) -> f64 {
    let Some(last) = last_frame_at else {
        return FIRST_FRAME;
    };
    let elapsed = now - last;
    elapsed.clamp(SHORTEST_FRAME, LONGEST_FRAME)
}

/// The page's clock in milliseconds, as `performance.now()` reads it.
pub(super) fn clock_now() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

/// Runs `task` at each animation frame while `is_running` holds, with the
/// time of the frame and how long it counts for, in milliseconds. Nothing
/// runs on the server.
pub fn use_frame_loop(
    is_running: impl Into<Signal<bool>>,
    mut task: impl FnMut(f64, f64) + 'static,
) {
    let is_running = is_running.into();
    let frames = FrameLoop::new(move |now, delta| {
        task(now, delta);
        true
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if is_running.get() {
            frames.start();
            return;
        }
        frames.stop();
    });
}
