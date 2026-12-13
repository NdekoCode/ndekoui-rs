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
