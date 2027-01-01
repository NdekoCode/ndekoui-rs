use gpui::{Pixels, Size};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

const NOTCH: f32 = 7.0;

const SCALLOP: f32 = 5.0;

const SCALLOP_STEP: f32 = 16.0;

/// Room around the paper for its outline and its shadow.
const MARGIN: f32 = 2.0;

const DASH: f32 = 4.0;

const SHADOW_OPACITY: f32 = 0.04;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaperEdge {
    #[default]
    Plain,
    /// Meets another paper: a notch at both ends, and no outline between them.
    Torn,
    Scalloped,
}

/// A piece of a ticket, with the shape of each of its edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paper {
    pub fill: Hsla,
    pub top: PaperEdge,
    pub right: PaperEdge,
    pub bottom: PaperEdge,
    pub left: PaperEdge,
    /// The torn edges show their outline once the pieces are apart.
    pub is_apart: bool,
}

impl Paper {
    pub fn new(fill: Hsla) -> Self {
        Self {
            fill,
            top: PaperEdge::Plain,
            right: PaperEdge::Plain,
            bottom: PaperEdge::Plain,
            left: PaperEdge::Plain,
            is_apart: false,
        }
    }

    /// The paper, behind what its box holds.
    pub fn picture(self) -> impl IntoElement {
        div()
            .look(Look::new().absolute().inset(px(-MARGIN)).z(-1))
            .child(paint::picture(move |size, _| self.svg(size)))
    }

    fn svg(self, size: Size<Pixels>) -> String {
        let whole_width = f32::from(size.width);
        let whole_height = f32::from(size.height);
        let outline = Outline {
            paper: self,
            width: whole_width - MARGIN * 2.0,
            height: whole_height - MARGIN * 2.0,
        };
        let shape = outline.path(true);
        let edges = outline.path(self.is_apart);
        let fill = paint::hex(self.fill);
        let line = theme().border;
        let line_color = paint::hex(line);
        let line_opacity = line.a;
        // Half of the line is under the paper.
        let line_width = f32::from(theme().hairline) * 2.0;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{whole_width}" height="{whole_height}" viewBox="-{MARGIN} -{MARGIN} {whole_width} {whole_height}"><path d="{shape}" transform="translate(0 1)" fill="black" stroke="black" stroke-width="1" opacity="{SHADOW_OPACITY}"/><path d="{edges}" fill="none" stroke="{line_color}" stroke-opacity="{line_opacity}" stroke-width="{line_width}"/><path d="{shape}" fill="{fill}"/></svg>"#
        )
    }
}

#[derive(Clone, Copy)]
enum PaperCorner {
    Round(f32),
    Notch,
    Square,
}

impl PaperCorner {
    fn between(first: PaperEdge, second: PaperEdge) -> Self {
        let is_torn = first == PaperEdge::Torn || second == PaperEdge::Torn;
        if is_torn {
            return Self::Notch;
        }
        let is_scalloped = first == PaperEdge::Scalloped || second == PaperEdge::Scalloped;
        if is_scalloped {
            return Self::Square;
        }
        let radius = f32::from(theme().radius_xl);
        Self::Round(radius)
    }

    fn reach(self) -> f32 {
        match self {
            Self::Round(radius) => radius,
            Self::Notch => NOTCH,
            Self::Square => 0.0,
        }
    }

    fn arc_to(self, x: f32, y: f32) -> String {
        let reach = self.reach();
        match self {
            Self::Round(_) => format!("A{reach} {reach} 0 0 1 {x} {y}"),
            Self::Notch => format!("A{reach} {reach} 0 0 0 {x} {y}"),
            Self::Square => String::new(),
        }
    }
}

struct Outline {
    paper: Paper,
    width: f32,
    height: f32,
}

impl Outline {
    /// Clockwise from the end of the top left corner. A torn edge is jumped over unless
    /// `has_torn_edges`.
    fn path(&self, has_torn_edges: bool) -> String {
        let Paper {
            top,
            right,
            bottom,
            left,
            ..
        } = self.paper;
        let width = self.width;
        let height = self.height;
        let top_left = PaperCorner::between(left, top);
        let top_right = PaperCorner::between(top, right);
        let bottom_right = PaperCorner::between(right, bottom);
        let bottom_left = PaperCorner::between(bottom, left);
        let step_of = |edge: PaperEdge| {
            let is_jumped = edge == PaperEdge::Torn && !has_torn_edges;
            if is_jumped {
                return "M";
            }
            "L"
        };

        let start = top_left.reach();
        let mut path = format!("M{start} 0");

        let top_end = width - top_right.reach();
        path += &format!("{}{top_end} 0", step_of(top));
        path += &top_right.arc_to(width, top_right.reach());

        let right_end = height - bottom_right.reach();
        path += &format!("{}{width} {right_end}", step_of(right));
        path += &bottom_right.arc_to(width - bottom_right.reach(), height);

        if bottom == PaperEdge::Scalloped {
            path += &self.scallops();
        }
        let bottom_end = bottom_left.reach();
        path += &format!("{}{bottom_end} {height}", step_of(bottom));
        path += &bottom_left.arc_to(0.0, height - bottom_left.reach());

        let left_end = top_left.reach();
        path += &format!("{}0 {left_end}", step_of(left));
        path += &top_left.arc_to(start, 0.0);
        path
    }

    /// Bites along the bottom, from right to left.
    fn scallops(&self) -> String {
        let height = self.height;
        let count = (self.width / SCALLOP_STEP).round().max(1.0);
        let step = self.width / count;
        let mut bites = String::new();
        for index in (0..count as u32).rev() {
            let middle = (index as f32 + 0.5) * step;
            let from = middle + SCALLOP;
            let to = middle - SCALLOP;
            bites += &format!("L{from} {height}A{SCALLOP} {SCALLOP} 0 0 0 {to} {height}");
        }
        bites
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TearDirection {
    Row,
    Column,
}

pub struct TearLine {
    key: Key,
    direction: TearDirection,
    look: Option<Look>,
}

component!(TearLine);

#[allow(dead_code)]
impl TearLine {
    #[track_caller]
    pub fn new(direction: TearDirection) -> Self {
        Self {
            key: Key::here(),
            direction,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

fn tear_size_of(direction: TearDirection) -> Look {
    if direction == TearDirection::Column {
        return Look::new().block().w_px();
    }
    Look::new().block().h_px()
}

fn dashes_of(direction: TearDirection, size: Size<Pixels>) -> String {
    let width = f32::from(size.width);
    let height = f32::from(size.height);
    let ink = theme().foreground;
    let color = paint::hex(ink);
    let is_column = direction == TearDirection::Column;
    let line = if is_column {
        format!("M{} 0V{height}", width / 2.0)
    } else {
        format!("M0 {}H{width}", height / 2.0)
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><path d="{line}" stroke="{color}" stroke-opacity="0.22" stroke-width="1" stroke-dasharray="{DASH} {DASH}"/></svg>"#
    )
}

impl RenderOnce for TearLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let direction = self.direction;
        let caller_look = self.look.unwrap_or_default();
        div()
            .look(cn([tear_size_of(direction), caller_look]))
            .child(paint::picture(move |size, _| dashes_of(direction, size)))
    }
}
