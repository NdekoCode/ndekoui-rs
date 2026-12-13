//! Drag and drop, as @dnd-kit moves a draggable over droppables: the rules
//! that need no page. A press becomes a drag once its activation is met
//! (a distance for a mouse, a held delay for a finger, at once for
//! neither), or with Space or Enter on a focused draggable. The context
//! then measures the droppables, finds the ones under the drag with a
//! collision detection, and the first of them is the droppable the drag
//! is over. The arrow keys move a keyboard drag to coordinates a getter
//! picks. Sortable items move aside as a sorting strategy says, and the
//! announcements say each step for screen readers.
//!
//! Ported from @dnd-kit/core 6.3.1 (`core.esm.js`: collision detection,
//! sensors, announcements), @dnd-kit/sortable 10.0.0 (`sortable.esm.js`:
//! `arrayMove`, the list sorting strategies, `sortableKeyboardCoordinates`),
//! @dnd-kit/utilities 3.2.2 (`CSS`) and @dnd-kit/modifiers 9.0.0
//! (`restrictToHorizontalAxis`), MIT License, Copyright (c) 2021, Claudéric
//! Demers. THIRD_PARTY_NOTICES.md holds the full notice.

use std::cmp::Ordering;

use crate::motion::{PageBox, Point};

/// Where a drag starts from.
const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

/// How far the default keyboard getter moves a drag per arrow press, in
/// pixels.
const KEYBOARD_STEP: f64 = 25.0;

/// The keys that pick up a focused draggable.
const START_CODES: [&str; 2] = ["Space", "Enter"];

/// The keys that drop a keyboard drag.
const END_CODES: [&str; 3] = ["Space", "Enter", "Tab"];

/// The key that cancels a keyboard drag.
const CANCEL_CODE: &str = "Escape";

const ARROW_DOWN: &str = "ArrowDown";
const ARROW_RIGHT: &str = "ArrowRight";
const ARROW_UP: &str = "ArrowUp";
const ARROW_LEFT: &str = "ArrowLeft";

/// The arrows, in the order dnd-kit lists them.
const ARROWS: [&str; 4] = [ARROW_DOWN, ARROW_RIGHT, ARROW_UP, ARROW_LEFT];

/// The values a collision keeps, as `Number(value.toFixed(4))`.
const COLLISION_PRECISION: f64 = 10_000.0;

/// What a screen reader hears about a focused draggable, as dnd-kit's
/// `defaultScreenReaderInstructions`.
pub const DEFAULT_INSTRUCTIONS: &str = "\n    To pick up a draggable item, press the space bar.\n    While dragging, use the arrow keys to move the item.\n    Press space again to drop the item in its new position, or press escape to cancel.\n  ";

/// The transition a sortable item takes when it must not slide.
pub const DISABLED_TRANSITION: &str = "transform 0ms linear";

/// The transition the overlay of a keyboard drag takes between two
/// presses.
pub const KEYBOARD_OVERLAY_TRANSITION: &str = "transform 250ms ease";

/// The overlay's stacking order, as `DragOverlay`'s `zIndex`.
pub const OVERLAY_Z_INDEX: u32 = 999;

/// When a press becomes a drag, as a sensor's `activationConstraint`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Activation {
    /// As soon as the pointer is pressed.
    Immediate,
    /// Once the pointer has moved further than this, in pixels.
    Distance(f64),
    /// Once the pointer has been held this long, in milliseconds, without
    /// moving further than `tolerance` pixels.
    Delay { delay_ms: u64, tolerance: f64 },
}

/// What a pending press does after the pointer moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    /// Still waits for its activation.
    Wait,
    /// Becomes a drag.
    Start,
    /// Gives up: the finger moved before its delay ran out.
    Cancel,
}

/// Where a keyboard drag goes on an arrow press, as a `KeyboardSensor`'s
/// `coordinateGetter`: the top left corner the drag's box moves to, or
/// none to stay.
pub type CoordinateGetter = fn(&KeyboardArgs) -> Option<Point>;

/// The sensors a context listens with, as `useSensors`: the mouse and the
/// finger with their activation, and the keyboard with its coordinate
/// getter when there is a `KeyboardSensor`.
#[derive(Clone, Copy, Debug)]
pub struct Sensors {
    pub mouse: Activation,
    pub touch: Activation,
    pub keyboard: Option<CoordinateGetter>,
}

impl PartialEq for Sensors {
    fn eq(&self, other: &Self) -> bool {
        let same_mouse = self.mouse == other.mouse;
        let same_touch = self.touch == other.touch;
        let same_keyboard = is_same_getter(self.keyboard, other.keyboard);
        let same_pointers = same_mouse && same_touch;
        same_pointers && same_keyboard
    }
}

fn is_same_getter(first: Option<CoordinateGetter>, second: Option<CoordinateGetter>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => std::ptr::fn_addr_eq(first, second),
        (None, None) => true,
        _ => false,
    }
}

/// A change made to a drag's translation before it is drawn, as a modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    /// `restrictToHorizontalAxis`: the drag only moves sideways.
    RestrictToHorizontalAxis,
}

impl Modifier {
    /// The translation once modified.
    pub fn apply(self, translate: Point) -> Point {
        match self {
            Self::RestrictToHorizontalAxis => Point {
                x: translate.x,
                y: 0.0,
            },
        }
    }
}

/// Where a sortable item sits: its list and its index there.
#[derive(Clone, Debug, PartialEq)]
pub struct SortablePlace {
    pub container: String,
    pub index: usize,
}

/// A droppable as the context measured it, in the order it registered.
#[derive(Clone, Debug, PartialEq)]
pub struct Droppable {
    pub id: String,
    pub rect: PageBox,
    /// Its place when it is a sortable item.
    pub sortable: Option<SortablePlace>,
}

/// A droppable a collision detection found, and how near it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Collision {
    pub id: String,
    pub value: f64,
}

/// What a collision detection reads: the dragged id, the box the drag
/// covers, the droppables and the pointer, which a keyboard drag has none
/// of.
#[derive(Clone, Debug, PartialEq)]
pub struct CollisionArgs {
    pub active: String,
    pub collision_rect: PageBox,
    pub droppables: Vec<Droppable>,
    pub pointer: Option<Point>,
}

/// The droppable a drag is over, with its measured box.
#[derive(Clone, Debug, PartialEq)]
pub struct Over {
    pub id: String,
    pub rect: PageBox,
}

/// What a keyboard coordinate getter reads, as dnd-kit hands it the key
/// and the sensor's context.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardArgs {
    /// The `code` of the pressed key.
    pub code: String,
    /// The top left corner of the box the drag covers.
    pub current: Point,
    pub active: String,
    pub collision_rect: PageBox,
    pub droppables: Vec<Droppable>,
    pub over: Option<Over>,
}

/// What a drag event tells: the dragged id, the box it covers now, the
/// droppable it is over and how far it moved.
#[derive(Clone, Debug, PartialEq)]
pub struct DragEvent {
    pub active: String,
    pub active_rect: PageBox,
    pub over: Option<Over>,
    pub delta: Point,
}

/// What a key does to a keyboard drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    End,
    Cancel,
    Move,
}

/// How the overlay glides onto the dropped item, as `DragOverlay`'s
/// `dropAnimation`: the dropped item shows `active_opacity` meanwhile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropAnimation {
    pub duration_ms: u32,
    pub easing: &'static str,
    pub active_opacity: &'static str,
}

/// dnd-kit's `defaultDropAnimation`.
pub const DEFAULT_DROP_ANIMATION: DropAnimation = DropAnimation {
    duration_ms: 250,
    easing: "ease",
    active_opacity: "0",
};

/// A drag under way: the dragged id, its box when it started, where the
/// pointer started (none for the keyboard) and how far it moved.
#[derive(Clone, Debug, PartialEq)]
pub struct DragSession {
    pub active: String,
    pub initial_rect: PageBox,
    pub activation: Option<Point>,
    pub translate: Point,
    pub modifier: Option<Modifier>,
}

impl DragSession {
    /// A drag of `active` from `initial_rect`, started by a pointer at
    /// `activation` or by the keyboard.
    pub fn new(
        active: String,
        initial_rect: PageBox,
        activation: Option<Point>,
        modifier: Option<Modifier>,
    ) -> Self {
        Self {
            active,
            initial_rect,
            activation,
            translate: ORIGIN,
            modifier,
        }
    }

    /// Whether the keyboard started it.
    pub fn is_keyboard(&self) -> bool {
        self.activation.is_none()
    }

    /// The translation once the modifier changed it.
    pub fn modified_translate(&self) -> Point {
        let Some(modifier) = self.modifier else {
            return self.translate;
        };
        modifier.apply(self.translate)
    }

    /// The box the drag covers now.
    pub fn collision_rect(&self) -> PageBox {
        let moved = self.modified_translate();
        moved_box(self.initial_rect, moved)
    }

    /// Where the pointer is now, from where it started.
    pub fn pointer(&self) -> Option<Point> {
        let start = self.activation?;
        let x = start.x + self.translate.x;
        let y = start.y + self.translate.y;
        Some(Point { x, y })
    }

    /// What a collision detection reads for this drag.
    pub fn collision_args(&self, droppables: &[Droppable]) -> CollisionArgs {
        CollisionArgs {
            active: self.active.clone(),
            collision_rect: self.collision_rect(),
            droppables: droppables.to_vec(),
            pointer: self.pointer(),
        }
    }

    /// What a keyboard getter reads for a press of `code`.
    pub fn keyboard_args(
        &self,
        code: &str,
        droppables: &[Droppable],
        over: Option<Over>,
    ) -> KeyboardArgs {
        let collision_rect = self.collision_rect();
        let current = Point {
            x: collision_rect.left,
            y: collision_rect.top,
        };
        KeyboardArgs {
            code: code.to_string(),
            current,
            active: self.active.clone(),
            collision_rect,
            droppables: droppables.to_vec(),
            over,
        }
    }

    /// The translation a keyboard getter's `coordinates` give: from the
    /// corner the drag's box had at its first press.
    pub fn keyboard_translate(&self, coordinates: Point) -> Point {
        let x = coordinates.x - self.initial_rect.left;
        let y = coordinates.y - self.initial_rect.top;
        Point { x, y }
    }

    /// The event the callbacks and announcements get. Its `delta` is the
    /// pointer's move before the modifier, as dnd-kit's.
    pub fn event(&self, over: Option<Over>) -> DragEvent {
        DragEvent {
            active: self.active.clone(),
            active_rect: self.collision_rect(),
            over,
            delta: self.translate,
        }
    }
}

fn moved_box(rect: PageBox, by: Point) -> PageBox {
    PageBox {
        left: rect.left + by.x,
        top: rect.top + by.y,
        width: rect.width,
        height: rect.height,
    }
}

fn right_of(rect: PageBox) -> f64 {
    rect.left + rect.width
}

fn bottom_of(rect: PageBox) -> f64 {
    rect.top + rect.height
}

fn distance_between(first: Point, second: Point) -> f64 {
    let dx = first.x - second.x;
    let dy = first.y - second.y;
    dx.hypot(dy)
}

fn rounded(value: f64) -> f64 {
    let scaled = value * COLLISION_PRECISION;
    scaled.round() / COLLISION_PRECISION
}

fn center_of(rect: PageBox) -> Point {
    let x = rect.left + rect.width * 0.5;
    let y = rect.top + rect.height * 0.5;
    Point { x, y }
}

/// The corners of a box: top left, top right, bottom left, bottom right.
fn corners_of(rect: PageBox) -> [Point; 4] {
    let right = right_of(rect);
    let bottom = bottom_of(rect);
    [
        Point {
            x: rect.left,
            y: rect.top,
        },
        Point {
            x: right,
            y: rect.top,
        },
        Point {
            x: rect.left,
            y: bottom,
        },
        Point { x: right, y: bottom },
    ]
}

fn ascending(first: &Collision, second: &Collision) -> Ordering {
    let order = first.value.partial_cmp(&second.value);
    order.unwrap_or(Ordering::Equal)
}

fn descending(first: &Collision, second: &Collision) -> Ordering {
    ascending(second, first)
}

/// The droppables nearest the center of the drag's box first, as
/// `closestCenter`.
pub fn closest_center(args: &CollisionArgs) -> Vec<Collision> {
    let center = center_of(args.collision_rect);
    let mut collisions: Vec<Collision> = args
        .droppables
        .iter()
        .map(|droppable| {
            let value = distance_between(center_of(droppable.rect), center);
            let id = droppable.id.clone();
            Collision { id, value }
        })
        .collect();
    collisions.sort_by(ascending);
    collisions
}

fn corner_distance(rect: PageBox, collision_rect: PageBox) -> f64 {
    let corners = corners_of(collision_rect);
    let rect_corners = corners_of(rect);
    let mut total = 0.0;
    for (corner, rect_corner) in corners.iter().zip(rect_corners.iter()) {
        total += distance_between(*rect_corner, *corner);
    }
    rounded(total / 4.0)
}

/// The droppables whose corners are nearest the drag box's corners first,
/// as `closestCorners`.
pub fn closest_corners(args: &CollisionArgs) -> Vec<Collision> {
    let mut collisions: Vec<Collision> = args
        .droppables
        .iter()
        .map(|droppable| {
            let value = corner_distance(droppable.rect, args.collision_rect);
            let id = droppable.id.clone();
            Collision { id, value }
        })
        .collect();
    collisions.sort_by(ascending);
    collisions
}

/// The share of both boxes their overlap covers, as dnd-kit's
/// `getIntersectionRatio`: zero when they only touch.
fn intersection_ratio(entry: PageBox, target: PageBox) -> f64 {
    let top = target.top.max(entry.top);
    let left = target.left.max(entry.left);
    let right = right_of(target).min(right_of(entry));
    let bottom = bottom_of(target).min(bottom_of(entry));
    let is_wide = left < right;
    let is_tall = top < bottom;
    let overlaps = is_wide && is_tall;
    if !overlaps {
        return 0.0;
    }
    let width = right - left;
    let height = bottom - top;
    let target_area = target.width * target.height;
    let entry_area = entry.width * entry.height;
    let intersection_area = width * height;
    let union_area = target_area + entry_area - intersection_area;
    rounded(intersection_area / union_area)
}

/// The droppables the drag's box overlaps most first, as
/// `rectIntersection`.
pub fn rect_intersection(args: &CollisionArgs) -> Vec<Collision> {
    let mut collisions = Vec::new();
    for droppable in &args.droppables {
        let value = intersection_ratio(droppable.rect, args.collision_rect);
        if value <= 0.0 {
            continue;
        }
        let id = droppable.id.clone();
        collisions.push(Collision { id, value });
    }
    collisions.sort_by(descending);
    collisions
}

fn is_point_within(point: Point, rect: PageBox) -> bool {
    let is_below_top = rect.top <= point.y;
    let is_above_bottom = point.y <= bottom_of(rect);
    let is_right_of_left = rect.left <= point.x;
    let is_left_of_right = point.x <= right_of(rect);
    let is_within_height = is_below_top && is_above_bottom;
    let is_within_width = is_right_of_left && is_left_of_right;
    is_within_height && is_within_width
}

/// The droppables under the pointer, the one whose corners are nearest it
/// first, as `pointerWithin`. A keyboard drag has no pointer, so none.
pub fn pointer_within(args: &CollisionArgs) -> Vec<Collision> {
    let Some(pointer) = args.pointer else {
        return Vec::new();
    };
    let mut collisions = Vec::new();
    for droppable in &args.droppables {
        let is_under = is_point_within(pointer, droppable.rect);
        if !is_under {
            continue;
        }
        let corners = corners_of(droppable.rect);
        let mut total = 0.0;
        for corner in corners {
            total += distance_between(pointer, corner);
        }
        let value = rounded(total / 4.0);
        let id = droppable.id.clone();
        collisions.push(Collision { id, value });
    }
    collisions.sort_by(ascending);
    collisions
}

/// The droppable of the first collision, with its box.
pub fn over_of(collisions: &[Collision], droppables: &[Droppable]) -> Option<Over> {
    let first = collisions.first()?;
    let droppable = droppables
        .iter()
        .find(|candidate| candidate.id == first.id)?;
    let id = droppable.id.clone();
    let rect = droppable.rect;
    Some(Over { id, rect })
}

fn has_exceeded_distance(delta: Point, measurement: f64) -> bool {
    let length = delta.x.hypot(delta.y);
    length > measurement
}

/// What a pending press does once the pointer moved from `initial` to
/// `now`, as the pointer sensors check their activation constraint.
pub fn pending_verdict(activation: Activation, initial: Point, now: Point) -> Pending {
    let delta = Point {
        x: initial.x - now.x,
        y: initial.y - now.y,
    };
    match activation {
        Activation::Immediate => Pending::Start,
        Activation::Distance(distance) => {
            let has_moved = has_exceeded_distance(delta, distance);
            if has_moved {
                return Pending::Start;
            }
            Pending::Wait
        }
        Activation::Delay { tolerance, .. } => {
            let has_moved = has_exceeded_distance(delta, tolerance);
            if has_moved {
                return Pending::Cancel;
            }
            Pending::Wait
        }
    }
}

/// Whether the key with `code` picks up a focused draggable.
pub fn starts_drag(code: &str) -> bool {
    START_CODES.contains(&code)
}

/// What the key with `code` does to a keyboard drag.
pub fn key_action(code: &str) -> KeyAction {
    let ends = END_CODES.contains(&code);
    if ends {
        return KeyAction::End;
    }
    let cancels = code == CANCEL_CODE;
    if cancels {
        return KeyAction::Cancel;
    }
    KeyAction::Move
}

/// Whether `code` is an arrow key.
pub fn is_arrow(code: &str) -> bool {
    ARROWS.contains(&code)
}

/// Moves a keyboard drag 25 pixels along the arrow, as dnd-kit's
/// `defaultKeyboardCoordinateGetter`.
pub fn default_keyboard_coordinates(args: &KeyboardArgs) -> Option<Point> {
    let current = args.current;
    match args.code.as_str() {
        ARROW_RIGHT => Some(Point {
            x: current.x + KEYBOARD_STEP,
            y: current.y,
        }),
        ARROW_LEFT => Some(Point {
            x: current.x - KEYBOARD_STEP,
            y: current.y,
        }),
        ARROW_DOWN => Some(Point {
            x: current.x,
            y: current.y + KEYBOARD_STEP,
        }),
        ARROW_UP => Some(Point {
            x: current.x,
            y: current.y - KEYBOARD_STEP,
        }),
        _ => None,
    }
}

/// Whether `rect` lies ahead of the drag's box along the arrow `code`.
fn is_ahead_of(code: &str, collision_rect: PageBox, rect: PageBox) -> bool {
    match code {
        ARROW_DOWN => collision_rect.top < rect.top,
        ARROW_UP => collision_rect.top > rect.top,
        ARROW_LEFT => collision_rect.left > rect.left,
        ARROW_RIGHT => collision_rect.left < rect.left,
        _ => false,
    }
}

fn is_same_container(first: &Droppable, second: &Droppable) -> bool {
    let (Some(first), Some(second)) = (&first.sortable, &second.sortable) else {
        return false;
    };
    first.container == second.container
}

fn is_after(first: &Droppable, second: &Droppable) -> bool {
    let (Some(first_place), Some(second_place)) = (&first.sortable, &second.sortable) else {
        return false;
    };
    let shares_container = is_same_container(first, second);
    if !shares_container {
        return false;
    }
    first_place.index < second_place.index
}

/// The id the arrow leads to: the nearest droppable ahead, or the next one
/// when the nearest is already the one the drag is over.
fn next_droppable_id(args: &KeyboardArgs) -> Option<String> {
    let ahead: Vec<Droppable> = args
        .droppables
        .iter()
        .filter(|droppable| is_ahead_of(&args.code, args.collision_rect, droppable.rect))
        .cloned()
        .collect();
    let corner_args = CollisionArgs {
        active: args.active.clone(),
        collision_rect: args.collision_rect,
        droppables: ahead,
        pointer: None,
    };
    let collisions = closest_corners(&corner_args);
    let first = collisions.first()?;
    let over_id = args.over.as_ref().map(|over| over.id.as_str());
    let is_over_first = over_id == Some(first.id.as_str());
    let has_next = collisions.len() > 1;
    let skips_first = is_over_first && has_next;
    if skips_first {
        return Some(collisions[1].id.clone());
    }
    Some(first.id.clone())
}

/// Moves a keyboard drag onto the nearest sortable item or droppable along
/// the arrow, as `sortableKeyboardCoordinates`. Within one list, an item
/// after the dragged one is reached by its far edge.
pub fn sortable_keyboard_coordinates(args: &KeyboardArgs) -> Option<Point> {
    let is_arrow_key = is_arrow(&args.code);
    if !is_arrow_key {
        return None;
    }
    let closest_id = next_droppable_id(args)?;
    let active = args
        .droppables
        .iter()
        .find(|droppable| droppable.id == args.active)?;
    let next = args
        .droppables
        .iter()
        .find(|droppable| droppable.id == closest_id)?;
    let shares_container = is_same_container(active, next);
    let corner = Point {
        x: next.rect.left,
        y: next.rect.top,
    };
    if !shares_container {
        return Some(corner);
    }
    let is_after_active = is_after(active, next);
    if !is_after_active {
        return Some(corner);
    }
    let offset_x = args.collision_rect.width - next.rect.width;
    let offset_y = args.collision_rect.height - next.rect.height;
    let has_both = offset_x != 0.0 && offset_y != 0.0;
    if has_both {
        return Some(corner);
    }
    let x = corner.x - offset_x;
    let y = corner.y - offset_y;
    Some(Point { x, y })
}

/// Moves the item at `from` to `to`, as `arrayMove`.
pub fn array_move<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    let mut moved = items.to_vec();
    let is_inside = from < moved.len();
    if !is_inside {
        return moved;
    }
    let item = moved.remove(from);
    let place = to.min(moved.len());
    moved.insert(place, item);
    moved
}

/// What a sorting strategy reads: the boxes of the list's items in order,
/// the dragged item's box, and the indexes of the dragged item, of the
/// item it is over and of the item being placed.
#[derive(Clone, Copy, Debug)]
pub struct SortingArgs<'a> {
    pub rects: &'a [Option<PageBox>],
    pub active_rect: Option<PageBox>,
    pub active_index: usize,
    pub over_index: usize,
    pub index: usize,
}

/// How the items of a sortable list move aside, as `SortableContext`'s
/// strategy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortingStrategy {
    /// `verticalListSortingStrategy`.
    VerticalList,
    /// `horizontalListSortingStrategy`.
    HorizontalList,
}

impl SortingStrategy {
    /// The translation of the item at `args.index`.
    pub fn translate(self, args: SortingArgs) -> Option<Point> {
        match self {
            Self::VerticalList => vertical_list_sorting(args),
            Self::HorizontalList => horizontal_list_sorting(args),
        }
    }
}

fn rect_at(rects: &[Option<PageBox>], index: usize) -> Option<PageBox> {
    rects.get(index).copied().flatten()
}

fn rect_before(rects: &[Option<PageBox>], index: usize) -> Option<PageBox> {
    let previous = index.checked_sub(1)?;
    rect_at(rects, previous)
}

fn vertical_gap(rects: &[Option<PageBox>], index: usize, active_index: usize) -> f64 {
    let Some(current) = rect_at(rects, index) else {
        return 0.0;
    };
    let previous = rect_before(rects, index);
    let next = rect_at(rects, index + 1);
    let gap_before = previous.map(|rect| current.top - bottom_of(rect));
    let gap_after = next.map(|rect| rect.top - bottom_of(current));
    let is_after_active = active_index < index;
    if is_after_active {
        return gap_before.or(gap_after).unwrap_or(0.0);
    }
    gap_after.or(gap_before).unwrap_or(0.0)
}

fn horizontal_gap(rects: &[Option<PageBox>], index: usize, active_index: usize) -> f64 {
    let Some(current) = rect_at(rects, index) else {
        return 0.0;
    };
    let previous = rect_before(rects, index);
    let next = rect_at(rects, index + 1);
    let has_neighbour = previous.is_some() || next.is_some();
    if !has_neighbour {
        return 0.0;
    }
    let gap_before = previous.map(|rect| current.left - right_of(rect));
    let gap_after = next.map(|rect| rect.left - right_of(current));
    let is_after_active = active_index < index;
    if is_after_active {
        return gap_before.or(gap_after).unwrap_or(0.0);
    }
    gap_after.or(gap_before).unwrap_or(0.0)
}

/// The distance the dragged item travels to the over item's place along
/// one axis, from its `start` and `end` edges to the over item's.
fn travel_to(is_forward: bool, active: (f64, f64), over: (f64, f64)) -> f64 {
    if is_forward {
        return over.1 - active.1;
    }
    over.0 - active.0
}

/// `verticalListSortingStrategy`.
fn vertical_list_sorting(args: SortingArgs) -> Option<Point> {
    let active_rect = rect_at(args.rects, args.active_index).or(args.active_rect)?;
    let is_active = args.index == args.active_index;
    if is_active {
        let over_rect = rect_at(args.rects, args.over_index)?;
        let is_forward = args.active_index < args.over_index;
        let active_edges = (active_rect.top, bottom_of(active_rect));
        let over_edges = (over_rect.top, bottom_of(over_rect));
        let y = travel_to(is_forward, active_edges, over_edges);
        return Some(Point { x: 0.0, y });
    }
    let gap = vertical_gap(args.rects, args.index, args.active_index);
    let is_after_active = args.index > args.active_index;
    let is_up_to_over = args.index <= args.over_index;
    let is_before_active = args.index < args.active_index;
    let is_from_over = args.index >= args.over_index;
    let moves_up = is_after_active && is_up_to_over;
    let moves_down = is_before_active && is_from_over;
    let step = active_rect.height + gap;
    if moves_up {
        return Some(Point { x: 0.0, y: -step });
    }
    if moves_down {
        return Some(Point { x: 0.0, y: step });
    }
    Some(ORIGIN)
}

/// `horizontalListSortingStrategy`.
fn horizontal_list_sorting(args: SortingArgs) -> Option<Point> {
    let active_rect = rect_at(args.rects, args.active_index).or(args.active_rect)?;
    let gap = horizontal_gap(args.rects, args.index, args.active_index);
    let is_active = args.index == args.active_index;
    if is_active {
        let over_rect = rect_at(args.rects, args.over_index)?;
        let is_forward = args.active_index < args.over_index;
        let active_edges = (active_rect.left, right_of(active_rect));
        let over_edges = (over_rect.left, right_of(over_rect));
        let x = travel_to(is_forward, active_edges, over_edges);
        return Some(Point { x, y: 0.0 });
    }
    let is_after_active = args.index > args.active_index;
    let is_up_to_over = args.index <= args.over_index;
    let is_before_active = args.index < args.active_index;
    let is_from_over = args.index >= args.over_index;
    let moves_left = is_after_active && is_up_to_over;
    let moves_right = is_before_active && is_from_over;
    let step = active_rect.width + gap;
    if moves_left {
        return Some(Point { x: -step, y: 0.0 });
    }
    if moves_right {
        return Some(Point { x: step, y: 0.0 });
    }
    Some(ORIGIN)
}

/// How a sortable item glides to its place, as `useSortable`'s
/// `transition`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SortTransition {
    pub duration_ms: u32,
    pub easing: &'static str,
}

/// The place of the item at `index` once the item at `active` moved to
/// `over`, as `arrayMove(items, active, over).indexOf(id)`.
pub fn index_after_move(index: usize, active: usize, over: usize) -> usize {
    let is_active = index == active;
    if is_active {
        return over;
    }
    let is_after_active = active < index;
    let is_up_to_over = index <= over;
    let moves_up = is_after_active && is_up_to_over;
    if moves_up {
        return index - 1;
    }
    let is_from_over = over <= index;
    let is_before_active = index < active;
    let moves_down = is_from_over && is_before_active;
    if moves_down {
        return index + 1;
    }
    index
}

/// What a sortable item reads to draw itself, as `useSortable` reads its
/// list, the drag and what it kept from its last render.
#[derive(Clone, Copy, Debug)]
pub struct SortableArgs<'a> {
    pub id: &'a str,
    pub items: &'a [String],
    /// The items when the item last drew itself.
    pub previous_items: &'a [String],
    /// The place the item last expected to end at.
    pub previous_new_index: usize,
    /// Whether a drag held an item a moment ago.
    pub was_dragging: bool,
    pub active: Option<&'a str>,
    pub over: Option<&'a str>,
    /// The measured boxes of the items, in the list's order.
    pub rects: &'a [Option<PageBox>],
    /// The dragged item's box, when it is not in this list.
    pub active_rect: Option<PageBox>,
    pub strategy: SortingStrategy,
    /// Whether a `DragOverlay` draws the drag, so the item stays in the list.
    pub uses_overlay: bool,
    pub is_keyboard: bool,
    /// How far the drag moved, once modified.
    pub translate: Point,
    pub transition: Option<SortTransition>,
}

/// What a sortable item draws: its translation, its `transition`, the
/// place it expects to end at, and whether it glides to a new place.
#[derive(Clone, Debug, PartialEq)]
pub struct SortableLook {
    pub transform: Option<Point>,
    pub transition: Option<String>,
    pub new_index: usize,
    pub animates_layout: bool,
}

fn position_of(items: &[String], id: &str) -> Option<usize> {
    items.iter().position(|item| item == id)
}

/// `defaultAnimateLayoutChanges`: whether the item glides to a new place
/// after its list changed.
fn animates_layout_changes(args: &SortableArgs, index: usize, items_changed: bool) -> bool {
    let has_transition = args.transition.is_some();
    let can_animate = has_transition && args.was_dragging;
    if !can_animate {
        return false;
    }
    let is_expected = index == args.previous_new_index;
    let settles_in_place = items_changed && is_expected;
    if settles_in_place {
        return false;
    }
    let is_sorting = args.active.is_some();
    if is_sorting {
        return true;
    }
    !is_expected
}

/// `useSortable`'s `getTransition`, but for the derived transform the
/// binding handles.
fn transition_of(
    args: &SortableArgs,
    index: usize,
    items_changed: bool,
    shows_source: bool,
    animates_layout: bool,
) -> Option<String> {
    let is_expected = index == args.previous_new_index;
    let settles_in_place = items_changed && is_expected;
    if settles_in_place {
        return Some(DISABLED_TRANSITION.to_string());
    }
    let follows_pointer = shows_source && !args.is_keyboard;
    if follows_pointer {
        return None;
    }
    let transition = args.transition?;
    let is_sorting = args.active.is_some();
    let glides = is_sorting || animates_layout;
    if !glides {
        return None;
    }
    let css = css_transition(transition.duration_ms, transition.easing);
    Some(css)
}

/// What a sortable item draws, as `useSortable` and its list's
/// `SortableContext` work it out. An item missing from the list stays put.
pub fn sortable_look(args: &SortableArgs) -> SortableLook {
    let Some(index) = position_of(args.items, args.id) else {
        return SortableLook {
            transform: None,
            transition: None,
            new_index: 0,
            animates_layout: false,
        };
    };
    let active_index = args.active.and_then(|id| position_of(args.items, id));
    let over_index = args.over.and_then(|id| position_of(args.items, id));
    let items_changed = args.items != args.previous_items;
    let is_over_elsewhere = over_index.is_some() && active_index.is_none();
    let disables_transforms = is_over_elsewhere || items_changed;
    let is_dragging = args.active == Some(args.id);
    let shows_source = !args.uses_overlay && is_dragging;
    let mut transform = None;
    let mut new_index = index;
    if let (Some(active_index), Some(over_index)) = (active_index, over_index) {
        new_index = index_after_move(index, active_index, over_index);
        let displaces = !disables_transforms;
        if displaces && shows_source {
            transform = Some(args.translate);
        }
        if displaces && !shows_source {
            let sorting = SortingArgs {
                rects: args.rects,
                active_rect: args.active_rect,
                active_index,
                over_index,
                index,
            };
            transform = args.strategy.translate(sorting);
        }
    }
    let animates_layout = animates_layout_changes(args, index, items_changed);
    let transition = transition_of(args, index, items_changed, shows_source, animates_layout);
    SortableLook {
        transform,
        transition,
        new_index,
        animates_layout,
    }
}

/// The translation that puts an item back where it was drawn before its
/// list moved it, as `useDerivedTransform`: none when it did not move.
pub fn derived_translate(before: PageBox, now: PageBox) -> Option<Point> {
    let x = before.left - now.left;
    let y = before.top - now.top;
    let has_moved = x != 0.0 || y != 0.0;
    if !has_moved {
        return None;
    }
    Some(Point { x, y })
}

/// What an element is to a context, as its mark says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    /// `useDraggable`'s node.
    Drag,
    /// `useDroppable`'s node.
    Drop,
    /// `useSortable`'s node, both at once.
    Sort,
}

impl MarkKind {
    fn name(self) -> &'static str {
        match self {
            Self::Drag => "drag",
            Self::Drop => "drop",
            Self::Sort => "sort",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "drag" => Some(Self::Drag),
            "drop" => Some(Self::Drop),
            "sort" => Some(Self::Sort),
            _ => None,
        }
    }

    /// Whether the element can be dragged.
    pub fn drags(self) -> bool {
        self != Self::Drop
    }

    /// Whether the element takes drops.
    pub fn drops(self) -> bool {
        self != Self::Drag
    }
}

/// The `data-ndekoui-dnd` mark of an element: its context, the hook that
/// set it (so two elements of one id stay apart), its kind and its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub context: u64,
    pub instance: u64,
    pub kind: MarkKind,
    pub id: String,
}

impl Mark {
    /// The attribute's value: `context:instance:kind:id`.
    pub fn value(&self) -> String {
        let kind = self.kind.name();
        format!("{}:{}:{kind}:{}", self.context, self.instance, self.id)
    }

    /// Reads an attribute's value; the id keeps any colon it has.
    pub fn parse(value: &str) -> Option<Self> {
        let mut parts = value.splitn(4, ':');
        let context = parts.next()?.parse().ok()?;
        let instance = parts.next()?.parse().ok()?;
        let kind = MarkKind::from_name(parts.next()?)?;
        let id = parts.next()?.to_string();
        Some(Self {
            context,
            instance,
            kind,
            id,
        })
    }
}

/// The `data-ndekoui-dnd-handle` mark of the element whose press starts a
/// drag, as the element `listeners` go on: `context:id`.
pub fn handle_mark(context: u64, id: &str) -> String {
    format!("{context}:{id}")
}

/// Reads a handle mark: its context and the id it drags.
pub fn parse_handle_mark(value: &str) -> Option<(u64, String)> {
    let (context, id) = value.split_once(':')?;
    let context = context.parse().ok()?;
    Some((context, id.to_string()))
}

/// The `aria-describedby` of a context's draggables, as
/// `useUniqueId('DndDescribedBy', id)`.
pub fn described_by_of(context_id: &str) -> String {
    format!("DndDescribedBy-{context_id}")
}

/// The id of a context's live region, as `useUniqueId('DndLiveRegion')`.
pub fn live_region_id_of(number: u64) -> String {
    format!("DndLiveRegion-{number}")
}

/// The style of the hidden instructions, as dnd-kit's `HiddenText`.
pub const HIDDEN_TEXT_STYLE: &str = "display:none";

/// The style of the live region, as dnd-kit's `LiveRegion`.
pub const LIVE_REGION_STYLE: &str = "position:fixed;top:0;left:0;width:1px;height:1px;margin:-1px;border:0;padding:0;overflow:hidden;clip:rect(0 0 0 0);clip-path:inset(100%);white-space:nowrap";

/// The attribute that marks the elements of a context.
pub const MARK_ATTRIBUTE: &str = "data-ndekoui-dnd";

/// The attribute that marks the element a press on starts a drag.
pub const HANDLE_ATTRIBUTE: &str = "data-ndekoui-dnd-handle";

/// The attribute that marks a context's overlay.
pub const OVERLAY_ATTRIBUTE: &str = "data-ndekoui-dnd-overlay";

/// The droppables measured in the page, in its order: one per id, the last
/// element of an id winning, as dnd-kit's map of droppables.
pub fn droppables_of(measured: Vec<(Mark, PageBox)>) -> Vec<Droppable> {
    let mut droppables: Vec<Droppable> = Vec::new();
    for (mark, rect) in measured {
        let takes_drops = mark.kind.drops();
        if !takes_drops {
            continue;
        }
        let known = droppables.iter_mut().find(|droppable| droppable.id == mark.id);
        if let Some(known) = known {
            known.rect = rect;
            continue;
        }
        droppables.push(Droppable {
            id: mark.id,
            rect,
            sortable: None,
        });
    }
    droppables
}

/// Whether two "over" states name the same droppable, as dnd-kit fires
/// `onDragOver` only when the id changes.
pub fn is_same_over(first: Option<&Over>, second: Option<&Over>) -> bool {
    let first_id = first.map(|over| over.id.as_str());
    let second_id = second.map(|over| over.id.as_str());
    first_id == second_id
}

/// Whether the overlay must glide at all: dnd-kit skips a drop animation
/// whose first and last keyframes are the same.
pub fn needs_drop_animation(current: Point, target: Point) -> bool {
    let from = css_transform(current);
    let to = css_transform(target);
    from != to
}

/// The style of the overlay as it glides onto the dropped item.
pub fn settling_overlay_style(rect: PageBox, translate: Point, animation: DropAnimation) -> String {
    let resting = overlay_style(rect, translate, false);
    let transition = css_transition(animation.duration_ms, animation.easing);
    format!("{resting};transition:{transition}")
}

/// A pixel value rounded as JavaScript's `Math.round`, halves up.
fn whole_pixels(value: f64) -> i64 {
    let shifted = value + 0.5;
    shifted.floor() as i64
}

/// `CSS.Translate.toString`: `translate3d(12px, -4px, 0)`.
pub fn css_translate(translate: Point) -> String {
    let x = whole_pixels(translate.x);
    let y = whole_pixels(translate.y);
    format!("translate3d({x}px, {y}px, 0)")
}

/// `CSS.Transform.toString` of a translation at scale 1.
pub fn css_transform(translate: Point) -> String {
    let moved = css_translate(translate);
    format!("{moved} scaleX(1) scaleY(1)")
}

/// `CSS.Transition.toString` of a transform transition.
pub fn css_transition(duration_ms: u32, easing: &str) -> String {
    format!("transform {duration_ms}ms {easing}")
}

/// The style of the overlay: fixed on the dragged item's first box, moved
/// by the drag, as `PositionedOverlay` draws it.
pub fn overlay_style(rect: PageBox, translate: Point, is_keyboard: bool) -> String {
    let transform = css_transform(translate);
    let mut style = format!(
        "position:fixed;touch-action:none;width:{}px;height:{}px;top:{}px;left:{}px;transform:{transform};",
        rect.width, rect.height, rect.top, rect.left
    );
    if is_keyboard {
        style.push_str("transition:");
        style.push_str(KEYBOARD_OVERLAY_TRANSITION);
        style.push(';');
    }
    let z_index = format!("z-index:{OVERLAY_Z_INDEX}");
    style.push_str(&z_index);
    style
}

/// The translation the overlay ends its drop on: the dropped item's place
/// now, from the overlay's first box, as `createDefaultDropAnimation`.
pub fn drop_translate(initial_rect: PageBox, active_rect: PageBox) -> Point {
    let x = active_rect.left - initial_rect.left;
    let y = active_rect.top - initial_rect.top;
    Point { x, y }
}

/// The numbers inside a computed `matrix(...)` or `matrix3d(...)`, with
/// the places of its x and y translation.
fn matrix_of(transform: &str) -> Option<(&str, usize, usize)> {
    if let Some(inner) = transform.strip_prefix("matrix3d(") {
        return Some((inner, 12, 13));
    }
    let inner = transform.strip_prefix("matrix(")?;
    Some((inner, 4, 5))
}

/// The translation a computed `transform` holds, as `parseTransform`
/// reads `matrix(...)` and `matrix3d(...)`.
pub fn parse_translation(transform: &str) -> Option<Point> {
    let (values, x_at, y_at) = matrix_of(transform)?;
    let inner = values.strip_suffix(')')?;
    let numbers: Vec<f64> = inner
        .split(',')
        .filter_map(|part| part.trim().parse().ok())
        .collect();
    let x = *numbers.get(x_at)?;
    let y = *numbers.get(y_at)?;
    Some(Point { x, y })
}

/// `defaultAnnouncements.onDragStart`.
pub fn default_start_announcement(event: &DragEvent) -> String {
    format!("Picked up draggable item {}.", event.active)
}

/// `defaultAnnouncements.onDragOver`.
pub fn default_over_announcement(event: &DragEvent) -> String {
    let Some(over) = &event.over else {
        return format!(
            "Draggable item {} is no longer over a droppable area.",
            event.active
        );
    };
    format!(
        "Draggable item {} was moved over droppable area {}.",
        event.active, over.id
    )
}

/// `defaultAnnouncements.onDragEnd`.
pub fn default_end_announcement(event: &DragEvent) -> String {
    let Some(over) = &event.over else {
        return format!("Draggable item {} was dropped.", event.active);
    };
    format!(
        "Draggable item {} was dropped over droppable area {}",
        event.active, over.id
    )
}

/// `defaultAnnouncements.onDragCancel`.
pub fn default_cancel_announcement(event: &DragEvent) -> String {
    format!(
        "Dragging was cancelled. Draggable item {} was dropped.",
        event.active
    )
}
