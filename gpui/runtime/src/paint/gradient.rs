//! Gradients, masks and grain, written as svg for GPUI's own renderer.

use std::fmt::Write as _;
use std::hash::{Hash, Hasher};

use gpui::{Hsla, Pixels, Size};

use super::color::{Lab, hex, transparent};

/// Steps added between two stops, so that the straight lines of svg follow oklab.
const STEPS: usize = 4;
const WEDGES: usize = 180;
const FULL_TURN: f32 = 360.0;
/// Hides the seam between two wedges of a conic gradient.
const OVERLAP: f32 = 0.35;
const HARD_STOP: f32 = 0.004;

/// A side of a box, for what fades towards it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}

/// Everything in shares of the box: `center: (0.5, 0.0)` is the middle of the top edge.
#[derive(Clone, Debug, PartialEq)]
pub struct RadialGradient {
    pub center: (f32, f32),
    pub radius: (f32, f32),
    pub stops: Vec<(Hsla, f32)>,
}

impl RadialGradient {
    /// From the middle to the corners, as `radial-gradient(..)` does without a shape.
    pub fn new(stops: impl Into<Vec<(Hsla, f32)>>) -> Self {
        let corner = std::f32::consts::FRAC_1_SQRT_2;
        Self {
            center: (0.5, 0.5),
            radius: (corner, corner),
            stops: stops.into(),
        }
    }

    pub fn at(mut self, x: f32, y: f32) -> Self {
        self.center = (x, y);
        self
    }

    pub fn radius(mut self, x: f32, y: f32) -> Self {
        self.radius = (x, y);
        self
    }
}

/// `conic-gradient(from 90deg at 50% 50%, ..)`.
#[derive(Clone, Debug, PartialEq)]
pub struct ConicGradient {
    pub from: f32,
    pub center: (f32, f32),
    pub stops: Vec<(Hsla, f32)>,
}

impl ConicGradient {
    pub fn new(from: f32, stops: impl Into<Vec<(Hsla, f32)>>) -> Self {
        Self {
            from,
            center: (0.5, 0.5),
            stops: stops.into(),
        }
    }
}

/// One background image. In a list the first one is on top, as in CSS.
#[derive(Clone, Debug, PartialEq)]
pub enum Layer {
    /// CSS degrees: 180 goes to the bottom.
    Linear(f32, Vec<(Hsla, f32)>),
    Radial(RadialGradient),
    Conic(ConicGradient),
}

/// Transparent up to `from`, opaque after `to`, in shares measured from that side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fade {
    pub side: Edge,
    pub from: f32,
    pub to: f32,
}

/// A whole background: what an image is drawn from, and what it is cached by.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Recipe {
    pub layers: Vec<Layer>,
    pub fades: Vec<Fade>,
    pub has_grain: bool,
    pub opacity: f32,
    pub blur: f32,
}

impl Layer {
    pub(crate) fn stops(&self) -> &[(Hsla, f32)] {
        match self {
            Self::Linear(_, stops) => stops,
            Self::Radial(radial) => &radial.stops,
            Self::Conic(conic) => &conic.stops,
        }
    }

    pub(crate) fn stops_mut(&mut self) -> &mut Vec<(Hsla, f32)> {
        match self {
            Self::Linear(_, stops) => stops,
            Self::Radial(radial) => &mut radial.stops,
            Self::Conic(conic) => &mut conic.stops,
        }
    }

    fn is_sharp(&self) -> bool {
        let is_conic = matches!(self, Self::Conic(_));
        let has_edge = self
            .stops()
            .windows(2)
            .any(|pair| (pair[1].1 - pair[0].1).abs() < HARD_STOP);
        is_conic || has_edge
    }

    fn hash_into(&self, hasher: &mut impl Hasher) {
        let numbers = match self {
            Self::Linear(angle, _) => [0.0, *angle, 0.0, 0.0, 0.0],
            Self::Radial(radial) => [
                1.0,
                radial.center.0,
                radial.center.1,
                radial.radius.0,
                radial.radius.1,
            ],
            Self::Conic(conic) => [2.0, conic.from, conic.center.0, conic.center.1, 0.0],
        };
        for number in numbers {
            number.to_bits().hash(hasher);
        }
        for (color, place) in self.stops() {
            color.hash(hasher);
            place.to_bits().hash(hasher);
        }
    }
}

impl Recipe {
    /// Soft shapes are drawn small and stretched: nobody sees the difference, and it costs little.
    pub(crate) fn is_soft(&self) -> bool {
        let is_sharp = self.layers.iter().any(Layer::is_sharp);
        let is_blurred = self.blur >= 4.0;
        let has_detail = is_sharp && !is_blurred;
        !self.has_grain && !has_detail
    }

    pub(crate) fn hash_into(&self, hasher: &mut impl Hasher) {
        for layer in &self.layers {
            layer.hash_into(hasher);
        }
        for fade in &self.fades {
            fade.side.hash(hasher);
            fade.from.to_bits().hash(hasher);
            fade.to.to_bits().hash(hasher);
        }
        self.has_grain.hash(hasher);
        self.opacity.to_bits().hash(hasher);
        self.blur.to_bits().hash(hasher);
    }

    /// `margin` is the room left around the box for the blur.
    pub(crate) fn svg(&self, size: Size<Pixels>, margin: f32) -> String {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let full_width = width + 2.0 * margin;
        let full_height = height + 2.0 * margin;
        let mut defs = String::new();
        let mut shapes = String::new();
        // The last layer of the list is the one at the back.
        for (index, layer) in self.layers.iter().enumerate().rev() {
            write_layer(&mut defs, &mut shapes, index, layer, (width, height));
        }
        let mut open = String::new();
        let mut close = String::new();
        for (index, fade) in self.fades.iter().enumerate() {
            write_fade(&mut defs, index, *fade, (width, height));
            push(&mut open, format_args!(r#"<g mask="url(#m{index})">"#));
            close.push_str("</g>");
        }
        if self.has_grain {
            write_grain(&mut defs, (width, height));
            open.push_str(r#"<g mask="url(#grain)">"#);
            close.push_str("</g>");
        }
        if self.blur > 0.0 {
            let blur = self.blur;
            push(
                &mut defs,
                format_args!(
                    r#"<filter id="blur" filterUnits="userSpaceOnUse" x="-{margin}" y="-{margin}" width="{full_width}" height="{full_height}"><feGaussianBlur stdDeviation="{blur}"/></filter>"#
                ),
            );
            open.insert_str(0, r#"<g filter="url(#blur)">"#);
            close.push_str("</g>");
        }
        let opacity = self.opacity;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{full_width}" height="{full_height}" viewBox="-{margin} -{margin} {full_width} {full_height}"><defs>{defs}</defs><g opacity="{opacity}">{open}{shapes}{close}</g></svg>"#
        )
    }
}

fn push(text: &mut String, arguments: std::fmt::Arguments) {
    let written = text.write_fmt(arguments);
    debug_assert!(written.is_ok());
}

/// Stops with oklab steps in between. A clear stop takes the colour of its neighbour.
pub(crate) fn stepped(stops: &[(Hsla, f32)]) -> Vec<(Hsla, f32)> {
    let mut all = Vec::with_capacity(stops.len() * STEPS);
    for pair in stops.windows(2) {
        let [(from, start), (to, end)] = [pair[0], pair[1]];
        let first = Lab::from(from);
        let last = Lab::from(to);
        let clear_start = Lab::from(tinted(from, to));
        let is_edge = (end - start).abs() < HARD_STOP;
        if is_edge {
            all.push((from, start));
            all.push((to, end));
            continue;
        }
        all.push((Hsla::from(clear_start), start));
        for step in 1..STEPS {
            let share = step as f32 / STEPS as f32;
            let color = Hsla::from(first.toward(last, share));
            all.push((color, start + (end - start) * share));
        }
        all.push((tinted(to, from), end));
    }
    if let [only] = stops {
        all.push(*only);
    }
    all
}

/// The colour itself, or the other one made clear when this one cannot be seen.
pub(crate) fn tinted(color: Hsla, neighbour: Hsla) -> Hsla {
    if color.is_transparent() {
        return neighbour.alpha(0.0);
    }
    color
}

fn write_stops(defs: &mut String, stops: &[(Hsla, f32)]) {
    for (color, place) in stepped(stops) {
        let ink = hex(color);
        let alpha = color.a;
        push(
            defs,
            format_args!(r#"<stop offset="{place}" stop-color="{ink}" stop-opacity="{alpha}"/>"#),
        );
    }
}

/// The two ends of the line of a CSS linear gradient.
fn line_of(angle: f32, (width, height): (f32, f32)) -> [f32; 4] {
    let radians = angle.to_radians();
    let across = radians.sin();
    let down = -radians.cos();
    let half = (width * across.abs() + height * down.abs()) / 2.0;
    let x = width / 2.0;
    let y = height / 2.0;
    [
        x - across * half,
        y - down * half,
        x + across * half,
        y + down * half,
    ]
}

fn write_layer(
    defs: &mut String,
    shapes: &mut String,
    index: usize,
    layer: &Layer,
    size: (f32, f32),
) {
    let (width, height) = size;
    match layer {
        Layer::Linear(angle, stops) => {
            let [x1, y1, x2, y2] = line_of(*angle, size);
            push(
                defs,
                format_args!(
                    r#"<linearGradient id="l{index}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">"#
                ),
            );
            write_stops(defs, stops);
            defs.push_str("</linearGradient>");
        }
        Layer::Radial(radial) => {
            let x = radial.center.0 * width;
            let y = radial.center.1 * height;
            let across = (radial.radius.0 * width).max(0.01);
            let down = (radial.radius.1 * height).max(0.01);
            push(
                defs,
                format_args!(
                    r#"<radialGradient id="l{index}" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate({x} {y}) scale({across} {down})">"#
                ),
            );
            write_stops(defs, &radial.stops);
            defs.push_str("</radialGradient>");
        }
        Layer::Conic(conic) => {
            push(
                defs,
                format_args!(
                    r#"<clipPath id="c{index}"><rect width="{width}" height="{height}"/></clipPath>"#
                ),
            );
            write_wedges(shapes, index, conic, size);
            return;
        }
    }
    push(
        shapes,
        format_args!(r#"<rect width="{width}" height="{height}" fill="url(#l{index})"/>"#),
    );
}

/// Svg has no conic gradient: thin slices, each of one colour.
fn write_wedges(shapes: &mut String, index: usize, conic: &ConicGradient, size: (f32, f32)) {
    let (width, height) = size;
    let x = conic.center.0 * width;
    let y = conic.center.1 * height;
    let reach = width.hypot(height) * 1.5;
    push(shapes, format_args!(r#"<g clip-path="url(#c{index})">"#));
    let slice = FULL_TURN / WEDGES as f32;
    for wedge in 0..WEDGES {
        let place = (wedge as f32 + 0.5) / WEDGES as f32;
        let color = color_at(&conic.stops, place);
        let is_clear = color.is_transparent();
        if is_clear {
            continue;
        }
        let start = (conic.from + wedge as f32 * slice).to_radians();
        let end = (conic.from + (wedge + 1) as f32 * slice + OVERLAP).to_radians();
        let x1 = x + start.sin() * reach;
        let y1 = y - start.cos() * reach;
        let x2 = x + end.sin() * reach;
        let y2 = y - end.cos() * reach;
        let ink = hex(color);
        let alpha = color.a;
        push(
            shapes,
            format_args!(
                r#"<path d="M{x} {y}L{x1} {y1}L{x2} {y2}Z" fill="{ink}" fill-opacity="{alpha}"/>"#
            ),
        );
    }
    shapes.push_str("</g>");
}

/// The colour of a gradient at one place of its line.
pub(crate) fn color_at(stops: &[(Hsla, f32)], place: f32) -> Hsla {
    let Some(first) = stops.first() else {
        return transparent();
    };
    let is_before = place <= first.1;
    if is_before {
        return first.0;
    }
    for pair in stops.windows(2) {
        let [(from, start), (to, end)] = [pair[0], pair[1]];
        let is_inside = place <= end;
        if !is_inside {
            continue;
        }
        let share = (place - start) / (end - start).max(f32::EPSILON);
        let color = Lab::from(from).toward(Lab::from(to), share);
        return Hsla::from(color);
    }
    stops[stops.len() - 1].0
}

fn write_fade(defs: &mut String, index: usize, fade: Fade, (width, height): (f32, f32)) {
    let (x1, y1, x2, y2) = match fade.side {
        Edge::Top => (0, 0, 0, 1),
        Edge::Bottom => (0, 1, 0, 0),
        Edge::Left => (0, 0, 1, 0),
        Edge::Right => (1, 0, 0, 0),
    };
    let from = fade.from;
    let to = fade.to;
    push(
        defs,
        format_args!(
            r##"<linearGradient id="f{index}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"><stop offset="{from}" stop-color="#fff" stop-opacity="0"/><stop offset="{to}" stop-color="#fff"/></linearGradient><mask id="m{index}" maskUnits="userSpaceOnUse" x="0" y="0" width="{width}" height="{height}"><rect width="{width}" height="{height}" fill="url(#f{index})"/></mask>"##
        ),
    );
}

/// The grain of `grain-wash`: the same noise, on the same 180 px tile.
fn write_grain(defs: &mut String, (width, height): (f32, f32)) {
    push(
        defs,
        format_args!(
            r##"<filter id="noise" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed="11" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 2.4 0 0 0 -.45"/></filter><pattern id="tile" width="180" height="180" patternUnits="userSpaceOnUse"><rect width="180" height="180" filter="url(#noise)"/></pattern><mask id="grain" maskUnits="userSpaceOnUse" x="0" y="0" width="{width}" height="{height}"><rect width="{width}" height="{height}" fill="url(#tile)"/></mask>"##
        ),
    );
}
