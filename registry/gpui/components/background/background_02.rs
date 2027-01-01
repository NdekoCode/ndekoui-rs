use gpui::{PathBuilder, Point, Size, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};

use super::parts::demo_band::DemoBand;
use super::parts::hue::use_hue_cycle;
use super::parts::math::{clamp, smoothstep};
use crate::components::ui::button::Button;

const DEFAULT_PITCH: f64 = 20.0;

const MIN_PITCH: f64 = 10.0;

const MAX_HEIGHT_SHARE: f64 = 0.5;

const REST_HEIGHT_SHARE: f64 = 0.1;

const POINTER_REACH_PX: f64 = 120.0;

const STIFFNESS: f64 = 150.0;

const SETTLED_PX: f64 = 0.02;

const WAVE_SPEED_PX: f64 = 240.0;

const WAVE_WIDTH_PX: f64 = 72.0;

const WAVE_REACH: f64 = 3.0;

const WAVE_MARGIN_PX: f64 = WAVE_WIDTH_PX * WAVE_REACH;

const WAVE_SHARE: f64 = 0.55;

const WAVE_PAUSE_MS: f64 = 2200.0;

const WAVE_ACROSS: f64 = 0.94;

const WAVE_DOWN: f64 = 0.34;

const LEFT_ALPHA: f32 = 0.1;

const RIGHT_ALPHA: f32 = 0.17;

const TOP_ALPHA: f32 = 0.06;

const TOP_HUE_ALPHA: f64 = 0.55;

const MIN_LIFT: f64 = 0.02;

const STILL_ACROSS: f64 = 0.7;

const STILL_DOWN: f64 = 0.42;

/// The corners of a face, one after the other.
type Face = [(f64, f64); 4];

struct Cube {
    x: f64,
    y: f64,
    /// How far it is on the way of the wave.
    along: f64,
    rise: f64,
    speed: f64,
}

struct CubeField {
    pitch: f64,
    half: f64,
    half_width: f64,
    half_depth: f64,
    rest_height: f64,
    max_rise: f64,
    is_still: bool,
    cubes: Vec<Cube>,
    pointer: Option<Point<f64>>,
    wave_front: Option<f64>,
    wave_end: f64,
    next_wave_at: f64,
}

impl CubeField {
    fn new(size: f64) -> Self {
        let pitch = size.max(MIN_PITCH);
        let half = pitch / 2.0;
        let half_width = half - 1.0;
        let max_height = pitch * MAX_HEIGHT_SHARE;
        let rest_height = pitch * REST_HEIGHT_SHARE;
        Self {
            pitch,
            half,
            half_width,
            half_depth: half_width / 2.0,
            rest_height,
            max_rise: max_height - rest_height,
            is_still: false,
            cubes: Vec::new(),
            pointer: None,
            wave_front: None,
            wave_end: 0.0,
            next_wave_at: 0.0,
        }
    }

    fn bump_of(&self, cube: &Cube, pointer: Point<f64>) -> f64 {
        let offset_x = cube.x - pointer.x;
        let offset_y = cube.y - pointer.y;
        let distance = offset_x.hypot(offset_y);
        let nearness = smoothstep(POINTER_REACH_PX, 0.0, distance);
        nearness * self.max_rise
    }

    fn wave_of(&self, cube: &Cube, front: f64) -> f64 {
        let behind = cube.along - front;
        let reach = behind / WAVE_WIDTH_PX;
        let is_out_of_reach = reach.abs() > WAVE_REACH;
        if is_out_of_reach {
            return 0.0;
        }
        let ridge = (-reach * reach).exp();
        ridge * WAVE_SHARE * self.max_rise
    }

    fn goal_of(&self, cube: &Cube) -> f64 {
        let bump = self
            .pointer
            .map_or(0.0, |pointer| self.bump_of(cube, pointer));
        let wave = self
            .wave_front
            .map_or(0.0, |front| self.wave_of(cube, front));
        let goal = bump + wave;
        goal.min(self.max_rise)
    }

    fn advance_wave(&mut self, seconds: f64, now: f64) {
        let Some(front) = self.wave_front else {
            let is_due = now >= self.next_wave_at;
            if is_due {
                self.wave_front = Some(-WAVE_MARGIN_PX);
            }
            return;
        };
        let front = front + WAVE_SPEED_PX * seconds;
        self.wave_front = Some(front);
        let has_crossed = front > self.wave_end;
        if has_crossed {
            self.wave_front = None;
            self.next_wave_at = now + WAVE_PAUSE_MS;
        }
    }

    /// Whether the cube still moves.
    fn move_cube(cube: &mut Cube, goal: f64, max_rise: f64, seconds: f64) -> bool {
        let gap = goal - cube.rise;
        let damping = 2.0 * STIFFNESS.sqrt();
        let push = gap * STIFFNESS - cube.speed * damping;
        let speed = cube.speed + push * seconds;
        let is_close = gap.abs() < SETTLED_PX;
        let is_slow = speed.abs() < SETTLED_PX;
        if is_close && is_slow {
            cube.rise = goal;
            cube.speed = 0.0;
            return false;
        }
        let moved = cube.rise + speed * seconds;
        cube.rise = clamp(moved, 0.0, max_rise);
        cube.speed = speed;
        true
    }

    fn top_of(&self, cube: &Cube) -> f64 {
        cube.y - self.rest_height - cube.rise
    }

    fn left_face(&self, cube: &Cube) -> Face {
        let top = self.top_of(cube);
        let left = cube.x - self.half_width;
        [
            (left, top),
            (cube.x, top + self.half_depth),
            (cube.x, cube.y + self.half_depth),
            (left, cube.y),
        ]
    }

    fn right_face(&self, cube: &Cube) -> Face {
        let top = self.top_of(cube);
        let right = cube.x + self.half_width;
        [
            (cube.x, top + self.half_depth),
            (right, top),
            (right, cube.y),
            (cube.x, cube.y + self.half_depth),
        ]
    }

    fn top_face(&self, cube: &Cube) -> Face {
        let top = self.top_of(cube);
        [
            (cube.x, top - self.half_depth),
            (cube.x + self.half_width, top),
            (cube.x, top + self.half_depth),
            (cube.x - self.half_width, top),
        ]
    }

    fn paint_faces(&self, pen: &mut Pen<'_>, face_of: fn(&Self, &Cube) -> Face, alpha: f32) {
        let mut faces = PathBuilder::fill();
        for cube in &self.cubes {
            add_face(&mut faces, pen, face_of(self, cube));
        }
        pen.path(faces, theme().foreground.opacity(alpha));
    }

    fn tint_top(&self, pen: &mut Pen<'_>, cube: &Cube) {
        let lift = cube.rise / self.max_rise;
        if lift < MIN_LIFT {
            return;
        }
        let alpha = lift * TOP_HUE_ALPHA;
        let mut top = PathBuilder::fill();
        add_face(&mut top, pen, self.top_face(cube));
        pen.path(top, pen.ink.opacity(alpha as f32));
    }
}

fn add_face(path: &mut PathBuilder, pen: &Pen<'_>, face: Face) {
    let corners = face.map(|(x, y)| pen.at(x, y));
    path.add_polygon(&corners, true);
}

impl Scene for CubeField {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        let columns = (room.width / self.pitch).ceil() as usize + 2;
        let rows = (room.height / self.half).ceil() as usize + 3;
        self.cubes.clear();
        for row in 0..rows {
            let first_column = row % 2;
            for column in (first_column..columns).step_by(2) {
                let x = column as f64 * self.pitch;
                let y = row as f64 * self.half;
                self.cubes.push(Cube {
                    x,
                    y,
                    along: x * WAVE_ACROSS + y * WAVE_DOWN,
                    rise: 0.0,
                    speed: 0.0,
                });
            }
        }
        self.is_still = is_still;
        self.pointer = None;
        self.wave_end = room.width * WAVE_ACROSS + room.height * WAVE_DOWN + WAVE_MARGIN_PX;
        if !is_still {
            return;
        }
        let pointer = point(room.width * STILL_ACROSS, room.height * STILL_DOWN);
        let rises: Vec<f64> = self
            .cubes
            .iter()
            .map(|cube| self.bump_of(cube, pointer))
            .collect();
        for (cube, rise) in self.cubes.iter_mut().zip(rises) {
            cube.rise = rise;
        }
    }

    fn step(&mut self, seconds: f64, now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.advance_wave(seconds, now);
        let goals: Vec<f64> = self.cubes.iter().map(|cube| self.goal_of(cube)).collect();
        let max_rise = self.max_rise;
        let mut is_moving = false;
        for (cube, goal) in self.cubes.iter_mut().zip(goals) {
            is_moving |= Self::move_cube(cube, goal, max_rise, seconds);
        }
        let is_waving = self.wave_front.is_some();
        if is_moving || is_waving {
            return Pace::Frame;
        }
        Pace::In(self.next_wave_at - now)
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        self.paint_faces(pen, Self::left_face, LEFT_ALPHA);
        self.paint_faces(pen, Self::right_face, RIGHT_ALPHA);
        self.paint_faces(pen, Self::top_face, TOP_ALPHA);
        for cube in &self.cubes {
            self.tint_top(pen, cube);
        }
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        self.pointer = Some(at);
    }

    fn pointer_left(&mut self) {
        self.pointer = None;
    }
}

pub struct Background02 {
    key: Key,
}

component!(Background02);
ndekoui_gpui::default_new!(Background02);

impl Background02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cycle = use_hue_cycle(window, cx);
        let scene = use_hook(window, cx, || CopyValue::new(CubeField::new(DEFAULT_PITCH)));
        let hue = Look::new().text_color(cycle.hue());
        DemoBand::new()
            .title("A floor of cubes that rises under the pointer")
            .background(Stage::new(scene).is_interactive(true).look(hue))
            .child(
                Button::new()
                    .on_click(move |_| cycle.next_hue())
                    .child("Change hue"),
            )
    }
}
