//! A travelling indicator as data, as motion's `layoutId` moves one: the
//! active choice of a group draws the indicator, and when the choice
//! changes, the new indicator starts where the last one was drawn and
//! travels to its own place. A flavour measures the last indicator before
//! the page loses it and the new one once the page has it, and
//! `travel_start` gives the transform the new one starts from, which the
//! transition takes to `none`.
//!
//! The box moves as motion 14.9.1 moves it: each side goes from the last
//! box to the new one along the transition, so the element stretches on
//! the way, corners included, as with motion when the corners come from a
//! class. Motion scales around the box's centre; the transform here scales
//! around its top left corner and moves that corner by as much more, which
//! draws the same box at every moment.
//!
//! Ported from `motion-dom` 14.9.1, MIT License, Copyright (c) 2024 Motion
//! B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use super::transition::Transition;
use crate::js::js_number;

/// Motion leaves out a move of 0.01px or less.
const TRANSLATE_PRECISION: f64 = 0.01;
/// Motion leaves out a scale within 0.0001 of 1.
const SCALE_PRECISION: f64 = 0.0001;
/// Half of a length.
const HALF: f64 = 0.5;

/// The point a travel's transform scales around: the box's top left corner.
pub const TRAVEL_ORIGIN: &str = "0 0";
/// The transform a travel ends on: the element's own place.
pub const TRAVEL_END: &str = "none";

/// A box drawn on the page, in pixels from the top left corner of the
/// document, as motion measures a box: where the page draws the element,
/// moves and stretches included, plus the page's scroll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageBox {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// How an indicator that takes over from the last one travels.
#[derive(Clone, Debug, PartialEq)]
pub struct TravelStart {
    /// The transform it starts from, around `TRAVEL_ORIGIN`, such as
    /// `translate(-64px, 0px) scale(1.5, 1)`.
    pub transform: String,
    /// How long it travels, in milliseconds.
    pub milliseconds: f64,
    /// Its timing function: the spring's `linear()` curve, or
    /// `cubic-bezier()` for a tween.
    pub easing: String,
    /// The timing function for engines without `linear()`: a spring eases
    /// out for as long as it moves. A tween needs none.
    pub fallback_easing: Option<String>,
}

/// How the indicator drawn at `current` travels from `last`, the box the
/// group's last indicator was drawn at before the page lost it. It is
/// `None` when the indicator shows at once in its place:
/// - no indicator of the group was drawn before;
/// - reduced motion is on: motion plays layout animations at once with
///   `MotionConfig reducedMotion='user'`, which ndekoui's site sets;
/// - the transition lands at once;
/// - a box has no size;
/// - the boxes are the same, within motion's precision.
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

/// How the new box maps onto the last one along one axis.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AxisMove {
    /// How far the centre moves, as motion measures it.
    centre_move: f64,
    /// How much the length stretches.
    scale: f64,
    /// The new box's length.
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

    /// How far the top left corner moves: the centre's move, plus what
    /// scaling around the corner rather than the centre leaves out.
    fn corner_move(self) -> f64 {
        let shrink = 1.0 - self.scale;
        let lost_length = self.length * shrink;
        let centring = lost_length * HALF;
        self.centre_move + centring
    }
}

/// `translate(…px, …px) scale(…, …)`, around the top left corner.
fn transform_of(across: AxisMove, down: AxisMove) -> String {
    let corner_across = across.corner_move();
    let corner_down = down.corner_move();
    let move_across = js_number(corner_across);
    let move_down = js_number(corner_down);
    let scale_across = js_number(across.scale);
    let scale_down = js_number(down.scale);
    format!("translate({move_across}px, {move_down}px) scale({scale_across}, {scale_down})")
}

/// A box the page draws: neither empty nor unknown.
fn has_size(page_box: PageBox) -> bool {
    let has_width = page_box.width > 0.0;
    let has_height = page_box.height > 0.0;
    has_width && has_height
}

/// The scale motion keeps: 1 within its precision, or when unknown.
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

/// The move motion keeps: 0 within its precision, or when unknown.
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
