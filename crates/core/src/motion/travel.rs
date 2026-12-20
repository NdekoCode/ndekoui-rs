use super::transition::Transition;
use crate::js::js_number;

const TRANSLATE_PRECISION: f64 = 0.01;
const SCALE_PRECISION: f64 = 0.0001;
const HALF: f64 = 0.5;

pub const TRAVEL_ORIGIN: &str = "0 0";
pub const TRAVEL_END: &str = "none";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageBox {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TravelStart {
    pub transform: String,
    pub milliseconds: f64,
    pub easing: String,
    pub fallback_easing: Option<String>,
}

pub fn travel_start(
    last: Option<PageBox>,
    current: PageBox,
    transition: &Transition,
    should_reduce_motion: bool,
) -> Option<TravelStart> {
    let last = last?;
    if should_reduce_motion {
        return None;
    }
    let milliseconds = transition.milliseconds();
    let has_duration = milliseconds > 0.0;
    if !has_duration {
        return None;
    }
    let has_last_size = has_size(last);
    let has_current_size = has_size(current);
    let have_sizes = has_last_size && has_current_size;
    if !have_sizes {
        return None;
    }
    let across = AxisMove::of(last.left, last.width, current.left, current.width);
    let down = AxisMove::of(last.top, last.height, current.top, current.height);
    let is_still_across = across.is_still();
    let is_still_down = down.is_still();
    let is_still = is_still_across && is_still_down;
    if is_still {
        return None;
    }
    let transform = transform_of(across, down);
    let timing = transition.css_timing();
    let fallback = transition.css_fallback_timing();
    let fallback_easing = fallback.map(|timing| timing.easing);
    let start = TravelStart {
        transform,
        milliseconds,
        easing: timing.easing,
        fallback_easing,
    };
    Some(start)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct AxisMove {
    centre_move: f64,
    scale: f64,
    length: f64,
}

impl AxisMove {
    fn of(last_start: f64, last_length: f64, start: f64, length: f64) -> Self {
        let raw_scale = last_length / length;
        let scale = settled_scale(raw_scale);
        let last_half = last_length * HALF;
        let last_centre = last_start + last_half;
        let half = length * HALF;
        let centre = start + half;
        let raw_move = last_centre - centre;
        let centre_move = settled_move(raw_move);
        Self {
            centre_move,
            scale,
            length,
        }
    }

    fn is_still(self) -> bool {
        let has_stayed = self.centre_move == 0.0;
        let has_kept_length = self.scale == 1.0;
        has_stayed && has_kept_length
    }

    fn corner_move(self) -> f64 {
        let shrink = 1.0 - self.scale;
        let lost_length = self.length * shrink;
        let centring = lost_length * HALF;
        self.centre_move + centring
    }
}

fn transform_of(across: AxisMove, down: AxisMove) -> String {
    let corner_across = across.corner_move();
    let corner_down = down.corner_move();
    let move_across = js_number(corner_across);
    let move_down = js_number(corner_down);
    let scale_across = js_number(across.scale);
    let scale_down = js_number(down.scale);
    format!("translate({move_across}px, {move_down}px) scale({scale_across}, {scale_down})")
}

fn has_size(page_box: PageBox) -> bool {
    let has_width = page_box.width > 0.0;
    let has_height = page_box.height > 0.0;
    has_width && has_height
}

fn settled_scale(scale: f64) -> f64 {
    let distance = (scale - 1.0).abs();
    let is_near = distance <= SCALE_PRECISION;
    let is_unknown = scale.is_nan();
    let is_settled = is_near || is_unknown;
    if is_settled {
        return 1.0;
    }
    scale
}

fn settled_move(distance: f64) -> f64 {
    let magnitude = distance.abs();
    let is_near = magnitude <= TRANSLATE_PRECISION;
    let is_unknown = distance.is_nan();
    let is_settled = is_near || is_unknown;
    if is_settled {
        return 0.0;
    }
    distance
}
