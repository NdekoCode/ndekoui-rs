use super::data::{DEFAULT_SPEND, SPEND_RANGE};

/// One move of the demonstration's slider: wait `after` milliseconds, then
/// show `value`.
pub struct SpendStep {
    pub after: f64,
    pub value: f64,
}

const WAYPOINTS: [f64; 4] = [2400.0, 300.0, 1200.0, DEFAULT_SPEND];

const HOLD_MS: f64 = 900.0;

const TICK_MS: f64 = 60.0;

fn delay_of(is_first_of_leg: bool) -> f64 {
    if is_first_of_leg {
        return HOLD_MS;
    }
    TICK_MS
}

/// The slider walks one step at a time to each waypoint in turn, holding
/// a moment before each leg.
fn path_of(start: f64, waypoints: &[f64]) -> Vec<SpendStep> {
    let mut steps = Vec::new();
    let mut current = start;
    for &target in waypoints {
        let direction = (target - current).signum();
        let stride = direction * SPEND_RANGE.step;
        let mut is_first_of_leg = true;
        while current != target {
            current += stride;
            let after = delay_of(is_first_of_leg);
            steps.push(SpendStep {
                after,
                value: current,
            });
            is_first_of_leg = false;
        }
    }
    steps
}

pub fn spend_path() -> Vec<SpendStep> {
    path_of(DEFAULT_SPEND, &WAYPOINTS)
}
