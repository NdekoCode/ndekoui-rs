//! Where each card of the coverflow stands for an offset from the centre,
//! in cards: its shift, turn, depth, scale, fade and stacking.

pub const CARD_STEP: f64 = 0.62;

const FAR_STEP: f64 = 0.3;

const TURN_DEGREES: f64 = 42.0;

const DEPTH_PX: f64 = 80.0;

const SCALE_LOSS: f64 = 0.1;

const FADE_FROM: f64 = 2.0;

/// Past an end, the drag moves the cards this share of the hand's travel.
const EDGE_GIVE: f64 = 0.35;

/// `Math.sign`: 0 at 0, where `f64::signum` gives 1.
fn sign_of(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value.signum()
}

/// The number as JavaScript prints it: `-0` reads `0`.
fn printed(value: f64) -> f64 {
    value + 0.0
}

fn shift_of(offset: f64) -> f64 {
    let magnitude = offset.abs();
    let near = magnitude.min(1.0) * CARD_STEP;
    let far = (magnitude - 1.0).max(0.0) * FAR_STEP;
    let sign = sign_of(offset);
    sign * (near + far)
}

fn turn_of(offset: f64) -> f64 {
    let bounded = offset.clamp(-1.0, 1.0);
    -bounded * TURN_DEGREES
}

fn scale_of(offset: f64) -> f64 {
    let magnitude = offset.abs().min(2.0);
    1.0 - magnitude * SCALE_LOSS
}

fn depth_of(offset: f64) -> f64 {
    let magnitude = offset.abs().min(2.0);
    -magnitude * DEPTH_PX
}

pub fn cover_transform_of(offset: f64) -> String {
    let shift = printed(shift_of(offset));
    let turn = printed(turn_of(offset));
    let scale = printed(scale_of(offset));
    let depth = printed(depth_of(offset));
    format!(
        "translateX(calc(var(--card-w) * {shift})) translateZ({depth}px) rotateY({turn}deg) scale({scale})"
    )
}

pub fn cover_opacity_of(offset: f64) -> f64 {
    let past = offset.abs() - FADE_FROM;
    let faded = 1.0 - past.max(0.0);
    printed(faded.max(0.0))
}

pub fn cover_stack_of(offset: f64) -> i32 {
    let tenths = (offset.abs() * 10.0).round();
    100 - tenths as i32
}

pub fn nearest_index_of(position: f64, last_index: usize) -> usize {
    let rounded = position.round();
    let last = last_index as f64;
    let bounded = rounded.clamp(0.0, last);
    bounded as usize
}

/// The position under the hand: past either end it gives only a little.
pub fn held_position_of(position: f64, last_index: usize) -> f64 {
    let last = last_index as f64;
    if position < 0.0 {
        return position * EDGE_GIVE;
    }
    if position > last {
        let past = position - last;
        return last + past * EDGE_GIVE;
    }
    position
}
