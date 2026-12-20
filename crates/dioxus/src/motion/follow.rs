//! The spring value for Dioxus, as motion's `useSpring` gives one: a number
//! that follows its latest target on a spring, one step per frame of the
//! page.
//!
//! ```ignore
//! let x = use_spring_follow(0.0, SpringOptions::physical(320.0, 32.0, 0.6));
//! let shift = x.get();
//! rsx! {
//!     div {
//!         onpointermove: move |event| x.aim(event.client_coordinates().x),
//!         translate: "{shift}px",
//!     }
//! }
//! ```

use dioxus::prelude::*;
use ndekoui_core::motion::{SpringFollow, SpringOptions};

use crate::time::{Frames, now_ms};

/// A number that follows its target on a spring.
#[derive(Clone, Copy, PartialEq)]
pub struct SpringValue {
    value: Signal<f64>,
    options: CopyValue<SpringOptions>,
    follow: CopyValue<SpringFollow>,
    /// Whether the page's frames move the value.
    is_running: CopyValue<bool>,
}

impl SpringValue {
    /// Where the value is, followed each frame.
    pub fn get(&self) -> f64 {
        let value = self.value;
        value()
    }

    /// Heads for `target` from where the value is, with the speed it has.
    /// The frames belong to the component that calls it: they stop when it
    /// goes away.
    pub fn aim(&self, target: f64) {
        let mut follow = self.follow;
        follow.write().aim(target, now_ms());
        let mut is_running = self.is_running;
        let was_running = *is_running.peek();
        if was_running {
            return;
        }
        is_running.set(true);
        spawn(run(*self));
    }

    /// Puts the value at `value` at once, as motion's `jump`.
    pub fn jump(&self, value: f64) {
        let options = *self.options.peek();
        let rested = SpringFollow::new(value, options);
        let mut follow = self.follow;
        follow.set(rested);
        let mut shown = self.value;
        shown.set(value);
    }
}

/// Moves the value on the page's frames until it rests.
async fn run(spring: SpringValue) {
    let mut follow = spring.follow;
    let mut value = spring.value;
    let mut is_running = spring.is_running;
    let mut frames = Frames::start();
    while frames.next().await.is_some() {
        let moved = follow.write().tick(now_ms());
        value.set(moved);
        let is_moving = follow.peek().is_moving();
        if !is_moving {
            break;
        }
    }
    is_running.set(false);
}

/// Starts a number at `value` that follows the targets it is given on the
/// spring `options` describe.
pub fn use_spring_value(value: f64, options: SpringOptions) -> SpringValue {
    let shown = use_signal(|| value);
    let kept_options = use_hook(|| CopyValue::new(options));
    let follow = use_hook(|| {
        let follow = SpringFollow::new(value, options);
        CopyValue::new(follow)
    });
    let is_running = use_hook(|| CopyValue::new(false));
    SpringValue {
        value: shown,
        options: kept_options,
        follow,
        is_running,
    }
}
