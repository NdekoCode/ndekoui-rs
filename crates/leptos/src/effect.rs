use std::time::Duration;

use leptos::prelude::{
    IntervalHandle, TimeoutHandle, set_interval_with_handle, set_timeout_with_handle,
};

#[derive(Clone, Copy, Debug)]
pub struct Timer {
    handle: Handle,
}

#[derive(Clone, Copy, Debug)]
enum Handle {
    Timeout(TimeoutHandle),
    Interval(IntervalHandle),
    None,
}

impl Timer {
    pub fn clear(self) {
        match self.handle {
            Handle::Timeout(handle) => handle.clear(),
            Handle::Interval(handle) => handle.clear(),
            Handle::None => {}
        }
    }
}

pub fn start_timeout(task: impl FnOnce() + 'static, delay_ms: u64) -> Timer {
    let delay = Duration::from_millis(delay_ms);
    let started = set_timeout_with_handle(task, delay);
    let handle = match started {
        Ok(handle) => Handle::Timeout(handle),
        Err(_) => Handle::None,
    };
    Timer { handle }
}

pub fn start_interval(task: impl Fn() + 'static, delay_ms: u64) -> Timer {
    let delay = Duration::from_millis(delay_ms);
    let started = set_interval_with_handle(task, delay);
    let handle = match started {
        Ok(handle) => Handle::Interval(handle),
        Err(_) => Handle::None,
    };
    Timer { handle }
}
