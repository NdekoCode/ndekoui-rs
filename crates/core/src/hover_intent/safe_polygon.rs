//! The safe polygon: the way from a trigger to its popup along which the
//! popup stays open after the pointer leaves the trigger, as Base UI's
//! `safePolygon` draws it.

use crate::position::{PhysicalSide, Rect};

/// Below this speed, in pixels per millisecond, the pointer counts as
/// resting outside the trigger, and the popup closes.
const CURSOR_SPEED_THRESHOLD: f64 = 0.1;
/// How far, in pixels, the polygon reaches past the point where the
/// pointer left and past the popup's near edge.
const POLYGON_BUFFER: f64 = 0.5;
/// How long, in milliseconds, the pointer may stay in the polygon without
/// reaching the popup before the popup closes.
pub const POLYGON_CLOSE_MS: u32 = 40;

/// One pointer event while the polygon follows the pointer: a move over
/// the page, or the pointer leaving the trigger or the popup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolygonMove {
    /// The pointer's `clientX`.
    pub x: f64,
    /// The pointer's `clientY`.
    pub y: f64,
    /// The pointer leaves an element (`mouseleave`), rather than moves.
    pub is_leave: bool,
    /// The event's target is inside the popup.
    pub over_popup: bool,
    /// The event's target is inside the trigger.
    pub over_trigger: bool,
    /// The pointer leaves for an element inside the popup (the leave's
    /// `relatedTarget`).
    pub onto_popup: bool,
    /// The trigger's box, as `getBoundingClientRect` reads it now.
    pub trigger: Rect,
    /// The popup's box, as `getBoundingClientRect` reads it now.
    pub popup: Rect,
    /// The time of the event, in milliseconds, as `performance.now()`
    /// reads it.
    pub now: f64,
}

/// What a pointer event does to the popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolygonVerdict {
    /// It stays open.
    Stay,
    /// It closes.
    Close,
    /// It closes after this many milliseconds, unless the pointer moves
    /// again first.
    CloseAfter(u32),
}

/// The safe polygon of one exit from a trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SafePolygon {
    side: PhysicalSide,
    x: f64,
    y: f64,
    has_landed: bool,
    last_point: Option<(f64, f64)>,
    last_time: f64,
}

impl SafePolygon {
    /// The polygon of a pointer that left the trigger at `x`, `y` while the
    /// popup sat on `side`, at time `now`.
    pub fn new(side: PhysicalSide, x: f64, y: f64, now: f64) -> Self {
        Self {
            side,
            x,
            y,
            has_landed: false,
            last_point: None,
            last_time: now,
        }
    }

    /// What the pointer event does to the popup: `has_open_child` when a
    /// popup nested in it is open, which keeps it open.
    pub fn moved(&mut self, moved: &PolygonMove, has_open_child: bool) -> PolygonVerdict {
        if moved.over_popup {
            self.has_landed = true;
            if !moved.is_leave {
                return PolygonVerdict::Stay;
            }
        }
        if moved.over_trigger {
            self.has_landed = false;
            if !moved.is_leave {
                self.has_landed = true;
                return PolygonVerdict::Stay;
            }
        }
        let leaves_onto_popup = moved.is_leave && moved.onto_popup;
        if leaves_onto_popup {
            return PolygonVerdict::Stay;
        }
        if has_open_child {
            return PolygonVerdict::Stay;
        }
        let shape = Shape::of(self.side, self.x, self.y, moved.trigger, moved.popup);
        if shape.leaves_away() {
            return PolygonVerdict::Close;
        }
        if shape.trough_holds(moved.x, moved.y) {
            return PolygonVerdict::Stay;
        }
        let is_on_trigger = is_inside_rect(moved.x, moved.y, moved.trigger);
        let landed_and_left = self.has_landed && !is_on_trigger;
        if landed_and_left {
            return PolygonVerdict::Close;
        }
        if !moved.is_leave {
            let is_slow = self.is_moving_slowly(moved.x, moved.y, moved.now);
            if is_slow {
                return PolygonVerdict::Close;
            }
        }
        let is_inside = shape.holds(moved.x, moved.y);
        if !is_inside {
            return PolygonVerdict::Close;
        }
        if self.has_landed {
            return PolygonVerdict::Stay;
        }
        PolygonVerdict::CloseAfter(POLYGON_CLOSE_MS)
    }

    fn is_moving_slowly(&mut self, x: f64, y: f64, now: f64) -> bool {
        let elapsed = now - self.last_time;
        let last_point = self.last_point;
        self.last_point = Some((x, y));
        self.last_time = now;
        let Some((last_x, last_y)) = last_point else {
            return false;
        };
        if elapsed == 0.0 {
            return false;
        }
        let delta_x = x - last_x;
        let delta_y = y - last_y;
        let distance_squared = delta_x * delta_x + delta_y * delta_y;
        let threshold_squared = CURSOR_SPEED_THRESHOLD * CURSOR_SPEED_THRESHOLD;
        let limit = elapsed * elapsed * threshold_squared;
        distance_squared < limit
    }
}

/// The trigger, the popup and where the pointer left, as the polygon reads
/// them on one event.
struct Shape {
    side: PhysicalSide,
    x: f64,
    y: f64,
    trigger: Rect,
    popup: Rect,
    leaves_from_right: bool,
    leaves_from_bottom: bool,
    is_popup_wider: bool,
    is_popup_taller: bool,
}

impl Shape {
    fn of(side: PhysicalSide, x: f64, y: f64, trigger: Rect, popup: Rect) -> Self {
        let popup_middle_x = popup.right() - popup.width / 2.0;
        let popup_middle_y = popup.bottom() - popup.height / 2.0;
        Self {
            side,
            x,
            y,
            trigger,
            popup,
            leaves_from_right: x > popup_middle_x,
            leaves_from_bottom: y > popup_middle_y,
            is_popup_wider: popup.width > trigger.width,
            is_popup_taller: popup.height > trigger.height,
        }
    }

    /// The pointer left on the side away from the popup. A pixel of slack
    /// covers rounding.
    fn leaves_away(&self) -> bool {
        match self.side {
            PhysicalSide::Top => self.y >= self.trigger.bottom() - 1.0,
            PhysicalSide::Bottom => self.y <= self.trigger.y + 1.0,
            PhysicalSide::Left => self.x >= self.trigger.right() - 1.0,
            PhysicalSide::Right => self.x <= self.trigger.x + 1.0,
        }
    }

    /// The narrower of the two boxes across the gap between them.
    fn narrower(&self) -> Rect {
        if self.is_popup_wider {
            return self.trigger;
        }
        self.popup
    }

    /// The shorter of the two boxes across the gap between them.
    fn shorter(&self) -> Rect {
        if self.is_popup_taller {
            return self.trigger;
        }
        self.popup
    }

    /// The point is in the gap between the trigger and the popup, as wide
    /// as the narrower of the two.
    fn trough_holds(&self, x: f64, y: f64) -> bool {
        let narrower = self.narrower();
        let shorter = self.shorter();
        let left = narrower.x;
        let right = narrower.right();
        let top = shorter.y;
        let bottom = shorter.bottom();
        let trigger = self.trigger;
        let popup = self.popup;
        match self.side {
            PhysicalSide::Top => {
                let near = trigger.y + 1.0;
                let far = popup.bottom() - 1.0;
                is_inside_axis_aligned_rect(x, y, (left, near), (right, far))
            }
            PhysicalSide::Bottom => {
                let near = popup.y + 1.0;
                let far = trigger.bottom() - 1.0;
                is_inside_axis_aligned_rect(x, y, (left, near), (right, far))
            }
            PhysicalSide::Left => {
                let near = popup.right() - 1.0;
                let far = trigger.x + 1.0;
                is_inside_axis_aligned_rect(x, y, (near, bottom), (far, top))
            }
            PhysicalSide::Right => {
                let near = trigger.right() - 1.0;
                let far = popup.x + 1.0;
                is_inside_axis_aligned_rect(x, y, (near, bottom), (far, top))
            }
        }
    }

    /// The point is in the polygon from where the pointer left to the
    /// popup's near edge.
    fn holds(&self, x: f64, y: f64) -> bool {
        let corners = match self.side {
            PhysicalSide::Top => self.corners_above(),
            PhysicalSide::Bottom => self.corners_below(),
            PhysicalSide::Left => self.corners_left(),
            PhysicalSide::Right => self.corners_right(),
        };
        is_point_in_quadrilateral(x, y, corners)
    }

    /// The two points across the pointer's exit on a vertical side: apart
    /// by a buffer each way when the popup is wider, else both on the side
    /// the pointer left toward.
    fn exit_columns(&self) -> (f64, f64) {
        let offset = self.cross_offset(self.is_popup_wider);
        if self.is_popup_wider {
            return (self.x + offset, self.x - offset);
        }
        if self.leaves_from_right {
            return (self.x + offset, self.x + offset);
        }
        (self.x - offset, self.x - offset)
    }

    /// The two points across the pointer's exit on a horizontal side.
    fn exit_rows(&self) -> (f64, f64) {
        let offset = self.cross_offset(self.is_popup_taller);
        if self.is_popup_taller {
            return (self.y + offset, self.y - offset);
        }
        if self.leaves_from_bottom {
            return (self.y + offset, self.y + offset);
        }
        (self.y - offset, self.y - offset)
    }

    fn cross_offset(&self, is_popup_larger: bool) -> f64 {
        if is_popup_larger {
            return POLYGON_BUFFER / 2.0;
        }
        POLYGON_BUFFER * 4.0
    }

    /// The popup's far corners on a vertical side: `near` is the edge next
    /// to the trigger, `far` the other.
    fn edge_rows(&self, near: f64, far: f64) -> (f64, f64) {
        if self.leaves_from_right {
            if self.is_popup_wider {
                return (near, near);
            }
            return (near, far);
        }
        if self.is_popup_wider {
            return (near, near);
        }
        (far, near)
    }

    /// The popup's corners on a horizontal side.
    fn edge_columns(&self, near: f64, far: f64) -> (f64, f64) {
        if self.leaves_from_bottom {
            if self.is_popup_taller {
                return (near, near);
            }
            return (near, far);
        }
        if self.is_popup_taller {
            return (near, near);
        }
        (far, near)
    }

    fn corners_above(&self) -> [(f64, f64); 4] {
        let (first_x, second_x) = self.exit_columns();
        let exit_y = self.y + POLYGON_BUFFER + 1.0;
        let near = self.popup.bottom() - POLYGON_BUFFER;
        let (left_y, right_y) = self.edge_rows(near, self.popup.y);
        [
            (first_x, exit_y),
            (second_x, exit_y),
            (self.popup.x, left_y),
            (self.popup.right(), right_y),
        ]
    }

    fn corners_below(&self) -> [(f64, f64); 4] {
        let (first_x, second_x) = self.exit_columns();
        let exit_y = self.y - POLYGON_BUFFER;
        let near = self.popup.y + POLYGON_BUFFER;
        let (left_y, right_y) = self.edge_rows(near, self.popup.bottom());
        [
            (first_x, exit_y),
            (second_x, exit_y),
            (self.popup.x, left_y),
            (self.popup.right(), right_y),
        ]
    }

    fn corners_left(&self) -> [(f64, f64); 4] {
        let (first_y, second_y) = self.exit_rows();
        let exit_x = self.x + POLYGON_BUFFER + 1.0;
        let near = self.popup.right() - POLYGON_BUFFER;
        let (top_x, bottom_x) = self.edge_columns(near, self.popup.x);
        [
            (top_x, self.popup.y),
            (bottom_x, self.popup.bottom()),
            (exit_x, first_y),
            (exit_x, second_y),
        ]
    }

    fn corners_right(&self) -> [(f64, f64); 4] {
        let (first_y, second_y) = self.exit_rows();
        let exit_x = self.x - POLYGON_BUFFER;
        let near = self.popup.x + POLYGON_BUFFER;
        let (top_x, bottom_x) = self.edge_columns(near, self.popup.right());
        [
            (exit_x, first_y),
            (exit_x, second_y),
            (top_x, self.popup.y),
            (bottom_x, self.popup.bottom()),
        ]
    }
}

fn is_inside_rect(x: f64, y: f64, rect: Rect) -> bool {
    let is_inside_x = x >= rect.x && x <= rect.right();
    let is_inside_y = y >= rect.y && y <= rect.bottom();
    is_inside_x && is_inside_y
}

fn is_inside_axis_aligned_rect(x: f64, y: f64, first: (f64, f64), second: (f64, f64)) -> bool {
    let min_x = first.0.min(second.0);
    let max_x = first.0.max(second.0);
    let min_y = first.1.min(second.1);
    let max_y = first.1.max(second.1);
    let is_inside_x = x >= min_x && x <= max_x;
    let is_inside_y = y >= min_y && y <= max_y;
    is_inside_x && is_inside_y
}

/// The edge from `start` to `end` crosses the ray from the point toward
/// the left.
fn has_intersecting_edge(x: f64, y: f64, start: (f64, f64), end: (f64, f64)) -> bool {
    let (start_x, start_y) = start;
    let (end_x, end_y) = end;
    let starts_below = start_y >= y;
    let ends_below = end_y >= y;
    if starts_below == ends_below {
        return false;
    }
    let crossing_x = (end_x - start_x) * (y - start_y) / (end_y - start_y) + start_x;
    x <= crossing_x
}

/// Even-odd test of the point against the four corners in order.
fn is_point_in_quadrilateral(x: f64, y: f64, corners: [(f64, f64); 4]) -> bool {
    let mut is_inside = false;
    for index in 0..corners.len() {
        let start = corners[index];
        let next = (index + 1) % corners.len();
        let end = corners[next];
        let crosses = has_intersecting_edge(x, y, start, end);
        if crosses {
            is_inside = !is_inside;
        }
    }
    is_inside
}
