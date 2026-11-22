//! React's `useEffect` with a cleanup, and the timers it starts.
//!
//! Dioxus's `use_effect` runs again when a signal it read changes, but
//! keeps no cleanup. `use_cleanup_effect` adds one: what the effect hands
//! to `on_cleanup` runs before the effect runs again and when the
//! component goes away, as the function a React effect returns.
//!
//! ```ignore
//! use_cleanup_effect(move || {
//!     if !is_copied() {
//!         return;
//!     }
//!     let timeout = start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
//!     on_cleanup(move || timeout.clear());
//! });
//! ```

use std::cell::RefCell;

use dioxus::core::Task;
use dioxus::prelude::*;

use crate::time::{Ticker, wait_ms};

type Cleanup = Box<dyn FnOnce()>;

thread_local! {
    /// The cleanups the running effect has handed over, while one runs.
    static GATHERED: RefCell<Option<Vec<Cleanup>>> = const { RefCell::new(None) };
}

/// Runs `effect` after the component renders, and again when a signal it
/// read changes. Before each new run, and when the component goes away,
/// it runs the cleanups the last run gave to [`on_cleanup`].
pub fn use_cleanup_effect(mut effect: impl FnMut() + 'static) {
    let cleanups = use_hook(|| CopyValue::new(Vec::<Cleanup>::new()));
    use_effect(move || {
        run_cleanups(cleanups);
        let gathered = gather(&mut effect);
        keep_cleanups(cleanups, gathered);
    });
    use_drop(move || run_cleanups(cleanups));
}

/// Hands `cleanup` to the effect that is running, to run before its next
/// run or when its component goes away. Outside such an effect it never
/// runs.
pub fn on_cleanup(cleanup: impl FnOnce() + 'static) {
    GATHERED.with(|gathered| {
        let mut gathered = gathered.borrow_mut();
        let Some(cleanups) = gathered.as_mut() else {
            return;
        };
        cleanups.push(Box::new(cleanup));
    });
}

/// Runs `effect` while gathering what it gives to `on_cleanup`.
fn gather(effect: &mut impl FnMut()) -> Vec<Cleanup> {
    let outer = GATHERED.with(|gathered| gathered.replace(Some(Vec::new())));
    effect();
    let gathered = GATHERED.with(|gathered| gathered.replace(outer));
    gathered.unwrap_or_default()
}

fn keep_cleanups(mut cleanups: CopyValue<Vec<Cleanup>>, gathered: Vec<Cleanup>) {
    let kept = cleanups.try_write();
    let Ok(mut kept) = kept else {
        return;
    };
    kept.extend(gathered);
}

fn run_cleanups(mut cleanups: CopyValue<Vec<Cleanup>>) {
    let taken = cleanups.try_write();
    let Ok(mut taken) = taken else {
        return;
    };
    let pending = std::mem::take(&mut *taken);
    drop(taken);
    for cleanup in pending {
        cleanup();
    }
}

/// A timeout or an interval on the page's timer, which `clear` stops.
#[derive(Clone, Copy)]
pub struct Timer {
    task: Task,
}

impl Timer {
    /// Stops the timer: a timeout that has not run never runs, an interval
    /// stops coming round.
    pub fn clear(self) {
        self.task.cancel();
    }
}

/// Runs `task` once, `delay_ms` milliseconds from now, as `setTimeout`.
/// The timer belongs to the component: it stops when the component goes
/// away.
pub fn start_timeout(task: impl FnOnce() + 'static, delay_ms: u64) -> Timer {
    let waiting = async move {
        wait_ms(delay_ms).await;
        task();
    };
    let task = spawn(waiting);
    Timer { task }
}

/// Runs `task` every `delay_ms` milliseconds, as `setInterval`. The timer
/// belongs to the component: it stops when the component goes away.
pub fn start_interval(mut task: impl FnMut() + 'static, delay_ms: u64) -> Timer {
    let ticking = async move {
        let mut ticker = Ticker::every_ms(delay_ms);
        while ticker.next().await {
            task();
        }
    };
    let task = spawn(ticking);
    Timer { task }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::{gather, on_cleanup};

    #[test]
    fn gathers_the_cleanups_of_the_running_effect() {
        let runs = Rc::new(Cell::new(0));
        let counted = runs.clone();
        let mut effect = move || {
            let counted = counted.clone();
            on_cleanup(move || {
                let next = counted.get() + 1;
                counted.set(next);
            });
        };
        let gathered = gather(&mut effect);
        assert_eq!(gathered.len(), 1);
        assert_eq!(runs.get(), 0);
        for cleanup in gathered {
            cleanup();
        }
        assert_eq!(runs.get(), 1);
    }

    #[test]
    fn drops_a_cleanup_outside_an_effect() {
        let runs = Rc::new(Cell::new(0));
        let counted = runs.clone();
        on_cleanup(move || counted.set(1));
        let mut effect = || {};
        let gathered = gather(&mut effect);
        assert!(gathered.is_empty());
        assert_eq!(runs.get(), 0);
    }
}
