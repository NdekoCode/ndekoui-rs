use gpui::{
    Background, Bounds, Path, PathBuilder, Pixels, Point, Window, linear_color_stop,
    linear_gradient, point, px,
};
use ndekoui_gpui::prelude::Hsla;

use super::geometry::ScenePoint;

pub type Place = Point<Pixels>;

/// A point of the scene, given in shares of its box.
pub fn place_in(bounds: Bounds<Pixels>, share: ScenePoint) -> Place {
    let across = bounds.size.width * share.x as f32;
    let down = bounds.size.height * share.y as f32;
    point(bounds.left() + across, bounds.top() + down)
}

pub fn length_between(from: Place, to: Place) -> f32 {
    let across = f32::from(to.x - from.x);
    let down = f32::from(to.y - from.y);
    across.hypot(down)
}

/// The point `distance` pixels after `from`, on the way to `to`.
pub fn place_along(from: Place, to: Place, distance: f32) -> Place {
    let length = length_between(from, to).max(f32::EPSILON);
    let share = distance / length;
    let across = (to.x - from.x) * share;
    let down = (to.y - from.y) * share;
    point(from.x + across, from.y + down)
}

pub fn stroke_line(
    from: Place,
    to: Place,
    width: f32,
    color: impl Into<Background>,
    window: &mut Window,
) {
    let mut line = PathBuilder::stroke(px(width));
    line.move_to(from);
    line.line_to(to);
    if let Ok(line) = line.build() {
        window.paint_path(line, color);
    }
}

/// A gradient along the longest side of a slanted line follows the line too.
fn light_angle_of(tail: Place, head: Place) -> f32 {
    let across = f32::from(head.x - tail.x);
    let down = f32::from(head.y - tail.y);
    let is_wide = across.abs() >= down.abs();
    match (is_wide, across >= 0.0, down >= 0.0) {
        (true, true, _) => 90.0,
        (true, false, _) => 270.0,
        (false, _, true) => 180.0,
        (false, _, false) => 0.0,
    }
}

/// A short light, brightest at its head and gone at its tail.
pub fn stroke_light(tail: Place, head: Place, width: f32, color: Hsla, window: &mut Window) {
    let is_unseen = color.a <= 0.0 || length_between(tail, head) < 0.5;
    if is_unseen {
        return;
    }
    let angle = light_angle_of(tail, head);
    let faded = linear_color_stop(color.alpha(0.0), 0.0);
    let bright = linear_color_stop(color, 1.0);
    let light = linear_gradient(angle, faded, bright);
    stroke_line(tail, head, width, light, window);
}

const ELLIPSE_SIDES: usize = 48;

const CORNER_STEPS: usize = 8;

fn closed_path(mut path: PathBuilder, corners: &[Place]) -> Option<Path> {
    path.add_polygon(corners, true);
    path.build().ok()
}

/// An ellipse, filled or stroked as `path` says.
pub fn ellipse(path: PathBuilder, center: Place, across: f32, down: f32) -> Option<Path> {
    let mut corners = Vec::with_capacity(ELLIPSE_SIDES);
    for side in 0..ELLIPSE_SIDES {
        let turn = side as f32 / ELLIPSE_SIDES as f32;
        let angle = turn * std::f32::consts::TAU;
        let left = center.x + px(across * angle.cos());
        let top = center.y + px(down * angle.sin());
        corners.push(point(left, top));
    }
    closed_path(path, &corners)
}

/// A box with round corners, around a middle that may lean.
#[derive(Clone, Copy)]
pub struct LeaningBox {
    /// Where the drawing turns.
    pub pivot: Place,
    pub degrees: f32,
    /// The middle of the box, from the pivot.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
}

impl LeaningBox {
    fn turned(&self, across: f32, down: f32) -> Place {
        let (sine, cosine) = self.degrees.to_radians().sin_cos();
        let left = across * cosine - down * sine;
        let top = across * sine + down * cosine;
        point(self.pivot.x + px(left), self.pivot.y + px(top))
    }

    pub fn fill(&self, color: Hsla, window: &mut Window) {
        let short_side = self.width.min(self.height);
        let radius = self.radius.min(short_side / 2.0);
        let across = self.width / 2.0 - radius;
        let down = self.height / 2.0 - radius;
        let middles = [
            (across, down),
            (-across, down),
            (-across, -down),
            (across, -down),
        ];
        let mut corners = Vec::with_capacity(middles.len() * (CORNER_STEPS + 1));
        for (corner, (middle_x, middle_y)) in middles.into_iter().enumerate() {
            for step in 0..=CORNER_STEPS {
                let quarters = corner as f32 + step as f32 / CORNER_STEPS as f32;
                let angle = quarters * std::f32::consts::FRAC_PI_2;
                let left = self.x + middle_x + radius * angle.cos();
                let top = self.y + middle_y + radius * angle.sin();
                corners.push(self.turned(left, top));
            }
        }
        if let Some(shape) = closed_path(PathBuilder::fill(), &corners) {
            window.paint_path(shape, color);
        }
    }
}
