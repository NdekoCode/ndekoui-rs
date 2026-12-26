#![allow(
    dead_code,
    reason = "each chart uses only some of the demonstration helpers"
)]

use crate::components::hooks::use_autoplay::AutoplayStep;
use crate::components::lib::demonstration::key_delay_of;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkOptions {
    pub start_after: u64,
    pub step_ms: u64,
}

pub const WALK: WalkOptions = WalkOptions {
    start_after: 700,
    step_ms: 240,
};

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

pub fn while_demonstrating<Value>(is_demonstrating: bool, value: Option<Value>) -> Option<Value> {
    if is_demonstrating {
        return value;
    }
    None
}
