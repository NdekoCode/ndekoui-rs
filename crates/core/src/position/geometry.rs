//! Boxes and sides in CSS pixels, and how far a box spills out of the box
//! it must stay in, as floating-ui's `detectOverflow` measures it.

use super::placement::{Axis, PhysicalSide};

/// A box: its top left corner and its size, in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub(super) fn start(self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.x,
            Axis::Y => self.y,
        }
    }

    pub(super) fn length(self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.width,
            Axis::Y => self.height,
        }
    }

    /// The box's right edge, as a `DOMRect`'s `right` reads it.
    pub(crate) fn right(self) -> f64 {
        self.x + self.width
    }

    /// The box's bottom edge, as a `DOMRect`'s `bottom` reads it.
    pub(crate) fn bottom(self) -> f64 {
        self.y + self.height
    }
}

/// A width and a height, in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub(super) fn length(self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.width,
            Axis::Y => self.height,
        }
    }
}

/// A length for each side of a box, such as the room a popup keeps from
/// the edges it must stay in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sides {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Sides {
    /// The same length on every side.
    pub const fn all(length: f64) -> Self {
        Self {
            top: length,
            right: length,
            bottom: length,
            left: length,
        }
    }

    pub(super) fn of(self, side: PhysicalSide) -> f64 {
        match side {
            PhysicalSide::Top => self.top,
            PhysicalSide::Right => self.right,
            PhysicalSide::Bottom => self.bottom,
            PhysicalSide::Left => self.left,
        }
    }

    /// The length at the start of `axis`: the top or the left.
    pub(super) fn start_of(self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.left,
            Axis::Y => self.top,
        }
    }

    /// The length at the end of `axis`: the bottom or the right.
    pub(super) fn end_of(self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.right,
            Axis::Y => self.bottom,
        }
    }
}

/// Where the positioner's offset parent sits in the viewport: a point of
/// the offset parent lands at `point * scale + origin` in the viewport.
/// The offset parent is the window for a positioner in a portal, which
/// leaves the scale at 1 and puts the origin at minus the page's scroll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin_x: f64,
    pub origin_y: f64,
    pub scale_x: f64,
    pub scale_y: f64,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            origin_x: 0.0,
            origin_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
        }
    }
}

impl Frame {
    fn to_viewport(self, rect: Rect) -> Rect {
        let x = rect.x * self.scale_x + self.origin_x;
        let y = rect.y * self.scale_y + self.origin_y;
        let width = rect.width * self.scale_x;
        let height = rect.height * self.scale_y;
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}

/// How far `rect`, a box of the offset parent, spills past each side of
/// `boundary`, a box of the viewport, keeping `padding` free: a positive
/// length overflows.
pub(super) fn overflow_of(rect: Rect, boundary: Rect, padding: Sides, frame: Frame) -> Sides {
    let drawn = frame.to_viewport(rect);
    let top = (boundary.y - drawn.y + padding.top) / frame.scale_y;
    let bottom = (drawn.bottom() - boundary.bottom() + padding.bottom) / frame.scale_y;
    let left = (boundary.x - drawn.x + padding.left) / frame.scale_x;
    let right = (drawn.right() - boundary.right() + padding.right) / frame.scale_x;
    Sides {
        top,
        right,
        bottom,
        left,
    }
}
