#![allow(dead_code, reason = "each scene uses only some of the helpers")]

const HALF_TURN_DEG: f64 = 180.0;

const FULL_TURN_DEG: f64 = 360.0;

/// `Math.round`: a half goes up, toward positive infinity, where Rust's
/// `round` goes away from zero.
fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

/// `value` to two decimals, as the React scene writes it.
pub fn rounded(value: f64) -> f64 {
    let scaled = value * 100.0;
    let hundredths = js_round(scaled);
    let result = hundredths / 100.0;
    without_minus_zero(result)
}

/// JavaScript prints minus zero as "0", Rust as "-0".
fn without_minus_zero(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value
}

/// A share of the scene, 0 to 1, as a CSS percentage.
pub fn percent_of(share: f64) -> String {
    let percent = rounded(share * 100.0);
    format!("{percent}%")
}

pub fn radians_of(degrees: f64) -> f64 {
    let half_turns = degrees * std::f64::consts::PI;
    half_turns / HALF_TURN_DEG
}

/// The angle that shows `target` and lies closest to `current`, so a hand
/// turns the short way round instead of unwinding.
pub fn nearest_angle_of(target: f64, current: f64) -> f64 {
    let difference = target - current;
    let turns = js_round(difference / FULL_TURN_DEG);
    let wrapped = difference - FULL_TURN_DEG * turns;
    current + wrapped
}

/// A point of the stage, each axis a share of its side, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScenePoint {
    pub x: f64,
    pub y: f64,
}

/// A line of the stage: its length as a percentage of the stage width,
/// and its angle in degrees, clockwise from the right, as CSS turns it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneSpan {
    pub length_percent: f64,
    pub angle_deg: f64,
}

pub fn degrees_of(radians: f64) -> f64 {
    let half_turns = radians * HALF_TURN_DEG;
    half_turns / std::f64::consts::PI
}

/// The line between two points of a stage `aspect` times wider than it
/// is tall.
pub fn span_between(from: ScenePoint, to: ScenePoint, aspect: f64) -> SceneSpan {
    let across_share = to.x - from.x;
    let down_share = to.y - from.y;
    let down_in_widths = down_share / aspect;
    let length_in_widths = across_share.hypot(down_in_widths);
    let angle = down_in_widths.atan2(across_share);
    let degrees = degrees_of(angle);
    SceneSpan {
        length_percent: rounded(length_in_widths * 100.0),
        angle_deg: rounded(degrees),
    }
}

/// Where a tile centred on `point` goes, as its `left` and `top` style.
pub fn place_of(point: ScenePoint) -> String {
    let left = percent_of(point.x);
    let top = percent_of(point.y);
    format!("left:{left};top:{top}")
}
