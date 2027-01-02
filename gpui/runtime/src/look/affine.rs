use gpui::{Bounds, Pixels, Point, Size, point, px, size};

const NEAR: f32 = 0.0005;

/// A scale, a turn and a move, as one table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Affine {
    xx: f32,
    xy: f32,
    yx: f32,
    yy: f32,
    x: f32,
    y: f32,
}

impl Affine {
    pub const SAME: Self = Self {
        xx: 1.0,
        xy: 0.0,
        yx: 0.0,
        yy: 1.0,
        x: 0.0,
        y: 0.0,
    };

    /// Scales, then turns clockwise, around `origin`.
    pub fn around(origin: Point<Pixels>, scale: Size<f32>, degrees: f32) -> Self {
        let turn = degrees.to_radians();
        let cos = turn.cos();
        let sin = turn.sin();
        let turned = Self {
            xx: cos * scale.width,
            xy: -sin * scale.height,
            yx: sin * scale.width,
            yy: cos * scale.height,
            x: 0.0,
            y: 0.0,
        };
        let moved = turned.apply(origin);
        Self {
            x: f32::from(origin.x - moved.x),
            y: f32::from(origin.y - moved.y),
            ..turned
        }
    }

    /// `inner` first, then `self`.
    pub fn after(self, inner: Self) -> Self {
        Self {
            xx: self.xx * inner.xx + self.xy * inner.yx,
            xy: self.xx * inner.xy + self.xy * inner.yy,
            yx: self.yx * inner.xx + self.yy * inner.yx,
            yy: self.yx * inner.xy + self.yy * inner.yy,
            x: self.xx * inner.x + self.xy * inner.y + self.x,
            y: self.yx * inner.x + self.yy * inner.y + self.y,
        }
    }

    pub fn apply(self, place: Point<Pixels>) -> Point<Pixels> {
        let x = f32::from(place.x);
        let y = f32::from(place.y);
        let across = self.xx * x + self.xy * y + self.x;
        let down = self.yx * x + self.yy * y + self.y;
        point(px(across), px(down))
    }

    pub fn scale(self) -> Size<f32> {
        size(self.xx.hypot(self.yx), self.xy.hypot(self.yy))
    }

    pub fn degrees(self) -> f32 {
        self.yx.atan2(self.xx).to_degrees()
    }

    pub fn is_same(self) -> bool {
        self == Self::SAME
    }

    pub fn is_turned(self) -> bool {
        self.yx.abs() > NEAR || self.xy.abs() > NEAR
    }

    /// The box around the same middle, scaled but not turned.
    pub fn upright(self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        if self.is_same() {
            return bounds;
        }
        let center = self.apply(bounds.center());
        let scale = self.scale();
        let width = bounds.size.width * scale.width;
        let height = bounds.size.height * scale.height;
        Bounds {
            origin: point(center.x - width / 2.0, center.y - height / 2.0),
            size: size(width, height),
        }
    }
}
