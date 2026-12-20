use super::data::{OutputId, Step, StepKind, output_word_of, outputs_of};
use super::graph::Move;
use super::session::Wire;

/// A wide canvas reads from left to right. A narrow one, such as a phone, reads from top to bottom.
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub level: i32,
    pub lane: i32,
}

/// The pixels of one grid unit along the flow and across it.
#[derive(Clone, Copy)]
struct Pitch {
    level: f64,
    lane: f64,
}

/// A wide canvas has room for a whole name on one line. On a narrow one the name wraps to a second
/// line.
fn card_width_of(orientation: Orientation) -> f64 {
    if orientation == Orientation::Across {
        return 240.0;
    }
    192.0
}

/// Tall enough for the kind, a name on two lines and one line of detail.
const CARD_HEIGHT: f64 = 92.0;

/// A step is twelve units from the next one.
fn pitch_of(orientation: Orientation) -> Pitch {
    if orientation == Orientation::Across {
        return Pitch {
            level: 24.0,
            lane: 24.0,
        };
    }
    Pitch {
        level: 12.0,
        lane: 36.0,
    }
}

/// The grid drawn while a step is dragged: the lines a step snaps to.
pub fn grid_of(orientation: Orientation) -> Point {
    if orientation == Orientation::Across {
        return Point { x: 24.0, y: 24.0 };
    }
    Point { x: 36.0, y: 24.0 }
}

const LEVEL_MIN: i32 = -20;

const LEVEL_MAX: i32 = 60;

const LANE_MIN: i32 = -10;

const LANE_MAX: i32 = 20;

/// How far a wire runs straight out of a port before it turns.
const MIN_REACH: f64 = 36.0;

#[derive(Clone, PartialEq)]
pub struct StepPlace {
    pub rect: Rect,
    /// Where wires arrive. A trigger starts the flow and has none.
    pub input: Option<Point>,
    pub outputs: Vec<(OutputId, Point)>,
}

impl StepPlace {
    pub fn output_of(&self, output: OutputId) -> Option<Point> {
        let (_, point) = self.outputs.iter().find(|(id, _)| *id == output)?;
        Some(*point)
    }
}

#[derive(Clone, PartialEq)]
pub struct PlacedWire {
    pub id: String,
    pub link: Wire,
    pub path: String,
}

#[derive(Clone, PartialEq)]
pub struct OutputLabel {
    pub id: String,
    pub text: &'static str,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, PartialEq)]
pub struct CanvasLayout {
    /// One place for each step, in the order of the steps.
    places: Vec<(&'static str, StepPlace)>,
    pub wires: Vec<PlacedWire>,
    /// Yes and No, written where each leaves a condition.
    pub labels: Vec<OutputLabel>,
    pub bounds: Rect,
}

impl CanvasLayout {
    pub fn place_of(&self, id: &str) -> Option<&StepPlace> {
        let (_, place) = self.places.iter().find(|(step_id, _)| *step_id == id)?;
        Some(place)
    }
}

fn clamp(value: i32, min: i32, max: i32) -> i32 {
    let at_least = value.max(min);
    at_least.min(max)
}

fn origin_of(step: &Step, orientation: Orientation) -> Point {
    let pitch = pitch_of(orientation);
    let along = f64::from(step.level) * pitch.level;
    let across = f64::from(step.lane) * pitch.lane;
    if orientation == Orientation::Across {
        return Point {
            x: along,
            y: across,
        };
    }
    Point {
        x: across,
        y: along,
    }
}

fn input_point_of(rect: Rect, orientation: Orientation) -> Point {
    if orientation == Orientation::Across {
        return Point {
            x: rect.x,
            y: rect.y + rect.height / 2.0,
        };
    }
    Point {
        x: rect.x + rect.width / 2.0,
        y: rect.y,
    }
}

/// One output leaves from the middle of the edge, two from its thirds.
fn output_point_of(rect: Rect, index: usize, count: usize, orientation: Orientation) -> Point {
    let place = index as f64 + 1.0;
    let parts = count as f64 + 1.0;
    let share = place / parts;
    if orientation == Orientation::Across {
        return Point {
            x: rect.x + rect.width,
            y: rect.y + rect.height * share,
        };
    }
    Point {
        x: rect.x + rect.width * share,
        y: rect.y + rect.height,
    }
}

fn place_of(step: &Step, orientation: Orientation) -> StepPlace {
    let origin = origin_of(step, orientation);
    let rect = Rect {
        x: origin.x,
        y: origin.y,
        width: card_width_of(orientation),
        height: CARD_HEIGHT,
    };
    let output_ids = outputs_of(step.kind);
    let count = output_ids.len();
    let outputs = output_ids.iter().enumerate().map(|(index, output)| {
        let point = output_point_of(rect, index, count, orientation);
        (*output, point)
    });
    let outputs = outputs.collect();
    if step.kind == StepKind::Trigger {
        return StepPlace {
            rect,
            input: None,
            outputs,
        };
    }
    StepPlace {
        rect,
        input: Some(input_point_of(rect, orientation)),
        outputs,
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

fn wire_id_of(link: &Wire) -> String {
    format!("{}:{}", link.from, link.output.key())
}

fn label_of(step: &Step, output: OutputId, port: Point, orientation: Orientation) -> OutputLabel {
    let id = format!("{}:{}", step.id, output.key());
    let text = output_word_of(output);
    if orientation == Orientation::Across {
        return OutputLabel {
            id,
            text,
            x: port.x + 10.0,
            y: port.y - 6.0,
        };
    }
    OutputLabel {
        id,
        text,
        x: port.x + 9.0,
        y: port.y + 14.0,
    }
}

fn labels_of(
    steps: &[Step],
    places: &[(&'static str, StepPlace)],
    orientation: Orientation,
) -> Vec<OutputLabel> {
    let mut labels = Vec::new();
    let forks = steps.iter().filter(|step| step.kind == StepKind::Condition);
    for step in forks {
        let found = places.iter().find(|(id, _)| *id == step.id);
        let Some((_, place)) = found else {
            continue;
        };
        for output in outputs_of(StepKind::Condition) {
            if let Some(port) = place.output_of(*output) {
                labels.push(label_of(step, *output, port, orientation));
            }
        }
    }
    labels
}

fn bounds_of(places: &[(&'static str, StepPlace)], orientation: Orientation) -> Rect {
    let Some((_, first)) = places.first() else {
        return Rect {
            x: 0.0,
            y: 0.0,
            width: card_width_of(orientation),
            height: CARD_HEIGHT,
        };
    };
    let mut left = first.rect.x;
    let mut top = first.rect.y;
    let mut right = first.rect.x + first.rect.width;
    let mut bottom = first.rect.y + first.rect.height;
    for (_, place) in places {
        let rect = place.rect;
        left = left.min(rect.x);
        top = top.min(rect.y);
        right = right.max(rect.x + rect.width);
        bottom = bottom.max(rect.y + rect.height);
    }
    Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

/// Everything the canvas draws, worked out from the steps and their wires alone.
pub fn layout_of(steps: &[Step], links: &[Wire], orientation: Orientation) -> CanvasLayout {
    let places = steps
        .iter()
        .map(|step| (step.id, place_of(step, orientation)));
    let places: Vec<(&'static str, StepPlace)> = places.collect();
    let mut wires = Vec::new();
    for link in links {
        let source = places.iter().find(|(id, _)| *id == link.from);
        let target = places.iter().find(|(id, _)| *id == link.to);
        let from = source.and_then(|(_, place)| place.output_of(link.output));
        let to = target.and_then(|(_, place)| place.input);
        if let (Some(from), Some(to)) = (from, to) {
            wires.push(PlacedWire {
                id: wire_id_of(link),
                link: *link,
                path: wire_path_of(from, to, orientation),
            });
        }
    }
    let labels = labels_of(steps, &places, orientation);
    let bounds = bounds_of(&places, orientation);
    CanvasLayout {
        places,
        wires,
        labels,
        bounds,
    }
}

/// The pixels between two drawn lines, along the flow and across it.
fn line_gap_of(orientation: Orientation) -> Pitch {
    let grid = grid_of(orientation);
    if orientation == Orientation::Across {
        return Pitch {
            level: grid.x,
            lane: grid.y,
        };
    }
    Pitch {
        level: grid.y,
        lane: grid.x,
    }
}

/// JavaScript's `Math.round`: a half goes up, also below zero.
fn js_round(value: f64) -> f64 {
    let raised = value + 0.5;
    raised.floor()
}

/// A whole number of drawn lines, in grid units: on a phone a line is two units apart along the
/// flow.
fn snapped_units_of(pixels: f64, line_gap: f64, unit: f64) -> i32 {
    let lines = js_round(pixels / line_gap);
    let units_per_line = js_round(line_gap / unit);
    let units = lines * units_per_line;
    units as i32
}

/// The cell a step dragged by `dx` and `dy` pixels of the canvas snaps to: always on a drawn line.
pub fn dragged_cell_of(orientation: Orientation, origin: Cell, dx: f64, dy: f64) -> Cell {
    let pitch = pitch_of(orientation);
    let line_gap = line_gap_of(orientation);
    let mut along = dx;
    let mut across = dy;
    if orientation == Orientation::Down {
        along = dy;
        across = dx;
    }
    let level_shift = snapped_units_of(along, line_gap.level, pitch.level);
    let lane_shift = snapped_units_of(across, line_gap.lane, pitch.lane);
    let level = origin.level + level_shift;
    let lane = origin.lane + lane_shift;
    Cell {
        level: clamp(level, LEVEL_MIN, LEVEL_MAX),
        lane: clamp(lane, LANE_MIN, LANE_MAX),
    }
}

/// The direction of an arrow key, or None for any other key.
fn direction_of(key: &str) -> Option<Point> {
    match key {
        "ArrowLeft" => Some(Point { x: -1.0, y: 0.0 }),
        "ArrowRight" => Some(Point { x: 1.0, y: 0.0 }),
        "ArrowUp" => Some(Point { x: 0.0, y: -1.0 }),
        "ArrowDown" => Some(Point { x: 0.0, y: 1.0 }),
        _ => None,
    }
}

/// One line of the grid in the direction of an arrow key, or None for any other key.
pub fn nudged_cell_of(orientation: Orientation, origin: Cell, key: &str) -> Option<Cell> {
    let direction = direction_of(key)?;
    let grid = grid_of(orientation);
    let dx = direction.x * grid.x;
    let dy = direction.y * grid.y;
    let cell = dragged_cell_of(orientation, origin, dx, dy);
    Some(cell)
}

/// An arrow key follows the flow in the direction the canvas reads.
pub fn move_of_key(orientation: Orientation, key: &str) -> Option<Move> {
    if orientation == Orientation::Across {
        return match key {
            "ArrowRight" => Some(Move::Forward),
            "ArrowLeft" => Some(Move::Back),
            "ArrowDown" => Some(Move::Next),
            "ArrowUp" => Some(Move::Previous),
            _ => None,
        };
    }
    match key {
        "ArrowDown" => Some(Move::Forward),
        "ArrowUp" => Some(Move::Back),
        "ArrowRight" => Some(Move::Next),
        "ArrowLeft" => Some(Move::Previous),
        _ => None,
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

/// The step under a point of the canvas, with some reach around its card so a wire lands easily.
pub fn step_at(layout: &CanvasLayout, point: Point, reach: f64) -> Option<&'static str> {
    let (id, _) = layout
        .places
        .iter()
        .find(|(_, place)| contains(place.rect, point, reach))?;
    Some(*id)
}
