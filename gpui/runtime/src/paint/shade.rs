//! Paints a box as CSS does: shadows outside only, rings, a turned shape when it is turned.

use std::f32::consts::{FRAC_PI_2, PI};

use gpui::{
    Background, BorderStyle, Bounds, BoxShadow, ColorSpace, ContentMask, Corners, Edges, Hsla,
    Path, PathBuilder, Pixels, Point, Window, linear_color_stop, linear_gradient, point, px, quad,
    size,
};

use super::gradient::{Layer, tinted};
use crate::look::env;

/// GPUI's blur is the softness of the shadow itself: CSS writes twice that number.
const CSS_BLUR: f32 = 0.5;
/// A shadow is gone after three times its softness.
const REACH: f32 = 3.0;
/// A quarter of a circle, as a cubic curve.
const KAPPA: f32 = 0.552_284_8;
const MOST_ROWS: usize = 48;
const RIGHT_ANGLE: f32 = 90.0;
const NEAR: f32 = 0.01;
/// How far the shadow of a turned box fades on each side of its edge, in shares of its softness.
const TURNED_REACH: f32 = 1.8;
const TURNED_STEPS: usize = 6;
/// The points of a round corner.
const CURVE_STEPS: usize = 16;

/// The box on the screen: scaled already, turned around its middle by `degrees`.
#[derive(Clone, Copy)]
pub(crate) struct Shape {
    pub bounds: Bounds<Pixels>,
    pub corners: Corners<Pixels>,
    pub degrees: f32,
}

fn grown_corner(corner: Pixels, room: Pixels) -> Pixels {
    let is_square = corner <= px(0.0);
    if is_square {
        return px(0.0);
    }
    (corner + room).max(px(0.0))
}

impl Shape {
    pub fn is_turned(&self) -> bool {
        self.degrees.abs() > NEAR
    }

    /// What is seen of the shape inside the round boxes above it.
    pub fn cut(self) -> Self {
        if self.is_turned() {
            return self;
        }
        let (bounds, corners) = env::seen_in_round(self.bounds, self.corners);
        Self {
            bounds,
            corners,
            ..self
        }
    }

    /// Whether a straight cut goes through one of its round corners.
    fn has_curve_across(&self, cut: &Bounds<Pixels>) -> bool {
        if self.is_turned() {
            return false;
        }
        let own = self.bounds;
        let seen = own.intersect(cut);
        if seen.is_empty() {
            return false;
        }
        let corners = [
            (self.corners.top_left, seen.origin - own.origin),
            (self.corners.top_right, seen.top_right() - own.top_right()),
            (
                self.corners.bottom_right,
                seen.bottom_right() - own.bottom_right(),
            ),
            (
                self.corners.bottom_left,
                seen.bottom_left() - own.bottom_left(),
            ),
        ];
        corners.iter().any(|(radius, away)| {
            let depth = away.x.abs().max(away.y.abs());
            depth > px(1.0) && depth < *radius
        })
    }

    /// Its outline as points, clockwise.
    fn points(&self) -> Vec<Point<Pixels>> {
        let bounds = self.bounds;
        let corners = self.corners.clamp_radii_for_quad_size(bounds.size);
        // Each corner: where it is, its radius, the way to its center and the angle it starts at.
        let turns = [
            (bounds.origin, corners.top_left, (1.0, 1.0), PI),
            (
                bounds.top_right(),
                corners.top_right,
                (-1.0, 1.0),
                -FRAC_PI_2,
            ),
            (
                bounds.bottom_right(),
                corners.bottom_right,
                (-1.0, -1.0),
                0.0,
            ),
            (
                bounds.bottom_left(),
                corners.bottom_left,
                (1.0, -1.0),
                FRAC_PI_2,
            ),
        ];
        let mut points = Vec::with_capacity(4 * (CURVE_STEPS + 1));
        for (corner, radius, (across, down), start) in turns {
            let center = corner + point(radius * across, radius * down);
            for step in 0..=CURVE_STEPS {
                let share = step as f32 / CURVE_STEPS as f32;
                let angle = start + share * FRAC_PI_2;
                points.push(center + point(radius * angle.cos(), radius * angle.sin()));
            }
        }
        points
    }

    /// The shape with more room around it, its corners following.
    pub fn grown(self, room: Pixels) -> Self {
        Self {
            bounds: self.bounds.dilate(room),
            corners: self.corners.map(|corner| grown_corner(*corner, room)),
            degrees: self.degrees,
        }
    }

    /// Moved along its own sides.
    fn moved(self, offset: Point<Pixels>) -> Self {
        let center = self.bounds.center();
        let shift = self.turned(center + offset) - center;
        Self {
            bounds: self.bounds + shift,
            ..self
        }
    }

    fn turned(&self, place: Point<Pixels>) -> Point<Pixels> {
        let center = self.bounds.center();
        let turn = self.degrees.to_radians();
        let across = place.x - center.x;
        let down = place.y - center.y;
        let x = across * turn.cos() - down * turn.sin();
        let y = across * turn.sin() + down * turn.cos();
        point(center.x + x, center.y + y)
    }

    fn trace(&self, mut builder: PathBuilder) -> Option<Path> {
        self.draw_outline(&mut builder);
        builder.build().ok()
    }

    fn draw_outline(&self, builder: &mut PathBuilder) {
        let bounds = self.bounds;
        let corners = self.corners.clamp_radii_for_quad_size(bounds.size);
        let right = point(px(1.0), px(0.0));
        let down = point(px(0.0), px(1.0));
        let left = point(px(-1.0), px(0.0));
        let up = point(px(0.0), px(-1.0));
        // Each corner: where it is, its radius, the way in and the way out.
        let turns = [
            (bounds.top_right(), corners.top_right, right, down),
            (bounds.bottom_right(), corners.bottom_right, down, left),
            (bounds.bottom_left(), corners.bottom_left, left, up),
            (bounds.origin, corners.top_left, up, right),
        ];
        let start = bounds.origin + right * f32::from(corners.top_left);
        builder.move_to(self.turned(start));
        for (corner, radius, way_in, way_out) in turns {
            let radius = f32::from(radius);
            let pull = radius * (1.0 - KAPPA);
            let from = corner - way_in * radius;
            let to = corner + way_out * radius;
            builder.line_to(self.turned(from));
            builder.cubic_bezier_to(
                self.turned(to),
                self.turned(corner - way_in * pull),
                self.turned(corner + way_out * pull),
            );
        }
        builder.close();
    }
}

/// The veil of a crop or of a tour: a shadow wider than the round box that cuts it, which GPUI
/// would only cut straight.
fn paint_wide_shadow(shape: Shape, shadow: &BoxShadow, window: &mut Window) -> bool {
    let Some((bounds, corners)) = env::round() else {
        return false;
    };
    let reach = shape.bounds.dilate(shadow.spread_radius);
    let covers = reach.intersect(&bounds) == bounds;
    let hole = shape.bounds.intersect(&bounds);
    let is_inside = hole == shape.bounds;
    if !covers || !is_inside {
        return false;
    }
    let around = Shape {
        bounds,
        corners,
        degrees: 0.0,
    };
    let mut builder = PathBuilder::fill();
    around.draw_outline(&mut builder);
    shape.draw_outline(&mut builder);
    let Ok(path) = builder.build() else {
        return false;
    };
    window.paint_path(path, shadow.color);
    true
}

pub(crate) fn paint_fill(shape: Shape, color: Background, window: &mut Window) {
    if color.is_transparent() {
        return;
    }
    if shape.is_turned() {
        if let Some(path) = shape.trace(PathBuilder::fill()) {
            window.paint_path(path, color);
        }
        return;
    }
    window.paint_quad(quad(
        shape.bounds,
        shape.corners,
        color,
        Edges::default(),
        gpui::transparent_black(),
        BorderStyle::default(),
    ));
}

/// The part of a shape seen inside the round box above it. GPUI only cuts straight, so a curve
/// that crosses the edge of that box, as a circle half out of a card, is drawn point by point.
pub(crate) fn paint_seen(shape: Shape, color: Background, window: &mut Window) {
    let around = env::round().filter(|(cut, _)| shape.has_curve_across(cut));
    let Some((bounds, corners)) = around else {
        paint_fill(shape.cut(), color, window);
        return;
    };
    let around = Shape {
        bounds,
        corners,
        degrees: 0.0,
    };
    let seen = common_part(shape.points(), &around.points());
    let mut builder = PathBuilder::fill();
    builder.add_polygon(&seen, true);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// On which side of the line from `from` to `to` a place is: over zero is inside.
fn side_of(from: Point<Pixels>, to: Point<Pixels>, place: Point<Pixels>) -> f32 {
    let along = to - from;
    let away = place - from;
    let across = f32::from(along.x) * f32::from(away.y);
    let down = f32::from(along.y) * f32::from(away.x);
    across - down
}

/// What two convex outlines cover together.
fn common_part(outline: Vec<Point<Pixels>>, around: &[Point<Pixels>]) -> Vec<Point<Pixels>> {
    let mut seen = outline;
    for (index, from) in around.iter().enumerate() {
        let to = around[(index + 1) % around.len()];
        let mut kept = Vec::with_capacity(seen.len() + 1);
        for (index, place) in seen.iter().enumerate() {
            let next = seen[(index + 1) % seen.len()];
            let side = side_of(*from, to, *place);
            let next_side = side_of(*from, to, next);
            if side >= 0.0 {
                kept.push(*place);
            }
            let is_crossing = (side >= 0.0) != (next_side >= 0.0);
            if is_crossing {
                let share = side / (side - next_side);
                kept.push(*place + (next - *place) * share);
            }
        }
        seen = kept;
    }
    seen
}

/// A line of one width around the box, `gap` away from its edge. Under zero it is inside.
pub(crate) fn paint_band(
    shape: Shape,
    gap: Pixels,
    width: Pixels,
    color: Hsla,
    style: BorderStyle,
    window: &mut Window,
) {
    let is_unseen = width <= px(0.0) || color.is_transparent();
    if is_unseen {
        return;
    }
    if shape.is_turned() {
        let middle = shape.grown(gap + width / 2.0);
        if let Some(path) = middle.trace(PathBuilder::stroke(width)) {
            window.paint_path(path, color);
        }
        return;
    }
    let outer = shape.grown(gap + width);
    window.paint_quad(quad(
        outer.bounds,
        outer.corners,
        gpui::transparent_black(),
        Edges::all(width),
        color,
        style,
    ));
}

fn softened(shadow: &BoxShadow) -> BoxShadow {
    BoxShadow {
        blur_radius: shadow.blur_radius * CSS_BLUR,
        ..shadow.clone()
    }
}

/// The inset ones, ready for GPUI: it paints a list from the back.
pub(crate) fn inset_shadows(shadows: &[BoxShadow]) -> Vec<BoxShadow> {
    let inset = shadows.iter().rev().filter(|shadow| shadow.inset);
    inset.map(softened).collect()
}

/// A shadow that is only a line around the box.
fn is_line(shadow: &BoxShadow) -> bool {
    let is_centred = shadow.offset == Point::default();
    let is_sharp = shadow.blur_radius == px(0.0);
    is_centred && is_sharp && shadow.spread_radius > px(0.0)
}

/// The shadows outside the box. When the box can be seen through they stop at its edge.
pub(crate) fn paint_shadows(
    shape: Shape,
    shadows: &[BoxShadow],
    is_see_through: bool,
    window: &mut Window,
) {
    for shadow in shadows.iter().rev() {
        let is_unseen = shadow.inset || shadow.color.is_transparent();
        if is_unseen {
            continue;
        }
        if is_line(shadow) {
            if paint_wide_shadow(shape, shadow, window) {
                continue;
            }
            let width = shadow.spread_radius;
            let style = BorderStyle::default();
            paint_band(shape, px(0.0), width, shadow.color, style, window);
            continue;
        }
        let shadow = softened(shadow);
        if shape.is_turned() {
            paint_turned_shadow(shape, &shadow, is_see_through, window);
        } else if is_see_through {
            paint_around(shape, &shadow, window);
        } else {
            paint_shadow(shape, &shadow, window);
        }
    }
}

/// GPUI only softens upright boxes: a turned shadow is a pile of shapes, each a little larger.
fn paint_turned_shadow(
    shape: Shape,
    shadow: &BoxShadow,
    is_see_through: bool,
    window: &mut Window,
) {
    let softness = shadow.blur_radius * TURNED_REACH;
    let color = shadow.color.opacity(1.0 / TURNED_STEPS as f32);
    let cast = shape.moved(shadow.offset);
    for step in 0..TURNED_STEPS {
        let share = (step as f32 + 0.5) / TURNED_STEPS as f32;
        let room = shadow.spread_radius + softness * (1.0 - share * 2.0);
        if is_see_through {
            paint_band(shape, px(0.0), room, color, BorderStyle::default(), window);
            continue;
        }
        let layer = cast.grown(room);
        let is_empty = layer.bounds.size.width <= px(0.0) || layer.bounds.size.height <= px(0.0);
        if !is_empty {
            paint_fill(layer, color.into(), window);
        }
    }
}

fn paint_shadow(shape: Shape, shadow: &BoxShadow, window: &mut Window) {
    let spread = shadow.spread_radius;
    let corners = shape.corners.map(|corner| grown_corner(*corner, spread));
    window.paint_drop_shadows(shape.bounds, corners, std::slice::from_ref(shadow));
}

fn paint_around(shape: Shape, shadow: &BoxShadow, window: &mut Window) {
    let reach = shadow.blur_radius * REACH + shadow.spread_radius.max(px(0.0));
    let cast = (shape.bounds + shadow.offset).dilate(reach);
    let scale = window.scale_factor();
    for area in areas_around(shape, cast) {
        let mask = ContentMask {
            bounds: on_pixels(area, scale),
        };
        window.with_content_mask(Some(mask), |window| paint_shadow(shape, shadow, window));
    }
}

fn between(left: Pixels, top: Pixels, right: Pixels, bottom: Pixels) -> Bounds<Pixels> {
    Bounds::from_corners(point(left, top), point(right, bottom))
}

/// The same box with its sides between two pixels: no line shows where two boxes meet.
fn on_pixels(area: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let snapped = |place: Pixels| px((f32::from(place) * scale).round() / scale);
    between(
        snapped(area.left()),
        snapped(area.top()),
        snapped(area.right()),
        snapped(area.bottom()),
    )
}

/// Cuts what surrounds the box into rectangles. Round corners take a few thin rows.
fn areas_around(shape: Shape, cast: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let bounds = shape.bounds;
    let (left, right) = (cast.left(), cast.right());
    let mut areas = vec![
        between(left, cast.top(), right, bounds.top()),
        between(left, bounds.bottom(), right, cast.bottom()),
        between(left, bounds.top(), bounds.left(), bounds.bottom()),
        between(bounds.right(), bounds.top(), right, bounds.bottom()),
    ];
    let corners = shape.corners.clamp_radii_for_quad_size(bounds.size);
    let all = [
        (corners.top_left, true, true),
        (corners.top_right, false, true),
        (corners.bottom_left, true, false),
        (corners.bottom_right, false, false),
    ];
    for (radius, is_left, is_top) in all {
        corner_rows(&mut areas, bounds, radius, is_left, is_top);
    }
    areas.retain(|area| area.size.width > px(0.0) && area.size.height > px(0.0));
    areas
}

fn corner_rows(
    areas: &mut Vec<Bounds<Pixels>>,
    bounds: Bounds<Pixels>,
    radius: Pixels,
    is_left: bool,
    is_top: bool,
) {
    let count = (f32::from(radius).ceil() as usize).min(MOST_ROWS);
    let height = radius / count.max(1) as f32;
    for row in 0..count {
        let start = height * row as f32;
        let middle = f32::from(radius - start - height / 2.0);
        let full = f32::from(radius);
        let inside = (full * full - middle * middle).max(0.0).sqrt();
        let width = px(full - inside);
        let x = if is_left {
            bounds.left()
        } else {
            bounds.right() - width
        };
        let y = if is_top {
            bounds.top() + start
        } else {
            bounds.bottom() - start - height
        };
        areas.push(Bounds::new(point(x, y), size(width, height)));
    }
}

/// GPUI draws a gradient of two colours along a side by itself: it needs no image.
pub(crate) fn plain_gradient(layers: &[Layer]) -> Option<Background> {
    let [Layer::Linear(angle, stops)] = layers else {
        return None;
    };
    let [(from, start), (to, end)] = stops[..] else {
        return None;
    };
    let is_along_a_side = angle.rem_euclid(RIGHT_ANGLE) < NEAR;
    if !is_along_a_side {
        return None;
    }
    let first = linear_color_stop(tinted(from, to), start);
    let last = linear_color_stop(tinted(to, from), end);
    let angle = angle.rem_euclid(360.0);
    Some(linear_gradient(angle, first, last).color_space(ColorSpace::Oklab))
}

/// Hides what stands between a corner of a box and its curve, under the colour behind the box.
pub(crate) fn paint_outer_corners(
    shape: Shape,
    wanted: Corners<bool>,
    color: Hsla,
    window: &mut Window,
) {
    let Shape {
        bounds, corners, ..
    } = shape;
    let right = point(px(1.0), px(0.0));
    let left = point(px(-1.0), px(0.0));
    let down = point(px(0.0), px(1.0));
    let up = point(px(0.0), px(-1.0));
    let all = [
        (
            wanted.top_left,
            bounds.origin,
            corners.top_left,
            right,
            down,
        ),
        (
            wanted.top_right,
            bounds.top_right(),
            corners.top_right,
            left,
            down,
        ),
        (
            wanted.bottom_right,
            bounds.bottom_right(),
            corners.bottom_right,
            left,
            up,
        ),
        (
            wanted.bottom_left,
            bounds.bottom_left(),
            corners.bottom_left,
            right,
            up,
        ),
    ];
    for (is_wanted, corner, radius, across, along) in all {
        let is_round = radius > px(0.0);
        if !is_wanted || !is_round {
            continue;
        }
        let radius = f32::from(radius);
        let handle = radius * (1.0 - KAPPA);
        let first = corner + across * radius;
        let last = corner + along * radius;
        let mut path = PathBuilder::fill();
        path.move_to(corner);
        path.line_to(first);
        path.cubic_bezier_to(last, corner + across * handle, corner + along * handle);
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

/// Hides a side of what is drawn already, under the colour behind the element.
pub(crate) fn paint_veil(
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    angle: f32,
    color: Hsla,
    (from, to): (f32, f32),
    window: &mut Window,
) {
    let first = linear_color_stop(color, from);
    let last = linear_color_stop(color.alpha(0.0), to);
    let veil = linear_gradient(angle, first, last);
    let quad = gpui::fill(bounds, veil).corner_radii(corners);
    window.paint_quad(quad);
}
