use std::collections::HashMap;

use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::prelude::*;

use super::data::{StatusId, Task};

const MOVE_DELAY_MS: u64 = 450;

#[derive(Clone, Copy)]
pub struct DelayedPlacement {
    should_reduce_motion: ReadSignal<bool>,
    held: Signal<HashMap<u32, StatusId>>,
    timers: CopyValue<HashMap<u32, Timer>>,
}

impl DelayedPlacement {
    fn release(self, number: u32) {
        self.timers.write().remove(&number);
        self.held.write().remove(&number);
    }

    pub fn hold(self, number: u32, previous_status: StatusId) {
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
        let timer = start_timeout(
            {
                let number = number.clone();
                move || self.release(number)
            },
            MOVE_DELAY_MS,
        );
        self.timers.write().insert(number, timer);
    }

    pub fn placement_of(self, task: &Task) -> StatusId {
        let held = self.held.read();
        let found = held.get(&task.number).copied();
        found.unwrap_or(task.status)
    }
}

#[track_caller]
pub fn use_delayed_placement(window: &mut Window, cx: &mut App) -> DelayedPlacement {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let held = use_signal(window, cx, HashMap::new);
    let timers = use_hook(window, cx, || CopyValue::new(HashMap::new()));
    DelayedPlacement {
        should_reduce_motion,
        held,
        timers,
    }
}
