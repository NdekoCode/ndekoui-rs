//! Paints a box as CSS does: shadows outside only, rings, a turned shape when it is turned.

use gpui::{
    Background, BorderStyle, Bounds, BoxShadow, ColorSpace, ContentMask, Corners, Edges, Hsla,
    Path, PathBuilder, Pixels, Point, Window, linear_color_stop, linear_gradient, point, px, quad,
    size,
};

use super::gradient::{Layer, tinted};

/// GPUI's blur is the softness of the shadow itself: CSS writes twice that number.
const CSS_BLUR: f32 = 0.5;
/// A shadow is gone after three times its softness.
const REACH: f32 = 3.0;
/// A quarter of a circle, as a cubic curve.
const KAPPA: f32 = 0.552_284_8;
const MOST_ROWS: usize = 12;
const RIGHT_ANGLE: f32 = 90.0;
const NEAR: f32 = 0.01;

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

    /// The shape with more room around it, its corners following.
    pub fn grown(self, room: Pixels) -> Self {
        Self {
            bounds: self.bounds.dilate(room),
            corners: self.corners.map(|corner| grown_corner(*corner, room)),
            degrees: self.degrees,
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
        builder.build().ok()
    }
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
            let width = shadow.spread_radius;
            let style = BorderStyle::default();
            paint_band(shape, px(0.0), width, shadow.color, style, window);
            continue;
        }
        let shadow = softened(shadow);
        if is_see_through {
            paint_around(shape, &shadow, window);
        } else {
            paint_shadow(shape, &shadow, window);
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
    for area in areas_around(shape, cast) {
        let mask = ContentMask { bounds: area };
        window.with_content_mask(Some(mask), |window| paint_shadow(shape, shadow, window));
    }
}

fn between(left: Pixels, top: Pixels, right: Pixels, bottom: Pixels) -> Bounds<Pixels> {
    Bounds::from_corners(point(left, top), point(right, bottom))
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

/// Hides a side of what is drawn already, under the colour behind the element.
pub(crate) fn paint_veil(
    bounds: Bounds<Pixels>,
    angle: f32,
    color: Hsla,
    (from, to): (f32, f32),
    window: &mut Window,
) {
    let first = linear_color_stop(color, from);
    let last = linear_color_stop(color.alpha(0.0), to);
    let veil = linear_gradient(angle, first, last);
    window.paint_quad(gpui::fill(bounds, veil));
}
