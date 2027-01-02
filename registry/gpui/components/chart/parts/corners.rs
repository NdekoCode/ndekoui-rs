use ndekoui_gpui::prelude::*;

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

pub fn corners_style_of(corners: Corners) -> Look {
    Look::new()
        .rounded_tl(px(corners.top_left as f32))
        .rounded_tr(px(corners.top_right as f32))
        .rounded_br(px(corners.bottom_right as f32))
        .rounded_bl(px(corners.bottom_left as f32))
}
