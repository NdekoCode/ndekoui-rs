use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::time::wait_ms;

#[derive(Clone, Copy)]
struct PendingTimer {
    number: u64,
    task: Task,
}

#[derive(Clone, Copy)]
pub struct Timeouts {
    pending: CopyValue<Vec<PendingTimer>>,
    next_number: CopyValue<u64>,
}

impl Timeouts {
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

    pub fn clear_all(&self) {
        clear_pending(self.pending);
    }
}

fn take_number(next: &mut u64) -> u64 {
    let number = *next;
    *next += 1;
    number
}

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

pub fn use_timeouts() -> Timeouts {
    let timeouts = use_hook(|| Timeouts {
        pending: CopyValue::new(Vec::new()),
        next_number: CopyValue::new(0),
    });
    use_drop(move || timeouts.clear_all());
    timeouts
}
