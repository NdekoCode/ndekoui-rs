use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

#[derive(Clone, Copy)]
struct PendingTimer {
    number: u64,
    task: Task,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Timeouts {
    pending: CopyValue<Vec<PendingTimer>>,
    next_number: CopyValue<u64>,
}

impl Timeouts {
    pub fn schedule(&self, task: impl FnOnce() + 'static, delay: u64) {
        let Ok(mut next) = self.next_number.try_write() else {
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
        let Ok(mut timers) = pending.try_write() else {
            spawned.cancel();
            return;
        };
        timers.push(timer);
    }

    pub fn clear_all(&self) {
        let Ok(mut timers) = self.pending.try_write() else {
            return;
        };
        let cleared = std::mem::take(&mut *timers);
        drop(timers);
        for timer in cleared {
            timer.task.cancel();
        }
    }
}

fn take_number(next: &mut u64) -> u64 {
    let number = *next;
    *next += 1;
    number
}

fn forget(pending: CopyValue<Vec<PendingTimer>>, number: u64) {
    let Ok(mut timers) = pending.try_write() else {
        return;
    };
    timers.retain(|timer| timer.number != number);
}

#[track_caller]
pub fn use_timeouts(window: &mut Window, cx: &mut App) -> Timeouts {
    let timeouts = use_hook(window, cx, || Timeouts {
        pending: CopyValue::new(Vec::new()),
        next_number: CopyValue::new(0),
    });
    use_drop(window, cx, move || timeouts.clear_all());
    timeouts
}
