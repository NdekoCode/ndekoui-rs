#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    let raised = value.max(low);
    raised.min(high)
}

pub fn towards(from: f64, to: f64, share: f64) -> f64 {
    let gap = to - from;
    let step = gap * share;
    from + step
}

pub fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let ratio = seconds / ease_seconds;
    let decay = (-ratio).exp();
    1.0 - decay
}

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

pub fn damping_of(stiffness: f64) -> f64 {
    let root = stiffness.sqrt();
    2.0 * root
}

pub fn spring_speed_of(gap: f64, speed: f64, stiffness: f64, damping: f64, seconds: f64) -> f64 {
    let pull = gap * stiffness;
    let drag = speed * damping;
    let push = pull - drag;
    let gain = push * seconds;
    speed + gain
}
