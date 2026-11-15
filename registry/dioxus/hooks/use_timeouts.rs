//! Timers that belong to a component, as ndekoui's `useTimeouts`: each one
//! runs its task once, and the ones still waiting are cleared when the
//! component goes away, so no task runs on a component that has left. The
//! page keeps the time, so the timers work on the web, the desktop and
//! mobile alike.

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::time::wait_ms;

/// A timer still waiting, with the number that tells it apart.
#[derive(Clone, Copy)]
struct PendingTimer {
    number: u64,
    task: Task,
}

/// The timers of one component: `use_timeouts` gives them.
#[derive(Clone, Copy)]
pub struct Timeouts {
    pending: CopyValue<Vec<PendingTimer>>,
    next_number: CopyValue<u64>,
}

impl Timeouts {
    /// Runs `task` once, `delay` milliseconds from now, unless the timers
    /// are cleared first.
    pub fn schedule(&self, task: impl FnOnce() + 'static, delay: u64) {
        let mut next_number = self.next_number;
        let taken = next_number.try_write();
        let Ok(mut next) = taken else {
            return;
        };
        let number = take_number(&mut next);
        drop(next);
        let pending = self.pending;
        let waiting = async move {
            wait_ms(delay).await;
            forget(pending, number);
            task();
        };
        let spawned = spawn(waiting);
        let timer = PendingTimer {
            number,
            task: spawned,
        };
        let mut pending = self.pending;
        let kept = pending.try_write();
        let Ok(mut timers) = kept else {
            spawned.cancel();
            return;
        };
        timers.push(timer);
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
fn forget(mut pending: CopyValue<Vec<PendingTimer>>, number: u64) {
    let kept = pending.try_write();
    let Ok(mut timers) = kept else {
        return;
    };
    timers.retain(|timer| timer.number != number);
}

fn clear_pending(mut pending: CopyValue<Vec<PendingTimer>>) {
    let kept = pending.try_write();
    let Ok(mut timers) = kept else {
        return;
    };
    let cleared = std::mem::take(&mut *timers);
    drop(timers);
    for timer in cleared {
        timer.task.cancel();
    }
}

/// Timers for the calling component. The ones still waiting when the
/// component goes away are cleared.
pub fn use_timeouts() -> Timeouts {
    let timeouts = use_hook(|| Timeouts {
        pending: CopyValue::new(Vec::new()),
        next_number: CopyValue::new(0),
    });
    use_drop(move || timeouts.clear_all());
    timeouts
}
