//! Svg shapes as elements: each one has a look, whose fill, stroke, dashes and opacity glide.

use std::fmt::Write as _;
use std::rc::Rc;

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Size, Styled,
    Window, div,
};

use super::color::hex;
use super::picture::picture;
use crate::component;
use crate::component::Key;
use crate::look::{Look, Looked, Painted, use_painted};

/// One shape, in the units of the drawing it is put in.
pub struct Shape {
    name: &'static str,
    attributes: String,
    look: Look,
    data: Vec<SharedString>,
}

fn shape(name: &'static str, attributes: String) -> Shape {
    Shape {
        name,
        attributes,
        look: Look::new(),
        data: Vec::new(),
    }
}

/// `d` is what the `d` attribute of an svg path holds.
pub fn path(d: &str) -> Shape {
    shape("path", format!(r#"d="{d}""#))
}

pub fn circle(x: f32, y: f32, radius: f32) -> Shape {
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

    /// An attribute the look has no word for: `stroke-linecap`, `pathLength`, `transform`.
    pub fn attribute(mut self, name: &str, value: impl std::fmt::Display) -> Self {
        let written = write!(self.attributes, r#" {name}="{value}""#);
        debug_assert!(written.is_ok());
        self
    }
}

/// A drawing. `vector(24.0, 24.0)` has the view box `0 0 24 24`.
pub struct Vector {
    key: Key,
    view: Size<f32>,
    is_stretched: bool,
    shapes: Vec<Shape>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Vector);

#[track_caller]
pub fn vector(width: f32, height: f32) -> Vector {
    Vector {
        key: Key::here(),
        view: gpui::size(width, height),
        is_stretched: false,
        shapes: Vec::new(),
        look: Look::new(),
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

fn write_shape(svg: &mut String, name: &str, attributes: &str, painted: &Painted) {
    let mut style = String::new();
    let written = write_style(&mut style, painted);
    debug_assert!(written.is_ok());
    let written = write!(svg, "<{name} {attributes}{style}/>");
    debug_assert!(written.is_ok());
}

fn write_style(style: &mut String, painted: &Painted) -> std::fmt::Result {
    match painted.fill {
        Some(Some(color)) => {
            let ink = hex(color);
            write!(style, r#" fill="{ink}" fill-opacity="{}""#, color.a)?;
        }
        Some(None) => style.push_str(r#" fill="none""#),
        None => {}
    }
    match painted.stroke {
        Some(Some(color)) => {
            let ink = hex(color);
            write!(style, r#" stroke="{ink}" stroke-opacity="{}""#, color.a)?;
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
    write!(style, r#" opacity="{}""#, painted.opacity)
}

impl RenderOnce for Vector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut body = String::new();
        for (index, shape) in self.shapes.into_iter().enumerate() {
            let painted = use_painted(index, shape.look, &shape.data, window, cx);
            write_shape(&mut body, shape.name, &shape.attributes, &painted);
        }
        let around = use_painted(usize::MAX, self.look.clone(), &[], window, cx);
        let mut group = String::new();
        let around = Painted {
            opacity: 1.0,
            ..around
        };
        let written = write_style(&mut group, &around);
        debug_assert!(written.is_ok());

        let body: Rc<str> = body.into();
        let view = self.view;
        let ratio = if self.is_stretched {
            "none"
        } else {
            "xMidYMid meet"
        };
        let drawing = picture(move |size: Size<Pixels>, ink| {
            let ink = hex(ink);
            let width = f32::from(size.width);
            let height = f32::from(size.height);
            let across = view.width;
            let down = view.height;
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {across} {down}" preserveAspectRatio="{ratio}" color="{ink}"><g{group}>{body}</g></svg>"#
            )
        });
        div()
            .relative()
            .look(self.look)
            .child(drawing)
            .children(self.children)
    }
}
