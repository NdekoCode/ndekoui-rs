use std::collections::HashMap;

use leptos::prelude::*;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::data::{StatusId, Task};

const MOVE_DELAY_MS: u64 = 450;

#[derive(Clone, Copy)]
pub struct DelayedPlacement {
    should_reduce_motion: Signal<bool>,
    held: RwSignal<HashMap<u32, StatusId>>,
    timers: StoredValue<HashMap<u32, Timer>>,
}

impl DelayedPlacement {
    fn release(self, number: u32) {
        self.timers.update_value(|timers| {
            timers.remove(&number);
        });
        self.held.update(|held| {
            held.remove(&number);
        });
    }

    pub fn hold(self, number: u32, previous_status: StatusId) {
        if self.should_reduce_motion.get_untracked() {
            return;
        }
        let existing = self
            .timers
            .with_value(|timers| timers.get(&number).copied());
        if let Some(existing) = existing {
            existing.clear();
        }
        let is_held = self.held.with_untracked(|held| held.contains_key(&number));
        if !is_held {
            self.held.update(|held| {
                held.insert(number, previous_status);
            });
        }
        let timer = start_timeout(move || self.release(number), MOVE_DELAY_MS);
        self.timers.update_value(|timers| {
            timers.insert(number, timer);
        });
    }

    pub fn placement_of(self, task: &Task) -> StatusId {
        let held = self.held.with(|held| held.get(&task.number).copied());
        held.unwrap_or(task.status)
    }
}

fn clear_all(timers: &HashMap<u32, Timer>) {
    for timer in timers.values() {
        timer.clear();
    }
}

pub fn use_delayed_placement() -> DelayedPlacement {
    let should_reduce_motion = use_prefers_reduced_motion();
    let held = RwSignal::new(HashMap::new());
    let timers = StoredValue::new(HashMap::new());
    on_cleanup(move || {
        timers.try_with_value(clear_all);
    });
    DelayedPlacement {
        should_reduce_motion,
        held,
        timers,
    }
}
