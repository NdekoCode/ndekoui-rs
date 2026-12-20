use super::flow::edge_id_of;
use super::model::{BranchOutput, BranchStep, InsertAt, Step, Workflow};

pub const NODE_WIDTH: f64 = 208.0;

pub const NODE_HEIGHT: f64 = 52.0;

const COLUMN_GAP: f64 = 24.0;

const ROW_GAP: f64 = 36.0;

const PADDING: f64 = 32.0;

/// Under a branch: the line that carries its outputs sideways, then down each column a label, an insert point and the first step.
const FORK_BUS: f64 = 14.0;

const FORK_LABEL: f64 = 18.0;

const FORK_INSERT: f64 = 42.0;

const FORK_STEP: f64 = 56.0;

/// Where outputs join: the line that brings them back under the branch, then the step they join at.
const JOIN_BUS: f64 = 30.0;

const JOIN_STEP: f64 = 30.0;

const INSERT_DROP: f64 = 15.0;

const TAIL_DROP: f64 = 28.0;

const ELBOW_RADIUS: f64 = 8.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Box {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FlowEdge {
    pub id: String,
    pub from_id: String,
    /// None for the edge that ends the flow.
    pub to_id: Option<String>,
    pub output_id: Option<String>,
    /// Where the label of an output sits. Its text is not here: a layout reads only the structure of the flow.
    pub label_at: Option<Point>,
    /// The corners the path turns at, from its first point to its last: what travels along the edge follows them.
    pub points: Vec<Point>,
    pub path: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct InsertPoint {
    pub id: String,
    pub at: InsertAt,
    pub x: f64,
    pub y: f64,
    /// The step read just before this point in the order of the flow: the keyboard reaches the point right after it.
    pub after_id: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FlowLayout {
    pub width: f64,
    pub height: f64,
    pub trunk_x: f64,
    /// In the order of the flow, the outputs of a branch left to right.
    pub boxes: Vec<Box>,
    pub edges: Vec<FlowEdge>,
    pub inserts: Vec<InsertPoint>,
}

/// An edge that has left its step and has not reached the next one yet.
#[derive(Clone)]
struct OpenEnd {
    from_id: String,
    output_id: Option<String>,
    label_at: Option<Point>,
    points: Vec<Point>,
}

struct Draft {
    boxes: Vec<Box>,
    edges: Vec<FlowEdge>,
    inserts: Vec<InsertPoint>,
    last_id: Option<String>,
}

struct Placement {
    ends: Vec<OpenEnd>,
    bottom: f64,
}

/// A list is as wide as its widest step, and a branch as wide as its outputs side by side.
fn width_of_list(steps: &[Step]) -> f64 {
    let mut width = NODE_WIDTH;
    for step in steps {
        let step_width = width_of_step(step);
        width = width.max(step_width);
    }
    width
}

fn width_of_step(step: &Step) -> f64 {
    let Step::Branch(branch) = step else {
        return NODE_WIDTH;
    };
    width_of_branch(branch)
}

fn width_of_branch(branch: &BranchStep) -> f64 {
    let mut width = 0.0;
    for output in &branch.outputs {
        width += width_of_list(&output.steps);
    }
    let gaps = branch.outputs.len() as f64 - 1.0;
    width + gaps * COLUMN_GAP
}

fn distance_of(from: Point, to: Point) -> f64 {
    let offset_x = to.x - from.x;
    let offset_y = to.y - from.y;
    offset_x.hypot(offset_y)
}

fn towards(from: Point, to: Point, distance: f64) -> Point {
    let length = distance_of(from, to);
    if length == 0.0 {
        return from;
    }
    let share = distance / length;
    let offset_x = (to.x - from.x) * share;
    let offset_y = (to.y - from.y) * share;
    Point {
        x: from.x + offset_x,
        y: from.y + offset_y,
    }
}

/// An elbow: the line stops short of the corner and a curve takes the turn, never over more than half a side.
fn elbow_of(before: Point, corner: Point, after: Point) -> String {
    let side_in = distance_of(before, corner);
    let side_out = distance_of(corner, after);
    let short_side = side_in.min(side_out);
    let radius = ELBOW_RADIUS.min(short_side / 2.0);
    let start = towards(corner, before, radius);
    let end = towards(corner, after, radius);
    format!(
        "L {} {} Q {} {} {} {}",
        start.x, start.y, corner.x, corner.y, end.x, end.y
    )
}

fn path_of(points: &[Point]) -> String {
    let first = points[0];
    let last = points[points.len() - 1];
    let mut parts = vec![format!("M {} {}", first.x, first.y)];
    for index in 1..points.len() - 1 {
        let before = points[index - 1];
        let corner = points[index];
        let after = points[index + 1];
        let elbow = elbow_of(before, corner, after);
        parts.push(elbow);
    }
    parts.push(format!("L {} {}", last.x, last.y));
    parts.join(" ")
}

/// Straight down when the target sits under the end, else down to a line just above the target and across to it.
fn route_to(end: &OpenEnd, target: Point) -> Vec<Point> {
    let last = end.points[end.points.len() - 1];
    let mut points = end.points.clone();
    if last.x == target.x {
        points.push(target);
        return points;
    }
    let bus_y = target.y - JOIN_STEP;
    points.push(Point {
        x: last.x,
        y: bus_y,
    });
    points.push(Point {
        x: target.x,
        y: bus_y,
    });
    points.push(target);
    points
}

fn close_end(draft: &mut Draft, end: &OpenEnd, to_id: Option<&str>, target: Point) {
    let points = route_to(end, target);
    let path = path_of(&points);
    draft.edges.push(FlowEdge {
        id: edge_id_of(&end.from_id, end.output_id.as_deref()),
        from_id: end.from_id.clone(),
        to_id: to_id.map(str::to_string),
        output_id: end.output_id.clone(),
        label_at: end.label_at,
        points,
        path,
    });
}

fn insert_id_of(at: &InsertAt) -> String {
    match at {
        InsertAt::After { step_id } => format!("after:{step_id}"),
        InsertAt::First {
            branch_id,
            output_id,
        } => format!("first:{branch_id}:{output_id}"),
        InsertAt::End => "end".to_string(),
    }
}

fn add_insert(draft: &mut Draft, at: InsertAt, point: Point) {
    draft.inserts.push(InsertPoint {
        id: insert_id_of(&at),
        at,
        x: point.x,
        y: point.y,
        after_id: draft.last_id.clone(),
    });
}

/// The edge of an output leaves the branch, runs along the line under it and stops above its own column.
fn fork_end_of(branch: &BranchStep, output: &BranchOutput, from: Point, column_x: f64) -> OpenEnd {
    let bus_y = from.y + FORK_BUS;
    let mut points = vec![
        from,
        Point {
            x: from.x,
            y: bus_y,
        },
    ];
    if column_x != from.x {
        points.push(Point {
            x: column_x,
            y: bus_y,
        });
    }
    OpenEnd {
        from_id: branch.id.clone(),
        output_id: Some(output.id.clone()),
        label_at: Some(Point {
            x: column_x,
            y: bus_y + FORK_LABEL,
        }),
        points,
    }
}

fn place_branch(draft: &mut Draft, branch: &BranchStep, from: Point) -> Placement {
    let bus_y = from.y + FORK_BUS;
    let first_top = bus_y + FORK_STEP;
    let mut ends = Vec::new();
    let total = width_of_branch(branch);
    let mut left = from.x - total / 2.0;
    let mut bottom = first_top;
    for output in &branch.outputs {
        let width = width_of_list(&output.steps);
        let column_x = left + width / 2.0;
        let end = fork_end_of(branch, output, from, column_x);
        let first = InsertAt::First {
            branch_id: branch.id.clone(),
            output_id: output.id.clone(),
        };
        let insert_point = Point {
            x: column_x,
            y: bus_y + FORK_INSERT,
        };
        add_insert(draft, first, insert_point);
        let placed = place_list(draft, &output.steps, column_x, first_top, vec![end], false);
        ends.extend(placed.ends);
        bottom = bottom.max(placed.bottom);
        left += width + COLUMN_GAP;
    }
    Placement { ends, bottom }
}

/// Places a list of steps down one column. `incoming` are the edges that reach its first step. It
/// returns the edges that leave it, for the step that comes next in the list above.
fn place_list(
    draft: &mut Draft,
    steps: &[Step],
    center_x: f64,
    top: f64,
    incoming: Vec<OpenEnd>,
    is_trunk: bool,
) -> Placement {
    let mut ends = incoming;
    let mut cursor = top;
    let mut bottom = top;
    let mut previous: Option<&Step> = None;
    for (index, step) in steps.iter().enumerate() {
        let target = Point {
            x: center_x,
            y: cursor,
        };
        if let Some(Step::Branch(branch)) = previous {
            let join = InsertAt::After {
                step_id: branch.id.clone(),
            };
            let join_point = Point {
                x: center_x,
                y: cursor - INSERT_DROP,
            };
            add_insert(draft, join, join_point);
        }
        for end in &ends {
            close_end(draft, end, Some(step.id()), target);
        }
        draft.boxes.push(Box {
            id: step.id().to_string(),
            x: center_x - NODE_WIDTH / 2.0,
            y: cursor,
            width: NODE_WIDTH,
            height: NODE_HEIGHT,
        });
        draft.last_id = Some(step.id().to_string());
        let step_bottom = cursor + NODE_HEIGHT;
        let exit = Point {
            x: center_x,
            y: step_bottom,
        };
        if let Step::Branch(branch) = step {
            let fork = place_branch(draft, branch, exit);
            ends = fork.ends;
            bottom = fork.bottom;
            cursor = fork.bottom + JOIN_BUS + JOIN_STEP;
        } else {
            let is_last = index == steps.len() - 1;
            add_own_insert(draft, step, exit, is_last, is_trunk);
            ends = vec![open_end_of(step, exit)];
            bottom = step_bottom;
            cursor = step_bottom + ROW_GAP;
        }
        previous = Some(step);
    }
    Placement { ends, bottom }
}

fn open_end_of(step: &Step, exit: Point) -> OpenEnd {
    OpenEnd {
        from_id: step.id().to_string(),
        output_id: None,
        label_at: None,
        points: vec![exit],
    }
}

/// Between two steps the point sits halfway. Under the last step of an output it sits close to the
/// step, since the line then turns towards the join. The last step of the trunk has none: the point
/// that ends the flow stands for it.
fn add_own_insert(draft: &mut Draft, step: &Step, exit: Point, is_last: bool, is_trunk: bool) {
    let after = InsertAt::After {
        step_id: step.id().to_string(),
    };
    if !is_last {
        let halfway = Point {
            x: exit.x,
            y: exit.y + ROW_GAP / 2.0,
        };
        add_insert(draft, after, halfway);
        return;
    }
    if !is_trunk {
        let close = Point {
            x: exit.x,
            y: exit.y + INSERT_DROP,
        };
        add_insert(draft, after, close);
    }
}

fn tail_y_of(bottom: f64, last: Option<&Step>) -> f64 {
    let Some(last) = last else {
        return bottom + INSERT_DROP;
    };
    if let Step::Branch(_) = last {
        return bottom + JOIN_BUS + JOIN_STEP;
    }
    bottom + TAIL_DROP
}

/// The whole canvas from the data and nothing else: where each step sits, how each edge runs, where a step can be added.
pub fn layout_of(workflow: &Workflow) -> FlowLayout {
    let mut draft = Draft {
        boxes: Vec::new(),
        edges: Vec::new(),
        inserts: Vec::new(),
        last_id: None,
    };
    let inner = width_of_list(&workflow.steps);
    let width = inner + PADDING * 2.0;
    let trunk_x = width / 2.0;
    let placed = place_list(
        &mut draft,
        &workflow.steps,
        trunk_x,
        PADDING,
        Vec::new(),
        true,
    );
    let last = workflow.steps.last();
    let tail = Point {
        x: trunk_x,
        y: tail_y_of(placed.bottom, last),
    };
    for end in &placed.ends {
        close_end(&mut draft, end, None, tail);
    }
    add_insert(&mut draft, InsertAt::End, tail);
    FlowLayout {
        width,
        height: tail.y + PADDING,
        trunk_x,
        boxes: draft.boxes,
        edges: draft.edges,
        inserts: draft.inserts,
    }
}

pub fn box_of<'a>(layout: &'a FlowLayout, id: &str) -> Option<&'a Box> {
    layout.boxes.iter().find(|entry| entry.id == id)
}

pub fn length_of(points: &[Point]) -> f64 {
    let mut length = 0.0;
    for index in 1..points.len() {
        let from = points[index - 1];
        let to = points[index];
        length += distance_of(from, to);
    }
    length
}
