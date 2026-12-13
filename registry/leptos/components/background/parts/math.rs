//! The arithmetic the backgrounds share.

/// A place in the pixels of a box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// `value`, raised to `low` and lowered to `high`.
pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    let raised = value.max(low);
    raised.min(high)
}

/// The value `share` of the way from `from` to `to`.
pub fn towards(from: f64, to: f64, share: f64) -> f64 {
    let gap = to - from;
    let step = gap * share;
    from + step
}

/// How much of the way left is covered in `seconds`: the same glide
/// whatever the frame rate.
pub fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let ratio = seconds / ease_seconds;
    let decay = (-ratio).exp();
    1.0 - decay
}

/// From 0 at `low` to 1 at `high`, leaving and arriving without a corner.
pub fn smoothstep(low: f64, high: f64, value: f64) -> f64 {
    let span = high - low;
    let offset = value - low;
    let raw = offset / span;
    let share = clamp(raw, 0.0, 1.0);
    let doubled = 2.0 * share;
    let curve = 3.0 - doubled;
    let squared = share * share;
    squared * curve
}

/// The damping that brings a spring of this stiffness to its target
/// without passing it.
pub fn damping_of(stiffness: f64) -> f64 {
    let root = stiffness.sqrt();
    2.0 * root
}

/// The speed of a spring one step later. The caller then moves the value
/// by that speed over the same step, so the value follows its target and
/// settles on it.
pub fn spring_speed_of(gap: f64, speed: f64, stiffness: f64, damping: f64, seconds: f64) -> f64 {
    let pull = gap * stiffness;
    let drag = speed * damping;
    let push = pull - drag;
    let gain = push * seconds;
    speed + gain
}
