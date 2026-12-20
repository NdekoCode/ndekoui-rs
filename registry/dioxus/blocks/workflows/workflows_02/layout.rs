use super::data::{NODES, NodeId, PortType, node_of};
use super::session::Wire;

/// A wide canvas reads from left to right. A phone reads from top to bottom.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Across,
    Down,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A box of the plane: its top left corner and its size.
#[derive(Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

const NODE_WIDTH: f64 = 216.0;

const NODE_HEIGHT: f64 = 168.0;

/// The room between two nodes along the pipeline, where their wire runs.
const GAP: f64 = 40.0;

/// How far every other node steps aside, so a wire curves instead of running straight.
const ASIDE: f64 = 48.0;

/// The ports of a wide canvas sit on the first line of the node, beside its types.
const PORT_INSET: f64 = 18.0;

/// How far a wire runs straight out of a port before it turns.
const MIN_REACH: f64 = 28.0;

#[derive(Clone, Copy, PartialEq)]
pub struct NodePlace {
    pub rect: Rect,
    /// Where its wire arrives. The first node takes no input.
    pub input: Option<Point>,
    pub output: Point,
}

#[derive(Clone, PartialEq)]
pub struct PlacedWire {
    pub id: String,
    pub link: Wire,
    pub port_type: PortType,
    pub path: String,
}

#[derive(Clone, PartialEq)]
pub struct GraphLayout {
    /// One place for each node, in the order of `NODES`.
    places: [NodePlace; 5],
    pub wires: Vec<PlacedWire>,
    pub bounds: Rect,
}

impl GraphLayout {
    pub fn place_of(&self, id: NodeId) -> NodePlace {
        let index = id as usize;
        self.places[index]
    }
}

fn aside_of(is_aside: bool) -> f64 {
    if is_aside {
        return ASIDE;
    }
    0.0
}

fn rect_of(column: u32, is_aside: bool, orientation: Orientation) -> Rect {
    let aside = aside_of(is_aside);
    let step = f64::from(column);
    if orientation == Orientation::Across {
        let x = step * (NODE_WIDTH + GAP);
        return Rect {
            x,
            y: aside,
            width: NODE_WIDTH,
            height: NODE_HEIGHT,
        };
    }
    let y = step * (NODE_HEIGHT + GAP);
    Rect {
        x: aside,
        y,
        width: NODE_WIDTH,
        height: NODE_HEIGHT,
    }
}

fn place_of(rect: Rect, has_input: bool, orientation: Orientation) -> NodePlace {
    let middle = rect.x + rect.width / 2.0;
    let mut input = Point {
        x: middle,
        y: rect.y,
    };
    let mut output = Point {
        x: middle,
        y: rect.y + rect.height,
    };
    if orientation == Orientation::Across {
        let port_y = rect.y + PORT_INSET;
        input = Point {
            x: rect.x,
            y: port_y,
        };
        output = Point {
            x: rect.x + rect.width,
            y: port_y,
        };
    }
    if !has_input {
        return NodePlace {
            rect,
            input: None,
            output,
        };
    }
    NodePlace {
        rect,
        input: Some(input),
        output,
    }
}

pub fn wire_path_of(from: Point, to: Point, orientation: Orientation) -> String {
    if orientation == Orientation::Across {
        let span = (to.x - from.x).abs();
        let reach = MIN_REACH.max(span / 2.0);
        let leave_x = from.x + reach;
        let arrive_x = to.x - reach;
        return format!(
            "M {} {} C {leave_x} {}, {arrive_x} {}, {} {}",
            from.x, from.y, from.y, to.y, to.x, to.y
        );
    }
    let span = (to.y - from.y).abs();
    let reach = MIN_REACH.max(span / 2.0);
    let leave_y = from.y + reach;
    let arrive_y = to.y - reach;
    format!(
        "M {} {} C {} {leave_y}, {} {arrive_y}, {} {}",
        from.x, from.y, from.x, to.x, to.x, to.y
    )
}

fn node_place_of(id: NodeId, orientation: Orientation) -> NodePlace {
    let node = node_of(id);
    let rect = rect_of(node.column, node.is_aside, orientation);
    let has_input = node.input.is_some();
    place_of(rect, has_input, orientation)
}

fn bounds_of(places: &[NodePlace]) -> Rect {
    let mut width: f64 = 0.0;
    let mut height: f64 = 0.0;
    for place in places {
        let right = place.rect.x + place.rect.width;
        let bottom = place.rect.y + place.rect.height;
        width = width.max(right);
        height = height.max(bottom);
    }
    Rect {
        x: 0.0,
        y: 0.0,
        width,
        height,
    }
}

fn wire_id_of(link: &Wire) -> String {
    let from = node_of(link.from).key;
    let to = node_of(link.to).key;
    format!("{from}:{to}")
}

/// Everything the canvas draws, worked out from the nodes and their wires alone.
pub fn layout_of(links: &[Wire], orientation: Orientation) -> GraphLayout {
    let places = NODES.map(|node| node_place_of(node.id, orientation));
    let mut wires = Vec::new();
    for link in links {
        let from = places[link.from as usize].output;
        let to = places[link.to as usize].input;
        if let Some(to) = to {
            let placed = PlacedWire {
                id: wire_id_of(link),
                link: link.clone(),
                port_type: node_of(link.from).output,
                path: wire_path_of(from, to, orientation),
            };
            wires.push(placed);
        }
    }
    let bounds = bounds_of(&places);
    GraphLayout {
        places,
        wires,
        bounds,
    }
}

fn contains(rect: Rect, point: Point, reach: f64) -> bool {
    let is_right_of_start = point.x >= rect.x - reach;
    let is_left_of_end = point.x <= rect.x + rect.width + reach;
    let is_below_top = point.y >= rect.y - reach;
    let is_above_bottom = point.y <= rect.y + rect.height + reach;
    let is_inside_x = is_right_of_start && is_left_of_end;
    let is_inside_y = is_below_top && is_above_bottom;
    is_inside_x && is_inside_y
}

/// The node under a point of the canvas, with some reach around it so a wire lands easily.
pub fn node_at(layout: &GraphLayout, point: Point, reach: f64) -> Option<NodeId> {
    let found = NODES
        .iter()
        .find(|node| contains(layout.place_of(node.id).rect, point, reach))?;
    Some(found.id)
}
