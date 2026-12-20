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

/// `clamp`, `shareOf`, `towards`, `smoothstep`, `dampingOf` and
/// `springSpeedOf`, as page JavaScript a scene body declares before it
/// uses them.
pub const MATH_JS: &str = r#"
function clamp(value, low, high) {
  const raised = Math.max(low, value);
  return Math.min(high, raised);
}
function shareOf(seconds, easeSeconds) {
  const ratio = seconds / easeSeconds;
  const decay = Math.exp(-ratio);
  return 1 - decay;
}
function towards(from, to, share) {
  const gap = to - from;
  const step = gap * share;
  return from + step;
}
function smoothstep(low, high, value) {
  const span = high - low;
  const offset = value - low;
  const raw = offset / span;
  const share = clamp(raw, 0, 1);
  const doubled = 2 * share;
  const curve = 3 - doubled;
  const squared = share * share;
  return squared * curve;
}
function dampingOf(stiffness) {
  const root = Math.sqrt(stiffness);
  return 2 * root;
}
function springSpeedOf(gap, speed, stiffness, damping, seconds) {
  const pull = gap * stiffness;
  const drag = speed * damping;
  const push = pull - drag;
  const gain = push * seconds;
  return speed + gain;
}
"#;
