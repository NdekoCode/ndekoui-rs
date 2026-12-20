const ATTACK_S: f64 = 0.04;

const RELEASE_S: f64 = 0.2;

fn constant_of(is_rising: bool) -> f64 {
    if is_rising {
        return ATTACK_S;
    }
    RELEASE_S
}

/// Rises fast and falls slowly, whatever the frame rate.
pub fn follow_level(current: f64, target: f64, step: f64) -> f64 {
    let gap = target - current;
    let is_rising = gap > 0.0;
    let constant = constant_of(is_rising);
    let decay = (-step / constant).exp();
    let amount = 1.0 - decay;
    current + gap * amount
}
