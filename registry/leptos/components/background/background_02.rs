use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;

use super::parts::demo_band::DemoBand;
use super::parts::frame_loop::{AT_REST, NEXT_FRAME};
use super::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use super::parts::math::{Point, clamp, damping_of, smoothstep, spring_speed_of};
use super::parts::stage::{Scene, SharedScene};
use super::parts::stage_canvas::StageCanvas;
use super::parts::surface::{Inks, Pen, Surface, wipe_surface};
use crate::components::ui::button::Button;

const DEFAULT_PITCH: f64 = 20.0;

const MIN_PITCH: f64 = 10.0;

/// A cube stands half a pitch at most. At that height it reaches the edge
/// of its own cell and no further, so one cube is wiped and drawn again
/// without touching a neighbour.
const MAX_HEIGHT_SHARE: f64 = 0.5;

const REST_HEIGHT_SHARE: f64 = 0.1;

/// How far above its base the cell of a cube starts, as a share of the
/// pitch.
const CELL_ABOVE_SHARE: f64 = 0.75;

const POINTER_REACH_PX: f64 = 120.0;

const STIFFNESS: f64 = 150.0;

const SETTLED_PX: f64 = 0.02;

/// A cube is drawn again once it has moved this far from where it was last
/// drawn.
const REDRAW_PX: f64 = 0.08;

const WAVE_SPEED_PX: f64 = 240.0;

const WAVE_WIDTH_PX: f64 = 72.0;

/// Past this many widths from its crest the wave lifts nothing.
const WAVE_REACH: f64 = 3.0;

const WAVE_MARGIN_PX: f64 = WAVE_WIDTH_PX * WAVE_REACH;

/// The idle wave lifts a cube to this share of what the pointer does.
const WAVE_SHARE: f64 = 0.55;

const WAVE_PAUSE_MS: f64 = 2200.0;

/// The wave crosses the field at twenty degrees from the horizontal.
const WAVE_ACROSS: f64 = 0.94;

const WAVE_DOWN: f64 = 0.34;

const LEFT_ALPHA: f64 = 0.1;

const RIGHT_ALPHA: f64 = 0.17;

const TOP_ALPHA: f64 = 0.06;

/// The hue a top wears at full height. Text sits above the field, so it
/// stays a tint.
const TOP_HUE_ALPHA: f64 = 0.55;

const MIN_LIFT: f64 = 0.02;

/// Where the cubes stand risen in the still picture, across and down the
/// box.
const STILL_AT: Point = Point { x: 0.7, y: 0.42 };

/// The floor of cubes, and where each one stands.
struct Cubes {
    pitch: f64,
    half: f64,
    half_width: f64,
    half_depth: f64,
    rest_height: f64,
    max_rise: f64,
    damping: f64,
    is_still: bool,
    inks: Inks,
    count: usize,
    centre_x: Vec<f64>,
    centre_y: Vec<f64>,
    /// How far along the path of the wave each cube sits.
    along: Vec<f64>,
    rise: Vec<f64>,
    speed: Vec<f64>,
    drawn: Vec<f64>,
    pointer: Point,
    has_pointer: bool,
    is_waving: bool,
    wave_front: f64,
    wave_end: f64,
    next_wave_at: f64,
}

fn cubes_of(size: f64) -> Cubes {
    let pitch = MIN_PITCH.max(size);
    let half = pitch / 2.0;
    let half_width = half - 1.0;
    let half_depth = half_width / 2.0;
    let max_height = pitch * MAX_HEIGHT_SHARE;
    let rest_height = pitch * REST_HEIGHT_SHARE;
    let max_rise = max_height - rest_height;
    Cubes {
        pitch,
        half,
        half_width,
        half_depth,
        rest_height,
        max_rise,
        damping: damping_of(STIFFNESS),
        is_still: false,
        inks: Inks::default(),
        count: 0,
        centre_x: Vec::new(),
        centre_y: Vec::new(),
        along: Vec::new(),
        rise: Vec::new(),
        speed: Vec::new(),
        drawn: Vec::new(),
        pointer: Point { x: 0.0, y: 0.0 },
        has_pointer: false,
        is_waving: false,
        wave_front: 0.0,
        wave_end: 0.0,
        next_wave_at: 0.0,
    }
}

fn bump_of(field: &Cubes, index: usize, pointer: Point) -> f64 {
    let offset_x = field.centre_x[index] - pointer.x;
    let offset_y = field.centre_y[index] - pointer.y;
    let is_far_across = offset_x.abs() > POINTER_REACH_PX;
    let is_far_down = offset_y.abs() > POINTER_REACH_PX;
    if is_far_across || is_far_down {
        return 0.0;
    }
    let distance = offset_x.hypot(offset_y);
    let nearness = smoothstep(POINTER_REACH_PX, 0.0, distance);
    nearness * field.max_rise
}

fn wave_of(field: &Cubes, index: usize) -> f64 {
    let behind = field.along[index] - field.wave_front;
    let reach = behind / WAVE_WIDTH_PX;
    let is_out_of_reach = reach.abs() > WAVE_REACH;
    if is_out_of_reach {
        return 0.0;
    }
    let squared = reach * reach;
    let ridge = (-squared).exp();
    let lift = ridge * WAVE_SHARE;
    lift * field.max_rise
}

fn target_of(field: &Cubes, index: usize) -> f64 {
    let mut target = 0.0;
    if field.has_pointer {
        target += bump_of(field, index, field.pointer);
    }
    if field.is_waving {
        target += wave_of(field, index);
    }
    target.min(field.max_rise)
}

/// The still picture: the cubes stand as if a pointer rested on them.
fn pose_still(field: &mut Cubes, surface: &Surface) {
    let x = surface.width * STILL_AT.x;
    let y = surface.height * STILL_AT.y;
    let pointer = Point { x, y };
    for index in 0..field.count {
        field.rise[index] = bump_of(field, index, pointer);
    }
}

/// Cubes sit on every other crossing of a grid one pitch wide and half a
/// pitch tall, so their cells tile the box: each cube owns a square of one
/// pitch that no other cube enters.
fn lay_cubes(field: &mut Cubes, surface: &Surface, is_still: bool) {
    let pitch = field.pitch;
    let half = field.half;
    let across_cells = surface.width / pitch;
    let whole_across = across_cells.ceil() as usize;
    let columns = whole_across + 2;
    let down_cells = surface.height / half;
    let whole_down = down_cells.ceil() as usize;
    let rows = whole_down + 3;
    let capacity = columns * rows;
    let across = surface.width * WAVE_ACROSS;
    let down = surface.height * WAVE_DOWN;
    field.centre_x = vec![0.0; capacity];
    field.centre_y = vec![0.0; capacity];
    field.along = vec![0.0; capacity];
    field.rise = vec![0.0; capacity];
    field.speed = vec![0.0; capacity];
    field.drawn = vec![0.0; capacity];
    let mut count = 0;
    for row in 0..rows {
        let first_column = row % 2;
        for column in (first_column..columns).step_by(2) {
            let x = column as f64 * pitch;
            let y = row as f64 * half;
            let along_x = x * WAVE_ACROSS;
            let along_y = y * WAVE_DOWN;
            field.centre_x[count] = x;
            field.centre_y[count] = y;
            field.along[count] = along_x + along_y;
            count += 1;
        }
    }
    field.count = count;
    field.is_still = is_still;
    field.has_pointer = false;
    let wave_span = across + down;
    field.wave_end = wave_span + WAVE_MARGIN_PX;
    if is_still {
        pose_still(field, surface);
    }
}

fn height_of(field: &Cubes, index: usize) -> f64 {
    field.rest_height + field.rise[index]
}

fn trace_left(pen: &Pen, field: &Cubes, index: usize) {
    let x = field.centre_x[index];
    let base = field.centre_y[index];
    let height = height_of(field, index);
    let top = base - height;
    let left = x - field.half_width;
    let top_front = top + field.half_depth;
    let base_front = base + field.half_depth;
    pen.move_to(left, top);
    pen.line_to(x, top_front);
    pen.line_to(x, base_front);
    pen.line_to(left, base);
    pen.close_path();
}

fn trace_right(pen: &Pen, field: &Cubes, index: usize) {
    let x = field.centre_x[index];
    let base = field.centre_y[index];
    let height = height_of(field, index);
    let top = base - height;
    let right = x + field.half_width;
    let top_front = top + field.half_depth;
    let base_front = base + field.half_depth;
    pen.move_to(x, top_front);
    pen.line_to(right, top);
    pen.line_to(right, base);
    pen.line_to(x, base_front);
    pen.close_path();
}

fn trace_top(pen: &Pen, field: &Cubes, index: usize) {
    let x = field.centre_x[index];
    let height = height_of(field, index);
    let top = field.centre_y[index] - height;
    let back = top - field.half_depth;
    let front = top + field.half_depth;
    let left = x - field.half_width;
    let right = x + field.half_width;
    pen.move_to(x, back);
    pen.line_to(right, top);
    pen.line_to(x, front);
    pen.line_to(left, top);
    pen.close_path();
}

type FaceTracer = fn(&Pen, &Cubes, usize);

/// The top takes the hue as the cube rises: the neutral says floor, the
/// hue says lifted.
fn tint_top(pen: &Pen, field: &Cubes, index: usize) {
    let lift = field.rise[index] / field.max_rise;
    if lift < MIN_LIFT {
        return;
    }
    pen.set_fill(&field.inks.hue);
    pen.set_alpha(lift * TOP_HUE_ALPHA);
    pen.begin_path();
    trace_top(pen, field, index);
    pen.fill();
}

fn fill_face(pen: &Pen, field: &Cubes, index: usize, alpha: f64, trace: FaceTracer) {
    pen.set_alpha(alpha);
    pen.begin_path();
    trace(pen, field, index);
    pen.fill();
}

/// One cube, in its own cell: the cell is wiped, then the three faces are
/// drawn where it now stands.
fn paint_cube(pen: &Pen, field: &mut Cubes, index: usize) {
    let cell_left = field.centre_x[index] - field.half;
    let cell_above = field.pitch * CELL_ABOVE_SHARE;
    let cell_top = field.centre_y[index] - cell_above;
    pen.set_alpha(1.0);
    pen.clear_rect(cell_left, cell_top, field.pitch, field.pitch);
    pen.set_fill(&field.inks.line);
    fill_face(pen, field, index, LEFT_ALPHA, trace_left);
    fill_face(pen, field, index, RIGHT_ALPHA, trace_right);
    fill_face(pen, field, index, TOP_ALPHA, trace_top);
    tint_top(pen, field, index);
    field.drawn[index] = field.rise[index];
}

/// The same face of every cube in one fill: cubes never overlap, so one
/// path holds them all.
fn fill_faces(pen: &Pen, field: &Cubes, alpha: f64, trace: FaceTracer) {
    pen.set_alpha(alpha);
    pen.begin_path();
    for index in 0..field.count {
        trace(pen, field, index);
    }
    pen.fill();
}

fn draw_cubes(field: &mut Cubes, surface: &Surface) {
    let pen = &surface.pen;
    wipe_surface(surface);
    pen.set_fill(&field.inks.line);
    fill_faces(pen, field, LEFT_ALPHA, trace_left);
    fill_faces(pen, field, RIGHT_ALPHA, trace_right);
    fill_faces(pen, field, TOP_ALPHA, trace_top);
    for index in 0..field.count {
        tint_top(pen, field, index);
    }
    field.drawn.clone_from(&field.rise);
}

/// A wave crosses the field, then the field rests for a while before the
/// next one.
fn advance_wave(field: &mut Cubes, seconds: f64, now: f64) {
    if !field.is_waving {
        let is_due = now >= field.next_wave_at;
        if is_due {
            field.is_waving = true;
            field.wave_front = -WAVE_MARGIN_PX;
        }
        return;
    }
    field.wave_front += WAVE_SPEED_PX * seconds;
    let has_crossed = field.wave_front > field.wave_end;
    if has_crossed {
        field.is_waving = false;
        field.next_wave_at = now + WAVE_PAUSE_MS;
    }
}

/// Moves one cube towards its target on a spring that does not bounce. It
/// answers whether it still moves.
fn move_cube(field: &mut Cubes, index: usize, seconds: f64) -> bool {
    let target = target_of(field, index);
    let gap = target - field.rise[index];
    let speed = spring_speed_of(gap, field.speed[index], STIFFNESS, field.damping, seconds);
    let is_close = gap.abs() < SETTLED_PX;
    let is_slow = speed.abs() < SETTLED_PX;
    if is_close && is_slow {
        field.rise[index] = target;
        field.speed[index] = 0.0;
        return false;
    }
    let travel = speed * seconds;
    let moved = field.rise[index] + travel;
    field.rise[index] = clamp(moved, 0.0, field.max_rise);
    field.speed[index] = speed;
    true
}

/// Only the cubes that moved are drawn again. With nothing moving, the loop
/// sleeps until the next wave is due.
fn step_cubes(field: &mut Cubes, surface: &Surface, seconds: f64, now: f64) -> f64 {
    if field.is_still {
        return AT_REST;
    }
    advance_wave(field, seconds, now);
    let mut is_moving = false;
    for index in 0..field.count {
        let still_moves = move_cube(field, index, seconds);
        let change = field.rise[index] - field.drawn[index];
        let is_stale = change.abs() > REDRAW_PX;
        if is_stale {
            paint_cube(&surface.pen, field, index);
        }
        is_moving = is_moving || still_moves;
    }
    if is_moving || field.is_waving {
        return NEXT_FRAME;
    }
    let until_wave = field.next_wave_at - now;
    NEXT_FRAME.max(until_wave)
}

impl Scene for Cubes {
    fn ink(&mut self, inks: &Inks) {
        self.inks = inks.clone();
    }

    fn fit(&mut self, surface: &Surface, is_still: bool) {
        lay_cubes(self, surface, is_still);
    }

    fn draw(&mut self, surface: &Surface) {
        draw_cubes(self, surface);
    }

    fn step(&mut self, surface: &Surface, seconds: f64, now: f64) -> f64 {
        step_cubes(self, surface, seconds, now)
    }

    fn pointer_moved(&mut self, x: f64, y: f64) {
        self.pointer.x = x;
        self.pointer.y = y;
        self.has_pointer = true;
    }

    fn pointer_left(&mut self) {
        self.has_pointer = false;
    }
}

/// A floor of cubes that rises under the pointer, with a button that steps
/// the hue.
#[component]
pub fn Background02() -> impl IntoView {
    let cycle = use_hue_cycle();
    let hue = Signal::derive(move || cycle.hue().to_string());
    view! {
        <DemoBand
            title="A floor of cubes that rises under the pointer"
            background=move || view! { <CubeField hue=hue /> }
        >
            <Button on_click=move |_| cycle.next_hue()>"Change hue"</Button>
        </DemoBand>
    }
}

/// A floor of small isometric cubes on one canvas. They rise under the
/// pointer, each on its own spring, and a slow wave crosses them while
/// nobody touches them. Only the cubes that move are drawn again, and
/// nothing is drawn while they rest. It fills its parent, which must be
/// positioned. Under reduced motion the cubes stand still.
#[component]
fn CubeField(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. A
    /// cube takes it as it rises.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// The distance between two cubes, in pixels.
    #[prop(default = DEFAULT_PITCH)]
    size: f64,
    /// Cubes rise under the pointer. Without it, only the idle wave crosses
    /// the field.
    #[prop(default = true)]
    interactive: bool,
) -> impl IntoView {
    let cubes = cubes_of(size);
    let scene: SharedScene = Rc::new(RefCell::new(cubes));
    view! { <StageCanvas scene=scene hue=hue is_interactive=interactive class=class /> }
}
