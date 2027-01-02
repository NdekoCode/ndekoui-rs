use std::f64::consts::PI;

pub const HOLES: [f64; 3] = [160.0, 100.0, 220.0];

pub fn progress_of(position: f64, duration: f64) -> f64 {
    if duration <= 0.0 {
        return 0.0;
    }
    (position / duration).clamp(0.0, 1.0)
}

/// How wide the page is that turns around the fold: 1 on the right, -1 on the left.
pub fn page_turn_of(progress: f64) -> f64 {
    let angle = PI * progress;
    angle.cos()
}

/// The place of the awl: over a hole, and how deep.
pub fn awl_of(progress: f64) -> (f64, f64) {
    let step = (progress * 3.0).min(2.999);
    let hole = HOLES[step as usize];
    let depth = (step.fract() * PI).sin() * 34.0;
    (hole, depth)
}

pub fn has_hole(progress: f64, index: usize) -> bool {
    progress * 3.0 > index as f64 + 0.5
}

/// How far the board has come down.
pub fn board_of(progress: f64) -> f64 {
    let share = progress * 1.6;
    share.min(1.0) * 44.0
}

/// How tall the pressed pages still are.
pub fn pages_of(progress: f64) -> f64 {
    let after_landing = progress * 1.6 - 1.0;
    let squeeze = after_landing.clamp(0.0, 0.6);
    1.0 - squeeze * 0.3
}
