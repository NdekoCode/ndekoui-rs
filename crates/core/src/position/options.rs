//! What a positioner asks for, and what a flavour reads from the page for
//! it, with Base UI's defaults.

use super::geometry::{Frame, Rect, Sides, Size};
use super::placement::{Align, Side};

/// Base UI keeps a popup this far from the edges by default.
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
/// Base UI keeps an arrow this far from the popup's corners by default.
const DEFAULT_ARROW_PADDING: f64 = 5.0;

/// What the side does when the popup would leave the room it must stay
/// in on that side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SideAvoidance {
    /// Move to the other side, or across.
    #[default]
    Flip,
    /// Slide along the side axis, over the anchor if need be.
    Shift,
    /// Stay on the side asked for.
    None,
}

/// What the alignment does when the popup would leave the room it must
/// stay in along the side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlignAvoidance {
    /// Try the other alignment.
    #[default]
    Flip,
    /// Slide along the side.
    Shift,
    /// Stay as asked.
    None,
}

/// Where a popup goes when neither its side nor the other one fits: the
/// sides across, the start one or the end one first, or none of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FallbackAxisSide {
    Start,
    #[default]
    End,
    None,
}

/// Base UI's `collisionAvoidance` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionAvoidance {
    pub side: SideAvoidance,
    pub align: AlignAvoidance,
    pub fallback_axis_side: FallbackAxisSide,
}

/// What tooltips, popovers and preview cards do: flip, then try the sides
/// across from the end one.
pub const POPUP_COLLISION_AVOIDANCE: CollisionAvoidance = CollisionAvoidance {
    side: SideAvoidance::Flip,
    align: AlignAvoidance::Flip,
    fallback_axis_side: FallbackAxisSide::End,
};

/// What menus, selects and navigation menus do: flip, and never go across.
pub const DROPDOWN_COLLISION_AVOIDANCE: CollisionAvoidance = CollisionAvoidance {
    side: SideAvoidance::Flip,
    align: AlignAvoidance::Flip,
    fallback_axis_side: FallbackAxisSide::None,
};

/// The props of Base UI's positioner that place the popup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionerOptions {
    /// The side of the anchor the popup goes on.
    pub side: Side,
    /// The gap between the anchor and the popup, in pixels.
    pub side_offset: f64,
    /// How the popup lines up with the anchor along the side.
    pub align: Align,
    /// How far the popup moves along the side, toward the alignment's end.
    pub align_offset: f64,
    /// The room the popup keeps from each edge it must stay in.
    pub collision_padding: Sides,
    pub collision_avoidance: CollisionAvoidance,
    /// Whether the popup stays in view once its anchor scrolls out.
    pub sticky: bool,
    /// The room an arrow keeps from the popup's corners.
    pub arrow_padding: f64,
    /// Whether the popup slides along the side axis rather than flip.
    pub shift_cross_axis: bool,
    /// Whether the positioner holds on to the side it opens toward, with
    /// `right` or `bottom`, so a change of size grows it away from the
    /// anchor. Base UI's navigation menu does.
    pub adaptive_origin: bool,
}

impl Default for PositionerOptions {
    fn default() -> Self {
        Self {
            side: Side::Bottom,
            side_offset: 0.0,
            align: Align::Center,
            align_offset: 0.0,
            collision_padding: Sides::all(DEFAULT_COLLISION_PADDING),
            collision_avoidance: POPUP_COLLISION_AVOIDANCE,
            sticky: false,
            arrow_padding: DEFAULT_ARROW_PADDING,
            shift_cross_axis: false,
            adaptive_origin: false,
        }
    }
}

/// What a flavour reads from the page for one placement, as floating-ui's
/// DOM platform reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measures {
    /// The anchor's box in the positioner's offset parent.
    pub anchor: Rect,
    /// The positioner's computed width and height.
    pub positioner: Size,
    /// The positioner's `clientWidth` and `clientHeight`.
    pub positioner_client: Size,
    /// The arrow, when the popup draws one.
    pub arrow: Option<ArrowMeasures>,
    /// Where the positioner's offset parent sits in the viewport.
    pub frame: Frame,
    /// The room the positioner must stay in, in the viewport: the viewport
    /// cut by the positioner's clipping ancestors.
    pub boundary: Rect,
    /// The room the anchor shows in, in the viewport: once the anchor is
    /// out of it, the anchor is hidden.
    pub anchor_boundary: Rect,
    /// The size of the positioner's offset parent, which adaptive origin
    /// counts `right` and `bottom` from.
    pub container: Size,
    /// Whether the positioner's computed `transition-duration` is set.
    /// Adaptive origin only holds on to `right` or `bottom` then.
    pub has_transition: bool,
    /// Whether the positioner's text runs right to left.
    pub rtl: bool,
    /// The page's `devicePixelRatio`.
    pub device_pixel_ratio: f64,
}

impl Default for Measures {
    fn default() -> Self {
        Self {
            anchor: Rect::default(),
            positioner: Size::default(),
            positioner_client: Size::default(),
            arrow: None,
            frame: Frame::default(),
            boundary: Rect::default(),
            anchor_boundary: Rect::default(),
            container: Size::default(),
            has_transition: false,
            rtl: false,
            device_pixel_ratio: 1.0,
        }
    }
}

/// The arrow's sizes, each as the part of Base UI that reads it does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrowMeasures {
    /// The computed width and height, which place the arrow.
    pub size: Size,
    /// `clientWidth` and `clientHeight`, which set the transform origin.
    pub client: Size,
    /// The bounding box's width and height, turns included, which keep a
    /// shifted popup's arrow on the anchor.
    pub drawn: Size,
}
