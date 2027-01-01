//! Svg shapes as elements: each one has a look, whose fill, stroke, dashes and opacity glide.

use std::fmt::Write as _;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Size,
    Styled, TextStyleRefinement, Window,
};

use super::color::hex;
use super::outline::{circle_length, path_length};
use super::picture::{Picture, picture};
use super::strokes::keep_strokes;
use crate::component;
use crate::component::Key;
use crate::control::Attributes;
use crate::look::{Look, Painted, cn, use_painted};
use crate::state::owner::in_row;

const TEXT_FAMILY: &str = "Helvetica Neue, Helvetica, Arial, sans-serif";

/// The places of the drawing itself beside those of its shapes.
const GROUP: usize = usize::MAX;
const INK: usize = usize::MAX - 1;

/// One shape, in the units of the drawing it is put in.
pub struct Shape {
    name: &'static str,
    attributes: String,
    content: String,
    look: Look,
    data: Vec<SharedString>,
    /// What a unit of the dashes measures, in the units of the drawing.
    dash_unit: f32,
    /// The row of the loop that gave it, and its number in that row.
    row: Option<(SharedString, usize)>,
}

fn shape(name: &'static str, attributes: String) -> Shape {
    Shape {
        name,
        attributes,
        content: String::new(),
        look: Look::new(),
        data: Vec::new(),
        dash_unit: 1.0,
        row: None,
    }
}

/// `"4 2"` or `"4,2"`. A word gives no dash.
fn dashes_of(text: &str) -> Vec<f32> {
    let steps = text.split([' ', ',']).filter(|step| !step.is_empty());
    let numbers: Result<Vec<f32>, _> = steps.map(str::parse).collect();
    numbers.unwrap_or_default()
}

/// `d` is what the `d` attribute of an svg path holds.
pub fn path(d: &str) -> Shape {
    shape("path", format!(r#"d="{d}""#))
}

pub fn circle(x: f32, y: f32, radius: f32) -> Shape {
    shape("circle", format!(r#"cx="{x}" cy="{y}" r="{radius}""#))
}

/// A circle whose centre is written as on the web, `"40%"` for a share of the drawing.
pub fn circle_at(x: &str, y: &str, radius: f32) -> Shape {
    shape("circle", format!(r#"cx="{x}" cy="{y}" r="{radius}""#))
}

pub fn ellipse(x: f32, y: f32, across: f32, down: f32) -> Shape {
    let attributes = format!(r#"cx="{x}" cy="{y}" rx="{across}" ry="{down}""#);
    shape("ellipse", attributes)
}

pub fn line(from: (f32, f32), to: (f32, f32)) -> Shape {
    let (x1, y1) = from;
    let (x2, y2) = to;
    let attributes = format!(r#"x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}""#);
    shape("line", attributes)
}

pub fn rect(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Shape {
    let attributes = format!(r#"x="{x}" y="{y}" width="{width}" height="{height}" rx="{radius}""#);
    shape("rect", attributes)
}

pub fn polyline(points: &[(f32, f32)]) -> Shape {
    let mut list = String::new();
    for (x, y) in points {
        let written = write!(list, "{x},{y} ");
        debug_assert!(written.is_ok());
    }
    shape("polyline", format!(r#"points="{list}""#))
}

/// A line of text whose middle is at `x` and whose baseline is at `y`.
pub fn text(x: f32, y: f32, font_size: f32, content: &str) -> Shape {
    let attributes = format!(
        r#"x="{x}" y="{y}" font-size="{font_size}" font-family="{TEXT_FAMILY}" text-anchor="middle""#
    );
    let content = content.replace('&', "&amp;");
    let content = content.replace('<', "&lt;");
    Shape {
        content,
        ..shape("text", attributes)
    }
}

impl Shape {
    /// What the look does not set is drawn as svg does: a black fill, no stroke.
    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn data(mut self, name: impl Into<SharedString>, is_set: bool) -> Self {
        if is_set {
            self.data.push(name.into());
        }
        self
    }

    /// An attribute the look has no word for: `stroke-linecap`, `transform`. The dashes go to the
    /// look, so that they glide: they are given after it.
    pub fn attribute(mut self, name: &str, value: impl std::fmt::Display) -> Self {
        match name {
            "pathLength" => return self.counted_in(number(&value.to_string())),
            "stroke-dasharray" => {
                let dashes = dashes_of(&value.to_string());
                self.look = self.look.stroke_dash(&dashes);
                return self;
            }
            "stroke-dashoffset" => {
                let offset = number(&value.to_string());
                self.look = self.look.stroke_offset(offset);
                return self;
            }
            _ => {}
        }
        let written = write!(self.attributes, r#" {name}="{value}""#);
        debug_assert!(written.is_ok());
        self
    }

    /// The renderer does not know `pathLength`: the dashes are brought to the true length.
    fn counted_in(mut self, units: f32) -> Self {
        let length = self.length();
        let is_measured = length > 0.0;
        let can_count = is_measured && units > 0.0;
        if can_count {
            self.dash_unit = length / units;
        }
        self
    }

    /// 0 for the shapes that are not measured.
    fn length(&self) -> f32 {
        match self.name {
            "path" => path_length(self.value_of("d=\"")),
            "circle" => circle_length(number(self.value_of(" r=\""))),
            _ => 0.0,
        }
    }

    fn value_of(&self, opening: &str) -> &str {
        let after = self.attributes.split_once(opening);
        let (_, after) = after.unwrap_or_default();
        let value = after.split_once('"');
        let (value, _) = value.unwrap_or_default();
        value
    }
}

/// A drawing. `vector(24.0, 24.0)` has the view box `0 0 24 24`.
pub struct Vector {
    key: Key,
    origin: (f32, f32),
    view: Size<f32>,
    is_as_its_box: bool,
    is_stretched: bool,
    is_covering: bool,
    shapes: Vec<Shape>,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(Vector);
crate::attributes!(Vector);

#[track_caller]
pub fn vector(width: f32, height: f32) -> Vector {
    Vector {
        key: Key::here(),
        origin: (0.0, 0.0),
        view: gpui::size(width, height),
        is_as_its_box: false,
        is_stretched: false,
        is_covering: false,
        shapes: Vec::new(),
        look: Look::new(),
        attributes: Attributes::new("vector"),
        children: Vec::new(),
    }
}

impl Vector {
    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn shape(mut self, shape: Shape) -> Self {
        self.shapes.push(shape);
        self
    }

    pub fn shapes(mut self, shapes: impl IntoIterator<Item = Shape>) -> Self {
        self.shapes.extend(shapes);
        self
    }

    /// `preserveAspectRatio="none"`.
    pub fn stretched(mut self) -> Self {
        self.is_stretched = true;
        self
    }
}

impl ParentElement for Vector {
    /// Elements over the drawing.
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn write_shape(
    svg: &mut String,
    name: &str,
    attributes: &str,
    content: &str,
    painted: &Painted,
    transform: Option<String>,
) {
    let mut style = String::new();
    let written = write_style(&mut style, attributes, painted);
    debug_assert!(written.is_ok());
    let attributes = without_repeats(attributes, &style);
    let shape = format!("<{name} {attributes}{style}>{content}</{name}>");
    let Some(transform) = transform else {
        svg.push_str(&shape);
        return;
    };
    let written = write!(svg, r#"<g transform="{transform}">{shape}</g>"#);
    debug_assert!(written.is_ok());
}

/// The look wins over an attribute of the same name, and an svg with both is not read at all.
fn without_repeats(attributes: &str, style: &str) -> String {
    let mut kept = attributes.to_string();
    for name in [
        "fill",
        "fill-opacity",
        "stroke",
        "stroke-opacity",
        "stroke-width",
        "opacity",
    ] {
        let opening = format!(r#" {name}=""#);
        let is_repeated = style.contains(&opening);
        let start = kept.find(&opening).filter(|_| is_repeated);
        let Some(start) = start else {
            continue;
        };
        let value = start + opening.len();
        let length = kept[value..].find('"').unwrap_or_default();
        kept.replace_range(start..=value + length, "");
    }
    kept
}

/// The share an attribute such as `stroke-opacity` leaves of a colour.
fn share_in(attributes: &str, name: &str) -> f32 {
    let opening = format!(r#" {name}=""#);
    let value = attributes.split(&opening).nth(1);
    let value = value.and_then(|rest| rest.split('"').next());
    value.and_then(|share| share.parse().ok()).unwrap_or(1.0)
}

fn write_style(style: &mut String, attributes: &str, painted: &Painted) -> std::fmt::Result {
    match painted.fill {
        Some(Some(color)) => {
            let ink = hex(color);
            let opacity = color.a * share_in(attributes, "fill-opacity");
            write!(style, r#" fill="{ink}" fill-opacity="{opacity}""#)?;
        }
        Some(None) => style.push_str(r#" fill="none""#),
        None => {}
    }
    match painted.stroke {
        Some(Some(color)) => {
            let ink = hex(color);
            let opacity = color.a * share_in(attributes, "stroke-opacity");
            write!(style, r#" stroke="{ink}" stroke-opacity="{opacity}""#)?;
        }
        Some(None) => style.push_str(r#" stroke="none""#),
        None => {}
    }
    if let Some(width) = painted.stroke_width {
        write!(style, r#" stroke-width="{width}""#)?;
    }
    if !painted.dash.is_empty() {
        let dash: Vec<String> = painted.dash.iter().map(f32::to_string).collect();
        let dash = dash.join(" ");
        write!(style, r#" stroke-dasharray="{dash}""#)?;
        write!(style, r#" stroke-dashoffset="{}""#, painted.dash_offset)?;
    }
    let is_whole = painted.opacity >= 1.0;
    if is_whole {
        return Ok(());
    }
    write!(style, r#" opacity="{}""#, painted.opacity)
}

/// The colour the drawing gives to `currentColor`: its own, or the one around it.
fn use_ink(look: &Look, window: &mut Window, cx: &mut App) -> Option<Hsla> {
    use_painted(INK, look.clone(), &[], window, cx).color
}

/// The shapes as svg text, and the style of the group around them.
fn write_drawing(
    shapes: Vec<Shape>,
    view: Size<f32>,
    look: &Look,
    window: &mut Window,
    cx: &mut App,
) -> (String, String) {
    let mut body = String::new();
    for (index, shape) in shapes.into_iter().enumerate() {
        let look = shape.look;
        let data = &shape.data;
        let mut painted = match shape.row {
            Some((row, number)) => {
                window.with_id(row, |window| use_painted(number, look, data, window, cx))
            }
            None => use_painted(index, look, data, window, cx),
        };
        for dash in &mut painted.dash {
            *dash *= shape.dash_unit;
        }
        painted.dash_offset *= shape.dash_unit;
        let transform = painted.pose.transform(view, window.rem_size());
        write_shape(
            &mut body,
            shape.name,
            &shape.attributes,
            &shape.content,
            &painted,
            transform,
        );
    }
    let around = use_painted(GROUP, look.clone(), &[], window, cx);
    let around = Painted {
        opacity: 1.0,
        ..around
    };
    let mut group = String::new();
    let written = write_style(&mut group, "", &around);
    debug_assert!(written.is_ok());
    (body, group)
}

impl RenderOnce for Vector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = use_ink(&self.look, window, cx);
        let text = ink.map(|color| TextStyleRefinement {
            color: Some(color),
            ..TextStyleRefinement::default()
        });
        let shapes = self.shapes;
        let view = self.view;
        let look = &self.look;
        let (body, group) =
            window.with_text_style(text, |window| write_drawing(shapes, view, look, window, cx));

        let body: Rc<str> = body.into();
        let (left, top) = self.origin;
        let is_as_its_box = self.is_as_its_box;
        let ratio = match (self.is_stretched, self.is_covering) {
            (true, _) => "none",
            (false, true) => "xMidYMid slice",
            (false, false) => "xMidYMid meet",
        };
        let drawing = picture(move |size: Size<Pixels>, ink| {
            let ink = hex(ink);
            let width = f32::from(size.width);
            let height = f32::from(size.height);
            let (across, down) = match is_as_its_box {
                true => (width, height),
                false => (view.width, view.height),
            };
            let (wide, tall) = (width / across, height / down);
            let scale = match ratio {
                "none" => (wide, tall),
                "xMidYMid slice" => (wide.max(tall), wide.max(tall)),
                _ => (wide.min(tall), wide.min(tall)),
            };
            let body = keep_strokes(&body, scale);
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="{left} {top} {across} {down}" preserveAspectRatio="{ratio}" color="{ink}"><g{group}>{body}</g></svg>"#
            )
        });
        let mut own = Look::new().relative();
        if !is_as_its_box {
            // As in a browser, one side of the box gives the other.
            own = own.aspect_ratio(view.width / view.height);
        }
        let around = cn([own, self.look]);
        self.attributes
            .draw(around)
            .child(drawing)
            .children(self.children)
    }
}

/// A drawing seen through a view box worked out as a text: `"-2 -2 28 28"`.
#[track_caller]
pub fn vector_in(view_box: &str) -> Vector {
    let steps = view_box.split([' ', ',']).filter(|step| !step.is_empty());
    let numbers: Vec<f32> = steps.map(number).collect();
    let [left, top, width, height] = numbers[..] else {
        return vector(1.0, 1.0);
    };
    let mut drawing = vector(width, height);
    drawing.origin = (left, top);
    drawing
}

/// A drawing without a view box: a unit is a pixel, and the drawing is as large as its box.
#[track_caller]
pub fn vector_of_box() -> Vector {
    let mut drawing = vector(1.0, 1.0);
    drawing.is_as_its_box = true;
    drawing
}

impl Vector {
    /// `preserveAspectRatio="xMidYMid slice"`.
    pub fn covering(mut self) -> Self {
        self.is_covering = true;
        self
    }
}

/// A drawing kept as svg text, `<path ../>` and so on, in the box of the element around.
pub fn markup(view_box: &str, inner: &str) -> Picture {
    let svg =
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view_box}">{inner}</svg>"#);
    picture(move |_, _| svg.clone())
}

/// `12.5` or `12.5px`, and 0 for what is not a number.
pub fn number(text: &str) -> f32 {
    let digits = text.trim().trim_end_matches(char::is_alphabetic);
    digits.parse().unwrap_or(0.0)
}

/// A `polyline` or a `polygon` whose points are a text: `"0,4 8,12 16,0"`.
pub fn points(name: &'static str, points: &str) -> Shape {
    shape(name, format!(r#"points="{points}""#))
}

/// Shapes a function gives, for the drawing that receives them.
#[derive(Default)]
pub struct Shapes(Vec<Shape>);

impl Shapes {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn shape(mut self, shape: Shape) -> Self {
        self.0.push(shape);
        self
    }

    pub fn shapes(mut self, shapes: impl IntoIterator<Item = Shape>) -> Self {
        self.0.extend(shapes);
        self
    }

    /// The shapes of one row of a loop: their hooks and their glides stay with the row.
    pub fn row(
        mut self,
        row: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
        draw: impl FnOnce(&mut Window, &mut App) -> Shapes,
    ) -> Self {
        let row = row.into();
        let drawn = in_row(row.clone(), window, cx, draw);
        for (number, mut shape) in drawn.into_iter().enumerate() {
            shape.row = Some((row.clone(), number));
            self.0.push(shape);
        }
        self
    }

    pub fn map<U>(self, work: impl FnOnce(Self) -> U) -> U {
        work(self)
    }

    pub fn when(self, holds: bool, then: impl FnOnce(Self) -> Self) -> Self {
        match holds {
            true => then(self),
            false => self,
        }
    }
}

impl IntoIterator for Shapes {
    type Item = Shape;
    type IntoIter = std::vec::IntoIter<Shape>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
