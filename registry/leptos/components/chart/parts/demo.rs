#![allow(
    dead_code,
    reason = "each chart uses only some of the demonstration helpers"
)]

use crate::components::hooks::use_autoplay::AutoplayStep;
use crate::components::lib::demonstration::key_delay_of;

/// When a walk starts and how far apart its positions are, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkOptions {
    /// Milliseconds before the first position.
    pub start_after: u64,
    /// Milliseconds between two positions.
    pub step_ms: u64,
}

pub const WALK: WalkOptions = WalkOptions {
    start_after: 700,
    step_ms: 240,
};

/// One step per position, so a reading crosses a plot the way a pointer does.
pub fn walk_steps<Position>(
    positions: &[Position],
    move_to: impl Fn(Position) + Clone + Send + Sync + 'static,
    options: WalkOptions,
) -> Vec<AutoplayStep>
where
    Position: Clone + Send + Sync + 'static,
{
    positions
        .iter()
        .enumerate()
        .map(|(index, position)| {
            let after = key_delay_of(index, options.start_after, options.step_ms);
            let position = position.clone();
            let move_to = move_to.clone();
            AutoplayStep::new(after as f64, move || move_to(position.clone()))
        })
        .collect()
}

/// What a demonstration points at lets go the moment a person takes over.
pub fn while_demonstrating<Value>(is_demonstrating: bool, value: Option<Value>) -> Option<Value> {
    if is_demonstrating {
        return value;
    }
    None
}
