use ndekoui_dioxus::dnd::{
    Collision, CollisionArgs, KeyboardArgs, PageBox, Point, pointer_within, rect_intersection,
};

use super::data::{COLUMNS, ColumnId, LaneId, PEOPLE};

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct Choice<'a> {
    rect: &'a PageBox,
    cost: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropTarget {
    pub column: ColumnId,
    pub lane: Option<LaneId>,
}

const ACROSS_WEIGHT: f64 = 3.0;

const LANDING_INSET_PX: f64 = 8.0;

const LANE_SEPARATOR: char = '/';

const UNASSIGNED: &str = "unassigned";

fn direction_of_key(code: &str) -> Option<Direction> {
    match code {
        "ArrowUp" => Some(Direction::Up),
        "ArrowDown" => Some(Direction::Down),
        "ArrowLeft" => Some(Direction::Left),
        "ArrowRight" => Some(Direction::Right),
        _ => None,
    }
}

fn lane_value_of(lane: LaneId) -> &'static str {
    let Some(person) = lane else {
        return UNASSIGNED;
    };
    person.value()
}

pub fn drop_id_of(column: ColumnId, lane: Option<LaneId>) -> String {
    let column_value = column.value();
    let Some(lane) = lane else {
        return column_value.to_string();
    };
    let lane_value = lane_value_of(lane);
    format!("{lane_value}{LANE_SEPARATOR}{column_value}")
}

fn column_id_of(value: &str) -> Option<ColumnId> {
    let column = COLUMNS
        .iter()
        .find(|candidate| candidate.id.value() == value)?;
    Some(column.id)
}

fn lane_id_of(value: &str) -> Option<LaneId> {
    if value == UNASSIGNED {
        return Some(None);
    }
    let person = PEOPLE
        .iter()
        .find(|candidate| candidate.id.value() == value)?;
    Some(Some(person.id))
}

pub fn target_of(id: Option<&str>) -> Option<DropTarget> {
    let id = id?;
    let parts = id.split(LANE_SEPARATOR);
    let parts: Vec<&str> = parts.collect();
    if parts.len() == 1 {
        let column = column_id_of(parts[0])?;
        return Some(DropTarget { column, lane: None });
    }
    let lane = lane_id_of(parts[0])?;
    let column = column_id_of(parts[1])?;
    Some(DropTarget {
        column,
        lane: Some(lane),
    })
}

pub fn board_collision(args: &CollisionArgs) -> Vec<Collision> {
    if args.pointer.is_some() {
        return pointer_within(args);
    }
    rect_intersection(args)
}

fn center_of(rect: &PageBox) -> Point {
    let half_width = rect.width / 2.0;
    let half_height = rect.height / 2.0;
    let x = rect.left + half_width;
    let y = rect.top + half_height;
    Point { x, y }
}

fn is_ahead(direction: Direction, from: &Point, to: &Point) -> bool {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    match direction {
        Direction::Right => dx > 1.0,
        Direction::Left => dx < -1.0,
        Direction::Down => dy > 1.0,
        Direction::Up => dy < -1.0,
    }
}

fn cost_of(direction: Direction, from: &Point, to: &Point) -> f64 {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let width = dx.abs();
    let height = dy.abs();
    let is_horizontal = matches!(direction, Direction::Left | Direction::Right);
    if is_horizontal {
        let sideways = height * ACROSS_WEIGHT;
        return width + sideways;
    }
    let sideways = width * ACROSS_WEIGHT;
    height + sideways
}

fn cheaper_of<'a>(best: Option<Choice<'a>>, candidate: Choice<'a>) -> Choice<'a> {
    let Some(best) = best else {
        return candidate;
    };
    if candidate.cost < best.cost {
        return candidate;
    }
    best
}

fn landing_of(target: &PageBox, dragged: &PageBox) -> Point {
    let spare = target.width - dragged.width;
    let offset = spare / 2.0;
    let x = target.left + offset;
    let y = target.top + LANDING_INSET_PX;
    Point { x, y }
}

fn from_rect_of(args: &KeyboardArgs) -> &PageBox {
    let Some(over) = &args.over else {
        return &args.collision_rect;
    };
    &over.rect
}

pub fn board_keyboard_coordinates(args: &KeyboardArgs) -> Option<Point> {
    let direction = direction_of_key(&args.code)?;
    let from_rect = from_rect_of(args);
    let from = center_of(from_rect);
    let mut best: Option<Choice> = None;
    for droppable in &args.droppables {
        let to = center_of(&droppable.rect);
        if !is_ahead(direction, &from, &to) {
            continue;
        }
        let cost = cost_of(direction, &from, &to);
        let candidate = Choice {
            rect: &droppable.rect,
            cost,
        };
        best = Some(cheaper_of(best, candidate));
    }
    let best = best?;
    let landing = landing_of(best.rect, &args.collision_rect);
    Some(landing)
}
