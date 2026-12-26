#![allow(dead_code, reason = "each chart uses only some of the corners")]

use super::format::js_number;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corners {
    top_left: f64,
    top_right: f64,
    bottom_right: f64,
    bottom_left: f64,
}

const END_RADIUS: f64 = 4.0;

const fn corners_of(top_left: f64, top_right: f64, bottom_right: f64, bottom_left: f64) -> Corners {
    Corners {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    }
}

pub const SQUARE: Corners = corners_of(0.0, 0.0, 0.0, 0.0);

pub const ROUNDED_TOP: Corners = corners_of(END_RADIUS, END_RADIUS, 0.0, 0.0);

pub const ROUNDED_BOTTOM: Corners = corners_of(0.0, 0.0, END_RADIUS, END_RADIUS);

pub const ROUNDED_RIGHT: Corners = corners_of(0.0, END_RADIUS, END_RADIUS, 0.0);

pub const ROUNDED_LEFT: Corners = corners_of(END_RADIUS, 0.0, 0.0, END_RADIUS);

pub const ROUNDED_ENDS: Corners = corners_of(2.0, 2.0, 2.0, 2.0);

fn motion_px_of(value: f64) -> String {
    let text = js_number(value);
    format!("{text}px")
}

pub fn corners_style_of(corners: Corners) -> String {
    let top_left = motion_px_of(corners.top_left);
    let top_right = motion_px_of(corners.top_right);
    let bottom_right = motion_px_of(corners.bottom_right);
    let bottom_left = motion_px_of(corners.bottom_left);
    format!(
        "border-top-left-radius:{top_left};border-top-right-radius:{top_right};border-bottom-right-radius:{bottom_right};border-bottom-left-radius:{bottom_left}"
    )
}
