use gpui::{PathBuilder, Size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};

use super::parts::demo_band::DemoBand;
use super::parts::hue::{hue_look, use_hue_cycle};
use super::parts::math::clamp;
use crate::components::ui::button::Button;

const DEFAULT_CELL: f64 = 44.0;

const MIN_CELL: f64 = 16.0;

const DEFAULT_DURATION_S: f64 = 9.0;

const MAJOR_EVERY: f64 = 4.0;

const MAJOR_ALPHA: f32 = 0.55;

/// How far the eye is from the front edge of the floor.
const EYE_PX: f64 = 240.0;

const EYE_ACROSS: f64 = 0.5;

const EYE_DOWN: f64 = 0.38;

/// How far the floor goes.
const FLOOR_PX: f64 = 460.0;

/// The part of the floor beyond each side of the room, in shares of the room.
const FLOOR_OVERHANG: f64 = 0.75;

const LINE_PX: f64 = 1.0;

/// The floor is whole up to the first share of its depth, and gone at the second.
const FADE_FROM: f64 = 0.12;

const FADE_TO: f64 = 0.92;

/// The lines that run away are painted by lengths, each a little weaker than the one before.
const LENGTHS: usize = 14;

struct PerspectiveGrid {
    cell: f64,
    duration_s: f64,
    room: Size<f64>,
    is_still: bool,
    travelled: f64,
}

fn strength_at(depth: f64) -> f64 {
    let share = depth / FLOOR_PX;
    let left = (FADE_TO - share) / (FADE_TO - FADE_FROM);
    clamp(left, 0.0, 1.0)
}

fn shrink_at(depth: f64) -> f64 {
    EYE_PX / (EYE_PX + depth)
}

impl PerspectiveGrid {
    fn new(size: f64, duration_s: f64) -> Self {
        Self {
            cell: size.max(MIN_CELL),
            duration_s,
            room: Size::default(),
            is_still: false,
            travelled: 0.0,
        }
    }

    fn floor_left(&self) -> f64 {
        -self.room.width * FLOOR_OVERHANG
    }

    fn floor_right(&self) -> f64 {
        self.room.width * (1.0 + FLOOR_OVERHANG)
    }

    /// Where a place of the floor is seen.
    fn seen(&self, x: f64, depth: f64) -> (f64, f64) {
        let eye_x = self.room.width * EYE_ACROSS;
        let eye_y = self.room.height * EYE_DOWN;
        let shrink = shrink_at(depth);
        let seen_x = eye_x + (x - eye_x) * shrink;
        let seen_y = eye_y + (self.room.height - eye_y) * shrink;
        (seen_x, seen_y)
    }

    fn add_patch(
        &self,
        path: &mut PathBuilder,
        pen: &Pen<'_>,
        across: (f64, f64),
        depth: (f64, f64),
    ) {
        let (left, right) = across;
        let (near, far) = depth;
        let corners = [(left, near), (right, near), (right, far), (left, far)];
        let corners = corners.map(|(x, depth)| {
            let (x, y) = self.seen(x, depth);
            pen.at(x, y)
        });
        path.add_polygon(&corners, true);
    }

    fn paint_running_lines(&self, pen: &mut Pen<'_>, tile: f64, color: Hsla) {
        let end = FLOOR_PX * FADE_TO;
        let length = end / LENGTHS as f64;
        let floor = self.floor_right() - self.floor_left();
        let count = (floor / tile).ceil() as usize;
        for index in 0..LENGTHS {
            let near = index as f64 * length;
            let far = near + length;
            let strength = strength_at((near + far) / 2.0);
            let mut path = PathBuilder::fill();
            for line in 0..count {
                let left = self.floor_left() + line as f64 * tile;
                let across = (left, left + LINE_PX);
                self.add_patch(&mut path, pen, across, (near, far));
            }
            pen.path(path, color.opacity(strength as f32));
        }
    }

    fn paint_crossing_lines(&self, pen: &mut Pen<'_>, tile: f64, color: Hsla) {
        let across = (self.floor_left(), self.floor_right());
        let count = (FLOOR_PX / tile).ceil() as usize + 1;
        let first = self.travelled % tile;
        for line in 1..=count {
            let far = line as f64 * tile - first;
            let near = far - LINE_PX;
            let is_past_the_front = near < 0.0;
            let strength = strength_at(far);
            if is_past_the_front || strength == 0.0 {
                continue;
            }
            let mut path = PathBuilder::fill();
            self.add_patch(&mut path, pen, across, (near, far));
            pen.path(path, color.opacity(strength as f32));
        }
    }

    fn paint_lines(&self, pen: &mut Pen<'_>, tile: f64, color: Hsla) {
        self.paint_running_lines(pen, tile, color);
        self.paint_crossing_lines(pen, tile, color);
    }
}

impl Scene for PerspectiveGrid {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        if is_still {
            self.travelled = 0.0;
        }
    }

    fn step(&mut self, seconds: f64, _now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        let major = self.cell * MAJOR_EVERY;
        let speed = major / self.duration_s;
        self.travelled = (self.travelled + speed * seconds) % major;
        Pace::Smooth
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let major = self.cell * MAJOR_EVERY;
        self.paint_lines(pen, self.cell, theme().border);
        self.paint_lines(pen, major, pen.ink.opacity(MAJOR_ALPHA));
    }
}

pub struct Background09 {
    key: Key,
}

component!(Background09);
ndekoui_gpui::default_new!(Background09);

impl Background09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cycle = use_hue_cycle(window, cx);
        let scene = use_hook(window, cx, || {
            CopyValue::new(PerspectiveGrid::new(DEFAULT_CELL, DEFAULT_DURATION_S))
        });
        DemoBand::new()
            .title("A floor that runs to the horizon")
            .background(Stage::new(scene).look(hue_look(cycle.hue())))
            .child(
                Button::new()
                    .on_click(move |_| cycle.next_hue())
                    .child("Change hue"),
            )
    }
}
