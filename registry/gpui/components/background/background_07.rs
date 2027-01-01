use gpui::{PathBuilder, Point, Size, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Glide, Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::demo_band::DemoBand;
use super::parts::hue::{default_hue, hue_look};
use super::parts::math::towards;
use super::parts::seeded::Seeded;
use crate::components::ui::button::Button;
use crate::components::ui::chat_motion::Swap;

const DEFAULT_CELL: f64 = 40.0;

const MIN_CELL: f64 = 8.0;

const LIT_ALPHA: f64 = 0.16;

const LEAN_MS: f64 = 500.0;

/// The cells that are lit first, in shares of the room.
const RESTS: [(f64, f64); LIT_COUNT] = [(0.2, 0.32), (0.42, 0.7), (0.63, 0.24), (0.82, 0.62)];

const LIT_COUNT: usize = 4;

const FADE_MS: f64 = 700.0;

const REST_MS: f64 = 1100.0;

const EDGE_MARGIN: f64 = 0.06;

const PLACE_TRIES: usize = 8;

const SEED: u32 = 7;

/// The grid is whole up to the first share of the way to the corners, and gone at the second.
const FADE_FROM: f32 = 0.3;

const FADE_TO: f32 = 0.78;

/// The reach of a light that stops at the corners of its box.
const TO_THE_CORNERS: f32 = std::f32::consts::FRAC_1_SQRT_2;

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    column: f64,
    row: f64,
}

struct Lit {
    cell: Cell,
    strength: Glide,
}

/// The lit cell whose turn it is goes out, then comes back somewhere else.
#[derive(Clone, Copy)]
enum Trade {
    Leaves,
    Lands,
}

struct GridPattern {
    cell: f64,
    lean: Glide,
    room: Size<f64>,
    is_still: bool,
    lit: Vec<Lit>,
    turn: usize,
    next: Trade,
    next_at: f64,
    random: Seeded,
}

impl GridPattern {
    fn new(size: f64, skew: f64) -> Self {
        Self {
            cell: size.max(MIN_CELL),
            lean: Glide::resting_at(skew),
            room: Size::default(),
            is_still: false,
            lit: Vec::new(),
            turn: 0,
            next: Trade::Leaves,
            next_at: 0.0,
            random: Seeded::new(SEED),
        }
    }

    fn set_skew(&mut self, skew: f64) {
        if self.lean.goal() == skew {
            return;
        }
        if self.is_still {
            self.lean = Glide::resting_at(skew);
            return;
        }
        self.lean.aim(skew, LEAN_MS, Curve::OutStrong, now_ms());
    }

    fn cell_at(&self, across: f64, down: f64) -> Cell {
        let y = down * self.room.height;
        let lean = self.lean.goal().to_radians().tan();
        let leaned = (y - self.room.height / 2.0) * lean;
        let along = across * self.room.width + self.room.width / 2.0 - leaned;
        Cell {
            column: (along / self.cell).floor(),
            row: (y / self.cell).floor(),
        }
    }

    fn share_within_margin(&mut self) -> f64 {
        towards(EDGE_MARGIN, 1.0 - EDGE_MARGIN, self.random.next())
    }

    fn free_cell(&mut self) -> Cell {
        let mut cell = Cell {
            column: 0.0,
            row: 0.0,
        };
        for _ in 0..PLACE_TRIES {
            let across = self.share_within_margin();
            let down = self.share_within_margin();
            cell = self.cell_at(across, down);
            let is_taken = self.lit.iter().any(|lit| lit.cell == cell);
            if !is_taken {
                return cell;
            }
        }
        cell
    }

    fn trade(&mut self, now: f64) {
        match self.next {
            Trade::Leaves => {
                let lit = &mut self.lit[self.turn];
                lit.strength.aim(0.0, FADE_MS, Curve::OutStrong, now);
                self.next = Trade::Lands;
                self.next_at = now + FADE_MS;
            }
            Trade::Lands => {
                let cell = self.free_cell();
                let lit = &mut self.lit[self.turn];
                lit.cell = cell;
                lit.strength.aim(1.0, FADE_MS, Curve::OutStrong, now);
                self.turn = (self.turn + 1) % LIT_COUNT;
                self.next = Trade::Leaves;
                self.next_at = now + REST_MS;
            }
        }
    }

    /// A place of the level grid, which starts half a room before the left side, once leaned.
    fn leaned(&self, x: f64, y: f64, lean: f64) -> Point<f64> {
        let shift = (y - self.room.height / 2.0) * lean;
        point(x - self.room.width / 2.0 + shift, y)
    }

    fn paint_lines(&self, pen: &mut Pen<'_>, lean: f64) {
        let hairline = pen.hairline();
        let half = f64::from(hairline) / 2.0;
        let width = self.room.width * 2.0;
        let height = self.room.height;
        let columns = (width / self.cell).ceil() as usize;
        let rows = (height / self.cell).ceil() as usize;
        let mut lines = PathBuilder::stroke(hairline);
        for column in 0..columns {
            let x = column as f64 * self.cell + half;
            let top = self.leaned(x, 0.0, lean);
            let bottom = self.leaned(x, height, lean);
            lines.move_to(pen.at(top.x, top.y));
            lines.line_to(pen.at(bottom.x, bottom.y));
        }
        for row in 0..rows {
            let y = row as f64 * self.cell + half;
            lines.move_to(pen.at(0.0, y));
            lines.line_to(pen.at(self.room.width, y));
        }
        pen.path(lines, theme().border);
    }

    fn paint_lit(&self, pen: &mut Pen<'_>, lit: &Lit, lean: f64, now: f64) {
        let left = lit.cell.column * self.cell + 1.0;
        let top = lit.cell.row * self.cell + 1.0;
        let right = left + self.cell - 1.0;
        let bottom = top + self.cell - 1.0;
        let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
        let corners = corners.map(|(x, y)| {
            let corner = self.leaned(x, y, lean);
            pen.at(corner.x, corner.y)
        });
        let mut square = PathBuilder::fill();
        square.add_polygon(&corners, true);
        let alpha = lit.strength.at(now) * LIT_ALPHA;
        pen.path(square, pen.ink.opacity(alpha as f32));
    }

    /// The ground comes back over the grid towards the corners.
    fn paint_fade(&self, pen: &mut Pen<'_>) {
        let ground = theme().background;
        let clear = ground.opacity(0.0);
        let veil = RadialGradient::new(vec![(clear, FADE_FROM), (ground, FADE_TO)]);
        let veil = veil.radius(TO_THE_CORNERS, TO_THE_CORNERS);
        pen.light(&veil, Point::default(), self.room, 0.0);
    }
}

impl Scene for GridPattern {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        let is_first = self.lit.is_empty();
        let now = now_ms();
        self.room = room;
        self.is_still = is_still;
        self.lit = RESTS
            .iter()
            .map(|(across, down)| {
                let cell = self.cell_at(*across, *down);
                let mut strength = Glide::resting_at(1.0);
                if is_first && !is_still {
                    strength = Glide::resting_at(0.0);
                    strength.aim(1.0, FADE_MS, Curve::OutStrong, now);
                }
                Lit { cell, strength }
            })
            .collect();
        self.turn = 0;
        self.next = Trade::Leaves;
        self.next_at = now + REST_MS;
    }

    fn step(&mut self, _seconds: f64, now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        let is_due = now >= self.next_at;
        if is_due {
            self.trade(now);
        }
        if self.lean.is_moving(now) {
            return Pace::Smooth;
        }
        let is_fading = self.lit.iter().any(|lit| lit.strength.is_moving(now));
        if is_fading {
            return Pace::Frame;
        }
        Pace::In(self.next_at - now)
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let now = now_ms();
        let lean = self.lean.at(now).to_radians().tan();
        self.paint_lines(pen, lean);
        for lit in &self.lit {
            self.paint_lit(pen, lit, lean, now);
        }
        self.paint_fade(pen);
    }
}

const DEMO_SKEW: f64 = -14.0;

fn skew_of(is_leaning: bool) -> f64 {
    if is_leaning {
        return DEMO_SKEW;
    }
    0.0
}

fn label_of(is_leaning: bool) -> &'static str {
    if is_leaning {
        return "Level the grid";
    }
    "Tilt the grid"
}

pub struct Background07 {
    key: Key,
}

component!(Background07);
ndekoui_gpui::default_new!(Background07);

impl Background07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_leaning = use_signal(window, cx, || false);
        let leaning = is_leaning.get();
        let label = label_of(leaning);
        let skew = skew_of(leaning);
        let scene = use_hook(window, cx, || {
            CopyValue::new(GridPattern::new(DEFAULT_CELL, skew))
        });
        scene.with_mut(|scene| scene.set_skew(skew));
        DemoBand::new()
            .title("A grid where four cells trade places")
            .background(Stage::new(scene).look(hue_look(default_hue())))
            .child(
                Button::new()
                    .on_click(move |_| is_leaning.set(!leaning))
                    .child(Swap::new().swap_key(label).content(move || label)),
            )
    }
}
