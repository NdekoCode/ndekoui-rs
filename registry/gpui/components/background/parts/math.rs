pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    let raised = value.max(low);
    raised.min(high)
}

pub fn towards(from: f64, to: f64, share: f64) -> f64 {
    let gap = to - from;
    let step = gap * share;
    from + step
}

/// The part of the way to do in `seconds` when most of it takes `ease_seconds`.
pub fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let ratio = seconds / ease_seconds;
    let decay = (-ratio).exp();
    1.0 - decay
}

pub fn smoothstep(low: f64, high: f64, value: f64) -> f64 {
    let span = high - low;
    let raw = (value - low) / span;
    let share = clamp(raw, 0.0, 1.0);
    let curve = 3.0 - 2.0 * share;
    share * share * curve
}
