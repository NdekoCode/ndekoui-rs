use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{Timer, start_timeout};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::data::{StatusId, Task};

const MOVE_DELAY_MS: u64 = 450;

/// Keeps a task under the status it left for a moment after its status
/// changes, so the new status shows on the row before the row moves.
#[derive(Clone, Copy)]
pub struct DelayedPlacement {
    should_reduce_motion: ReadSignal<bool>,
    held: Signal<HashMap<u32, StatusId>>,
    timers: CopyValue<HashMap<u32, Timer>>,
}

impl DelayedPlacement {
    fn release(mut self, number: u32) {
        self.timers.write().remove(&number);
        self.held.write().remove(&number);
    }

    /// Holds the task of `number` under `previous_status`, unless it is
    /// held already; a later change restarts the wait.
    pub fn hold(mut self, number: u32, previous_status: StatusId) {
        if *self.should_reduce_motion.peek() {
            return;
        }
        let timers = self.timers.peek();
        let existing = timers.get(&number).copied();
        drop(timers);
        if let Some(existing) = existing {
            existing.clear();
        }
        let is_held = self.held.peek().contains_key(&number);
        if !is_held {
            self.held.write().insert(number, previous_status);
        }
        let timer = start_timeout(move || self.release(number), MOVE_DELAY_MS);
        self.timers.write().insert(number, timer);
    }

    /// The status the task shows under: the held one, or its own.
    pub fn placement_of(self, task: &Task) -> StatusId {
        let held = self.held.read();
        let found = held.get(&task.number).copied();
        found.unwrap_or(task.status)
    }
}

pub fn use_delayed_placement() -> DelayedPlacement {
    let should_reduce_motion = use_prefers_reduced_motion();
    let held = use_signal(HashMap::new);
    // The timers stop on their own once the list goes away.
    let timers = use_hook(|| CopyValue::new(HashMap::new()));
    DelayedPlacement {
        should_reduce_motion,
        held,
        timers,
    }
}
