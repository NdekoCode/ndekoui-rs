use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

use gpui::{PathBuilder, Point, Size, linear_color_stop, linear_gradient, point};
use ndekoui_gpui::motion::MeasuredSize;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};

use super::parts::demo_band::DemoBand;
use super::parts::hue::{default_hue, hue_look};
use super::parts::math::towards;
use super::parts::seeded::{Seeded, seed_of};
use super::parts::use_cells::{Cells, cells_of};
use crate::components::ui::button::Button;

const DEFAULT_CELL: f64 = 32.0;

const MIN_CELL: f64 = 16.0;

const CORNER_SHARE: f64 = 0.25;

const MIN_RUN: f64 = 3.0;

const RUN_SPREAD: f64 = 5.0;

const MAX_JOG: f64 = 2.0;

const LANE_GAP: f64 = 2.0;

const REVERSED_SHARE: f64 = 0.4;

const HALF_PIXEL: f64 = 0.5;

const QUARTER_TURN_DEGREES: f64 = 90.0;

const HALF_TURN_DEGREES: f64 = 180.0;

const ARC_INSET: f64 = 1.0 - FRAC_1_SQRT_2;

const SPEED_PX: f64 = 90.0;

const PULSE_GAP_PX: f64 = 520.0;

const PULSE_LENGTH: f64 = 16.0;

const PULSE_THICKNESS: f64 = 2.0;

const PULSE_ALPHA: f32 = 0.9;

const APPEAR_S: f64 = 0.5;

const APPEAR_CURVE: Curve = Curve::Bezier(0.0, 0.0, 0.58, 1.0);

/// A place on a route, how far it is from the start, and where the route heads there.
#[derive(Clone, Copy)]
struct Mark {
    place: Point<f64>,
    angle: f64,
    length: f64,
}

struct Bend {
    enter: Point<f64>,
    exit: Point<f64>,
    is_clockwise: bool,
}

struct Route {
    first: Point<f64>,
    bends: Vec<Bend>,
    last: Point<f64>,
    radius: f64,
    marks: Vec<Mark>,
    length: f64,
    is_reversed: bool,
    phase: f64,
}

struct Trace {
    bends: Vec<Bend>,
    marks: Vec<Mark>,
    length: f64,
    at: Point<f64>,
    heading: Point<f64>,
}

fn sign_of(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value.signum()
}

fn heading_of(from: Point<f64>, to: Point<f64>) -> Point<f64> {
    point(sign_of(to.x - from.x), sign_of(to.y - from.y))
}

fn angle_of(heading: Point<f64>) -> f64 {
    heading.y * QUARTER_TURN_DEGREES
}

fn step_from(place: Point<f64>, heading: Point<f64>, distance: f64) -> Point<f64> {
    let across = heading.x * distance;
    let down = heading.y * distance;
    point(place.x + across, place.y + down)
}

fn distance_between(from: Point<f64>, to: Point<f64>) -> f64 {
    let across = to.x - from.x;
    let down = to.y - from.y;
    across.hypot(down)
}

impl Trace {
    fn advance(&mut self, place: Point<f64>, angle: f64, travelled: f64) {
        self.length += travelled;
        self.at = place;
        self.marks.push(Mark {
            place,
            angle,
            length: self.length,
        });
    }

    fn turn(&mut self, corner: Point<f64>, next: Point<f64>, radius: f64) {
        let heading = self.heading;
        let leaving = heading_of(corner, next);
        let inset = radius * ARC_INSET;
        let half_arc = radius * FRAC_PI_4;
        let enter = step_from(corner, heading, -radius);
        let exit = step_from(corner, leaving, radius);
        let pulled_back = step_from(corner, heading, -inset);
        let middle = step_from(pulled_back, leaving, inset);
        let angle_in = angle_of(heading);
        let angle_out = angle_of(leaving);
        let angle_middle = (angle_in + angle_out) / 2.0;
        let straight = distance_between(self.at, enter);
        let forward = heading.x * leaving.y;
        let sideways = heading.y * leaving.x;
        self.advance(enter, angle_in, straight);
        self.advance(middle, angle_middle, half_arc);
        self.advance(exit, angle_out, half_arc);
        self.bends.push(Bend {
            enter,
            exit,
            is_clockwise: forward > sideways,
        });
        self.heading = leaving;
    }
}

fn traced_of(places: &[Point<f64>], radius: f64) -> Option<Trace> {
    let first = *places.first()?;
    let second = *places.get(1)?;
    let last = *places.last()?;
    let heading = heading_of(first, second);
    let mut trace = Trace {
        bends: Vec::new(),
        marks: Vec::new(),
        length: 0.0,
        at: first,
        heading,
    };
    trace.advance(first, angle_of(heading), 0.0);
    for pair in places.windows(2).skip(1) {
        trace.turn(pair[0], pair[1], radius);
    }
    let last_leg = distance_between(trace.at, last);
    let last_angle = angle_of(trace.heading);
    trace.advance(last, last_angle, last_leg);
    Some(trace)
}

/// The row to go to, or the same row when there is no room.
fn jog_of(row: f64, reach: f64, is_up: bool, rows: f64) -> f64 {
    let lowest = (rows - 1.0).max(1.0);
    let up = (row - reach).max(1.0);
    let down = (row + reach).min(lowest);
    let can_go_up = up != row;
    let can_go_down = down != row;
    let goes_up = is_up && can_go_up;
    if goes_up {
        return up;
    }
    if can_go_down {
        return down;
    }
    up
}

fn corners_of(random: &mut Seeded, first_row: f64, cells: Cells) -> Vec<Point<f64>> {
    let last_column = cells.columns + 1.0;
    let mut corners = vec![point(-1.0, first_row)];
    let mut column = -1.0;
    let mut row = first_row;
    while column < last_column {
        let run_roll = random.next() * RUN_SPREAD;
        let jog_roll = random.next() * MAX_JOG;
        let is_up = random.next() < 0.5;
        let reach = 1.0 + jog_roll.floor();
        column += MIN_RUN + run_roll.floor();
        let target = jog_of(row, reach, is_up, cells.rows);
        let has_room_left = column < last_column;
        let is_turning = target != row && has_room_left;
        if is_turning {
            corners.push(point(column, row));
            corners.push(point(column, target));
            row = target;
        }
    }
    corners.push(point(column, row));
    corners
}

fn route_of(seed: u32, lane: u32, cells: Cells, cell: f64) -> Option<Route> {
    let mut random = Seeded::new(seed_of(seed, lane));
    let is_reversed = random.next() < REVERSED_SHARE;
    let phase = random.next();
    let first_row = 1.0 + f64::from(lane) * LANE_GAP;
    let radius = cell * CORNER_SHARE;
    let places: Vec<Point<f64>> = corners_of(&mut random, first_row, cells)
        .into_iter()
        .map(|corner| point(corner.x * cell + HALF_PIXEL, corner.y * cell + HALF_PIXEL))
        .collect();
    let trace = traced_of(&places, radius)?;
    Some(Route {
        first: *places.first()?,
        bends: trace.bends,
        last: *places.last()?,
        radius,
        marks: trace.marks,
        length: trace.length,
        is_reversed,
        phase,
    })
}

fn routes_of(seed: u32, cells: Cells, cell: f64) -> Vec<Route> {
    let usable = (cells.rows - 1.0).max(1.0);
    let fitting = (usable / LANE_GAP).floor();
    let lanes = fitting.max(1.0) as u32;
    (0..lanes)
        .filter_map(|lane| route_of(seed, lane, cells, cell))
        .collect()
}

impl Route {
    fn add_to(&self, path: &mut PathBuilder, pen: &Pen<'_>) {
        let radius = px(self.radius as f32);
        path.move_to(pen.at(self.first.x, self.first.y));
        for bend in &self.bends {
            let exit = pen.at(bend.exit.x, bend.exit.y);
            path.line_to(pen.at(bend.enter.x, bend.enter.y));
            path.arc_to(
                point(radius, radius),
                px(0.0),
                false,
                bend.is_clockwise,
                exit,
            );
        }
        path.line_to(pen.at(self.last.x, self.last.y));
    }

    fn pulse_count(&self) -> usize {
        let wanted = (self.length / PULSE_GAP_PX).round();
        wanted.max(1.0) as usize
    }

    /// How far each pulse is on the route, in shares of it.
    fn pulses_at(&self, elapsed_s: f64) -> impl Iterator<Item = f64> + '_ {
        let count = self.pulse_count();
        let travelled = elapsed_s * SPEED_PX / self.length;
        (0..count).map(move |index| {
            let spread = index as f64 / count as f64;
            let place = (self.phase + spread + travelled).fract();
            if self.is_reversed {
                return 1.0 - place;
            }
            place
        })
    }

    fn mark_at(&self, share: f64) -> Mark {
        let length = share * self.length;
        for pair in self.marks.windows(2) {
            let (before, after) = (pair[0], pair[1]);
            let is_inside = after.length > length;
            if is_inside {
                let along = (length - before.length) / (after.length - before.length);
                let x = towards(before.place.x, after.place.x, along);
                let y = towards(before.place.y, after.place.y, along);
                return Mark {
                    place: point(x, y),
                    angle: towards(before.angle, after.angle, along),
                    length,
                };
            }
        }
        self.marks[self.marks.len() - 1]
    }
}

/// A short stroke of light, bright at its head.
fn paint_pulse(pen: &mut Pen<'_>, mark: Mark, is_reversed: bool, strength: f32) {
    let (down, across) = mark.angle.to_radians().sin_cos();
    let reach = (PULSE_LENGTH - PULSE_THICKNESS) / 2.0;
    let tail = pen.at(mark.place.x - across * reach, mark.place.y - down * reach);
    let head = pen.at(mark.place.x + across * reach, mark.place.y + down * reach);
    let mut path = PathBuilder::stroke(px(PULSE_THICKNESS as f32));
    path.move_to(tail);
    path.line_to(head);
    let bright = pen.ink.opacity(PULSE_ALPHA * strength);
    let clear = pen.ink.opacity(0.0);
    let mut angle = QUARTER_TURN_DEGREES + mark.angle;
    if is_reversed {
        angle += HALF_TURN_DEGREES;
    }
    let light = linear_gradient(
        angle as f32,
        linear_color_stop(clear, 0.0),
        linear_color_stop(bright, 1.0),
    );
    pen.path(path, light);
}

struct SignalLines {
    cell: f64,
    seed: u32,
    cells: Cells,
    routes: Vec<Route>,
    is_still: bool,
    elapsed_s: f64,
}

impl SignalLines {
    fn new(size: f64, seed: u32) -> Self {
        Self {
            cell: size.max(MIN_CELL),
            seed,
            cells: Cells::default(),
            routes: Vec::new(),
            is_still: false,
            elapsed_s: 0.0,
        }
    }

    fn set_seed(&mut self, seed: u32) {
        if self.seed == seed {
            return;
        }
        self.seed = seed;
        self.elapsed_s = 0.0;
        self.routes = routes_of(seed, self.cells, self.cell);
    }

    fn strength(&self) -> f32 {
        if self.is_still {
            return 1.0;
        }
        let progress = (self.elapsed_s / APPEAR_S).min(1.0);
        APPEAR_CURVE.ease(progress as f32)
    }
}

impl Scene for SignalLines {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.is_still = is_still;
        if is_still {
            self.elapsed_s = 0.0;
        }
        let measured = MeasuredSize {
            width: room.width,
            height: room.height,
        };
        let cells = cells_of(Some(measured), self.cell);
        if cells != self.cells {
            self.cells = cells;
            self.routes = routes_of(self.seed, cells, self.cell);
        }
    }

    fn step(&mut self, seconds: f64, _now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.elapsed_s += seconds;
        Pace::Smooth
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let strength = self.strength();
        let mut lines = PathBuilder::stroke(px(1.0));
        for route in &self.routes {
            route.add_to(&mut lines, pen);
        }
        pen.path(lines, theme().border.opacity(strength));
        for route in &self.routes {
            for share in route.pulses_at(self.elapsed_s) {
                let mark = route.mark_at(share);
                paint_pulse(pen, mark, route.is_reversed, strength);
            }
        }
    }
}

pub struct Background10 {
    key: Key,
}

component!(Background10);
ndekoui_gpui::default_new!(Background10);

impl Background10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let seed = use_signal(window, cx, || 1_u32);
        let current = seed.get();
        let scene = use_hook(window, cx, || {
            CopyValue::new(SignalLines::new(DEFAULT_CELL, current))
        });
        scene.with_mut(|scene| scene.set_seed(current));
        DemoBand::new()
            .title("Signals that travel along quiet routes")
            .background(Stage::new(scene).look(hue_look(default_hue())))
            .child(
                Button::new()
                    .on_click(move |_| seed.with_mut(|seed| *seed += 1))
                    .child("Draw new routes"),
            )
    }
}
