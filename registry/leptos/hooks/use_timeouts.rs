//! Timers that belong to a component, as ndekoui's `useTimeouts`: each one
//! runs its task once, and the ones still waiting are cleared when the
//! component goes away, so no task runs on a component that has left.

use std::time::Duration;

use leptos::prelude::*;

/// A timer still waiting, with the number that tells it apart.
#[derive(Clone, Copy)]
struct PendingTimer {
    number: u64,
    handle: TimeoutHandle,
}

/// The timers of one component: `use_timeouts` gives them.
#[derive(Clone, Copy)]
pub struct Timeouts {
    pending: StoredValue<Vec<PendingTimer>>,
    next_number: StoredValue<u64>,
}

impl Timeouts {
    /// Runs `task` once, `delay` milliseconds from now, unless the timers
    /// are cleared first.
    pub fn schedule(&self, task: impl FnOnce() + 'static, delay: u64) {
        let taken = self.next_number.try_update_value(take_number);
        let Some(number) = taken else {
            return;
        };
        let pending = self.pending;
        let run = move || {
            forget(pending, number);
            task();
        };
        let wait = Duration::from_millis(delay);
        let started = set_timeout_with_handle(run, wait);
        let Ok(handle) = started else {
            return;
        };
        let timer = PendingTimer { number, handle };
        let kept = pending.try_update_value(|timers| timers.push(timer));
        let is_gone = kept.is_none();
        if is_gone {
            handle.clear();
        }
    }

    /// Clears every timer still waiting: their tasks never run.
    pub fn clear_all(&self) {
        clear_pending(self.pending);
    }
}

/// The number for the next timer, counting on.
fn take_number(next: &mut u64) -> u64 {
    let number = *next;
    *next += 1;
    number
}

/// Drops the timer `number` from the waiting ones, once it has fired.
fn forget(pending: StoredValue<Vec<PendingTimer>>, number: u64) {
    pending.try_update_value(|timers| timers.retain(|timer| timer.number != number));
}

fn clear_pending(pending: StoredValue<Vec<PendingTimer>>) {
    let timers = pending.try_update_value(std::mem::take);
    let Some(timers) = timers else {
        return;
    };
    for timer in timers {
        timer.handle.clear();
    }
}

/// Timers for the calling component. The ones still waiting when the
/// component goes away are cleared.
pub fn use_timeouts() -> Timeouts {
    let timeouts = Timeouts {
        pending: StoredValue::new(Vec::new()),
        next_number: StoredValue::new(0),
    };
    on_cleanup(move || timeouts.clear_all());
    timeouts
}
