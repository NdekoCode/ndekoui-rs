use super::placement::{Axis, PhysicalSide};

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

    pub(crate) fn right(self) -> f64 {
        self.x + self.width
    }

    pub(crate) fn bottom(self) -> f64 {
        self.y + self.height
    }
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sides {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Sides {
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

    pub(super) fn start_of(self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.left,
            Axis::Y => self.top,
        }
    }

    pub(super) fn end_of(self, axis: Axis) -> f64 {
        match axis {
            Axis::X => self.right,
            Axis::Y => self.bottom,
        }
    }
}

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
