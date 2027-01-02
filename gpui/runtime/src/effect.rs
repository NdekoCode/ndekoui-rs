use std::cell::RefCell;

use gpui::{App, Window};

use crate::state::{CopyValue, Task, spawn, use_drop, use_effect, use_hook, use_reactive_effect};
use crate::time::{Ticker, wait_ms};

type Cleanup = Box<dyn FnOnce()>;

thread_local! {
    static GATHERED: RefCell<Option<Vec<Cleanup>>> = const { RefCell::new(None) };
}

/// An effect that undoes its last run, with what it gave to `on_cleanup`, before the next one and
/// when the component goes away.
#[track_caller]
pub fn use_cleanup_effect(window: &mut Window, cx: &mut App, mut effect: impl FnMut() + 'static) {
    let cleanups = use_hook(window, cx, || CopyValue::new(Vec::<Cleanup>::new()));
    use_effect(window, cx, move || {
        run_cleanups(cleanups);
        let gathered = gather(&mut effect);
        keep_cleanups(cleanups, gathered);
    });
    use_drop(window, cx, move || run_cleanups(cleanups));
}

pub fn on_cleanup(cleanup: impl FnOnce() + 'static) {
    GATHERED.with(|gathered| {
        let mut gathered = gathered.borrow_mut();
        let Some(cleanups) = gathered.as_mut() else {
            return;
        };
        cleanups.push(Box::new(cleanup));
    });
}

fn gather(effect: &mut impl FnMut()) -> Vec<Cleanup> {
    let outer = GATHERED.with(|gathered| gathered.replace(Some(Vec::new())));
    effect();
    let gathered = GATHERED.with(|gathered| gathered.replace(outer));
    gathered.unwrap_or_default()
}

fn keep_cleanups(cleanups: CopyValue<Vec<Cleanup>>, gathered: Vec<Cleanup>) {
    let kept = cleanups.try_write();
    let Ok(mut kept) = kept else {
        return;
    };
    kept.extend(gathered);
}

fn run_cleanups(cleanups: CopyValue<Vec<Cleanup>>) {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timer {
    task: Task,
}

impl Timer {
    pub fn clear(self) {
        self.task.cancel();
    }
}

pub fn start_timeout(task: impl FnOnce() + 'static, delay_ms: u64) -> Timer {
    let waiting = async move {
        wait_ms(delay_ms).await;
        task();
    };
    let task = spawn(waiting);
    Timer { task }
}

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

/// `use_cleanup_effect` that also runs again when `deps` differs from the last draw.
#[track_caller]
pub fn use_reactive_cleanup_effect<D: PartialEq + Clone + 'static>(
    window: &mut Window,
    cx: &mut App,
    deps: D,
    mut effect: impl FnMut(D) + 'static,
) {
    let cleanups = use_hook(window, cx, || CopyValue::new(Vec::<Cleanup>::new()));
    use_reactive_effect(window, cx, deps, move |deps| {
        run_cleanups(cleanups);
        let mut run = || effect(deps.clone());
        let gathered = gather(&mut run);
        keep_cleanups(cleanups, gathered);
    });
    use_drop(window, cx, move || run_cleanups(cleanups));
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
