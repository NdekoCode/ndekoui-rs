use super::geometry::{Frame, Rect, Sides, Size};
use super::placement::{Align, Side};

const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SideAvoidance {
    #[default]
    Flip,
    Shift,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlignAvoidance {
    #[default]
    Flip,
    Shift,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FallbackAxisSide {
    Start,
    #[default]
    End,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionAvoidance {
    pub side: SideAvoidance,
    pub align: AlignAvoidance,
    pub fallback_axis_side: FallbackAxisSide,
}

pub const POPUP_COLLISION_AVOIDANCE: CollisionAvoidance = CollisionAvoidance {
    side: SideAvoidance::Flip,
    align: AlignAvoidance::Flip,
    fallback_axis_side: FallbackAxisSide::End,
};

pub const DROPDOWN_COLLISION_AVOIDANCE: CollisionAvoidance = CollisionAvoidance {
    side: SideAvoidance::Flip,
    align: AlignAvoidance::Flip,
    fallback_axis_side: FallbackAxisSide::None,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionerOptions {
    pub side: Side,
    pub side_offset: f64,
    pub align: Align,
    pub align_offset: f64,
    pub collision_padding: Sides,
    pub collision_avoidance: CollisionAvoidance,
    pub sticky: bool,
    pub arrow_padding: f64,
    pub shift_cross_axis: bool,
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measures {
    pub anchor: Rect,
    pub positioner: Size,
    pub positioner_client: Size,
    pub arrow: Option<ArrowMeasures>,
    pub frame: Frame,
    pub boundary: Rect,
    pub anchor_boundary: Rect,
    pub container: Size,
    pub has_transition: bool,
    pub rtl: bool,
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrowMeasures {
    pub size: Size,
    pub client: Size,
    pub drawn: Size,
}
