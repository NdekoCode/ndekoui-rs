use ndekoui_gpui::css::css_length;
use ndekoui_gpui::prelude::*;

const HALF_TURN_DEG: f64 = 180.0;

const FULL_TURN_DEG: f64 = 360.0;

fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

pub fn rounded(value: f64) -> f64 {
    let scaled = value * 100.0;
    let hundredths = js_round(scaled);
    let result = hundredths / 100.0;
    without_minus_zero(result)
}

fn without_minus_zero(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value
}

pub fn percent_of(share: f64) -> String {
    let percent = rounded(share * 100.0);
    format!("{percent}%")
}

pub fn radians_of(degrees: f64) -> f64 {
    let half_turns = degrees * std::f64::consts::PI;
    half_turns / HALF_TURN_DEG
}

pub fn nearest_angle_of(target: f64, current: f64) -> f64 {
    let difference = target - current;
    let turns = js_round(difference / FULL_TURN_DEG);
    let wrapped = difference - FULL_TURN_DEG * turns;
    current + wrapped
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScenePoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneSpan {
    pub length_percent: f64,
    pub angle_deg: f64,
}

pub fn degrees_of(radians: f64) -> f64 {
    let half_turns = radians * HALF_TURN_DEG;
    half_turns / std::f64::consts::PI
}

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

pub fn place_of(point: ScenePoint) -> Look {
    let left = percent_of(point.x);
    let top = percent_of(point.y);
    Look::new().left(css_length(&left)).top(css_length(&top))
}
