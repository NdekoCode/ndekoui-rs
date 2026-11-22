//! Timers for effects, as React's `useEffect` starts them.
//!
//! A translated `useEffect` is an `Effect::new` whose cleanup goes to
//! `on_cleanup`: Leptos runs it before the effect runs again and when the
//! component goes away. The timer started in the effect is the thing the
//! cleanup clears.
//!
//! ```ignore
//! Effect::new(move |_| {
//!     if !is_copied.get() {
//!         return;
//!     }
//!     let timeout = start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
//!     on_cleanup(move || timeout.clear());
//! });
//! ```

use std::time::Duration;

use leptos::prelude::{
    IntervalHandle, TimeoutHandle, set_interval_with_handle, set_timeout_with_handle,
};

/// A timeout or an interval on the page's timer, which `clear` stops. It
/// is `Copy`, so a cleanup can take it.
#[derive(Clone, Copy, Debug)]
pub struct Timer {
    handle: Handle,
}

#[derive(Clone, Copy, Debug)]
enum Handle {
    Timeout(TimeoutHandle),
    Interval(IntervalHandle),
    /// No page timer, as off the page.
    None,
}

impl Timer {
    /// Stops the timer: a timeout that has not run never runs, an interval
    /// stops coming round.
    pub fn clear(self) {
        match self.handle {
            Handle::Timeout(handle) => handle.clear(),
            Handle::Interval(handle) => handle.clear(),
            Handle::None => {}
        }
    }
}

/// Runs `task` once, `delay_ms` milliseconds from now, as `setTimeout`.
pub fn start_timeout(task: impl FnOnce() + 'static, delay_ms: u64) -> Timer {
    let delay = Duration::from_millis(delay_ms);
    let started = set_timeout_with_handle(task, delay);
    let handle = match started {
        Ok(handle) => Handle::Timeout(handle),
        Err(_) => Handle::None,
    };
    Timer { handle }
}

/// Runs `task` every `delay_ms` milliseconds, as `setInterval`.
pub fn start_interval(task: impl Fn() + 'static, delay_ms: u64) -> Timer {
    let delay = Duration::from_millis(delay_ms);
    let started = set_interval_with_handle(task, delay);
    let handle = match started {
        Ok(handle) => Handle::Interval(handle),
        Err(_) => Handle::None,
    };
    Timer { handle }
}
