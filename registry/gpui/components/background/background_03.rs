use gpui::{Point, Size, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};

use super::parts::demo_band::DemoBand;
use super::parts::hue::default_hue;
use super::parts::math::{clamp, share_of, towards};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::segments::{Segment, Segments};

const DEFAULT_CELL: f64 = 6.0;

const MIN_CELL: f64 = 4.0;

/// The order in which the cells of a tile light up.
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

const BAYER_SIDE: usize = 4;

const DOT_SHARE: f64 = 3.0;

const MIN_DOT: f64 = 2.0;

const DOT_ALPHA: f32 = 0.6;

const PEAK: f64 = 0.92;

const CELL_EASE_S: f64 = 0.2;

const SETTLED: f64 = 0.004;

const LIGHT_REACH_PX: f64 = 250.0;

const LIGHT_EASE_S: f64 = 0.3;

const LIGHT_HOME_PX: f64 = 0.5;

const WALK_ACROSS: f64 = 0.3;

const WALK_DOWN: f64 = 0.22;

const WALK_ACROSS_SPEED: f64 = 0.31;

const WALK_DOWN_SPEED: f64 = 0.47;

const WALK_DOWN_PHASE: f64 = 1.3;

const HORIZON_SHARE: f64 = 0.52;

const HORIZON_RISE_S: f64 = 0.9;

const HORIZON_BREATH: f64 = 0.04;

const HORIZON_BREATH_SPEED: f64 = 0.5;

const HORIZON_SPAN_SHARE: f64 = 0.44;

const SWELL_PX: f64 = 12.0;

const SWELL_WAVE: f64 = 0.014;

const SWELL_SPEED: f64 = 0.6;

const NOISE_ACROSS: Wave = Wave {
    length: 0.021,
    speed: 0.42,
};

const NOISE_DOWN: Wave = Wave {
    length: 0.029,
    speed: -0.33,
};

const NOISE_FALLING: Wave = Wave {
    length: 0.013,
    speed: 0.27,
};

const NOISE_RISING: Wave = Wave {
    length: 0.017,
    speed: -0.21,
};

const NOISE_GAIN: f64 = 0.21;

const STILL_ACROSS: f64 = 0.5;

const STILL_DOWN: f64 = 0.42;

const STILL_CLOCK: f64 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq)]
enum DitherMode {
    Pointer,
    Horizon,
    Noise,
}

#[derive(Clone, Copy)]
struct Wave {
    length: f64,
    speed: f64,
}

struct DitherLight {
    cell: f64,
    dot: f64,
    inset: f64,
    mode: DitherMode,
    is_still: bool,
    room: Size<f64>,
    columns: usize,
    rows: usize,
    goals: Vec<f64>,
    shown: Vec<f64>,
    clock: f64,
    light: Point<f64>,
    pointer: Option<Point<f64>>,
    horizon_rise: f64,
}

fn swing_of(clock: f64, speed: f64, phase: f64, reach: f64) -> f64 {
    let turn = clock * speed + phase;
    0.5 + turn.sin() * reach
}

fn threshold_at(column: usize, row: usize) -> f64 {
    let first_of_row = (row % BAYER_SIDE) * BAYER_SIDE;
    let rank = first_of_row + column % BAYER_SIDE;
    (f64::from(BAYER[rank]) + 0.5) / BAYER.len() as f64
}

impl DitherLight {
    fn new(size: f64) -> Self {
        let cell = size.round().max(MIN_CELL);
        let third = (cell / DOT_SHARE).round();
        let dot = third.max(MIN_DOT);
        let margin = cell - dot;
        Self {
            cell,
            dot,
            inset: (margin / 2.0).floor(),
            mode: DitherMode::Pointer,
            is_still: false,
            room: Size::default(),
            columns: 0,
            rows: 0,
            goals: Vec::new(),
            shown: Vec::new(),
            clock: 0.0,
            light: Point::default(),
            pointer: None,
            horizon_rise: 1.0,
        }
    }

    fn set_mode(&mut self, mode: DitherMode) {
        if self.mode == mode {
            return;
        }
        self.mode = mode;
        if self.is_still {
            self.pose();
            return;
        }
        if mode == DitherMode::Horizon {
            self.horizon_rise = 0.0;
        }
    }

    /// What is shown to those who ask for no motion.
    fn pose(&mut self) {
        self.clock = STILL_CLOCK;
        self.horizon_rise = 1.0;
        self.aim();
        self.shown.clone_from(&self.goals);
    }

    fn center_of(&self, index: usize) -> f64 {
        index as f64 * self.cell + self.cell / 2.0
    }

    fn walk(&self) -> Point<f64> {
        let across = swing_of(self.clock, WALK_ACROSS_SPEED, 0.0, WALK_ACROSS);
        let down = swing_of(self.clock, WALK_DOWN_SPEED, WALK_DOWN_PHASE, WALK_DOWN);
        point(self.room.width * across, self.room.height * down)
    }

    /// Whether the light is still on its way.
    fn move_light(&mut self, seconds: f64) -> bool {
        let goal = self.pointer.unwrap_or_else(|| self.walk());
        let share = share_of(seconds, LIGHT_EASE_S);
        self.light.x = towards(self.light.x, goal.x, share);
        self.light.y = towards(self.light.y, goal.y, share);
        let across = goal.x - self.light.x;
        let down = goal.y - self.light.y;
        across.hypot(down) > LIGHT_HOME_PX
    }

    fn glow_at(&self, column: usize, row: usize) -> f64 {
        let across = self.center_of(column) - self.light.x;
        let down = self.center_of(row) - self.light.y;
        let farness = across.hypot(down) / LIGHT_REACH_PX;
        let nearness = (1.0 - farness).max(0.0);
        nearness * nearness
    }

    fn horizon_at(&self, column: usize, row: usize) -> f64 {
        let breath_turn = self.clock * HORIZON_BREATH_SPEED;
        let breath = breath_turn.sin() * HORIZON_BREATH;
        let filled = HORIZON_SHARE * self.horizon_rise + breath;
        let level = self.room.height * (1.0 - filled);
        let swell_turn = self.center_of(column) * SWELL_WAVE + self.clock * SWELL_SPEED;
        let edge = level + swell_turn.sin() * SWELL_PX;
        let depth = self.center_of(row) - edge;
        let span = self.room.height * HORIZON_SPAN_SHARE;
        clamp(depth / span, 0.0, 1.0)
    }

    fn noise_at(&self, column: usize, row: usize) -> f64 {
        let across = column as f64;
        let down = row as f64;
        let straight = self.wave_at(NOISE_ACROSS, across) + self.wave_at(NOISE_DOWN, down);
        let falling = self.wave_at(NOISE_FALLING, across + down);
        let rising = self.wave_at(NOISE_RISING, across - down);
        let sum = straight + falling + rising;
        clamp(0.5 + sum * NOISE_GAIN, 0.0, 1.0)
    }

    fn wave_at(&self, wave: Wave, cells: f64) -> f64 {
        let along = cells * self.cell * wave.length;
        let drift = self.clock * wave.speed;
        (along + drift).sin()
    }

    fn aim(&mut self) {
        let level_at = match self.mode {
            DitherMode::Pointer => Self::glow_at,
            DitherMode::Horizon => Self::horizon_at,
            DitherMode::Noise => Self::noise_at,
        };
        let mut goals = std::mem::take(&mut self.goals);
        goals.clear();
        for row in 0..self.rows {
            for column in 0..self.columns {
                let level = level_at(self, column, row);
                goals.push(level * PEAK);
            }
        }
        self.goals = goals;
    }

    /// Whether a cell is still on its way.
    fn ease_cells(&mut self, seconds: f64) -> bool {
        let share = share_of(seconds, CELL_EASE_S);
        let mut is_easing = false;
        for (shown, goal) in self.shown.iter_mut().zip(&self.goals) {
            let gap = goal - *shown;
            *shown += gap * share;
            is_easing |= gap.abs() > SETTLED;
        }
        is_easing
    }
}

impl Scene for DitherLight {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        self.columns = (room.width / self.cell).ceil() as usize;
        self.rows = (room.height / self.cell).ceil() as usize;
        self.pointer = None;
        self.light = point(room.width * STILL_ACROSS, room.height * STILL_DOWN);
        if is_still {
            self.pose();
            return;
        }
        self.aim();
        self.shown.clone_from(&self.goals);
    }

    fn step(&mut self, seconds: f64, _now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.clock += seconds;
        let rise_share = share_of(seconds, HORIZON_RISE_S);
        self.horizon_rise = towards(self.horizon_rise, 1.0, rise_share);
        let is_travelling = self.move_light(seconds);
        self.aim();
        let is_easing = self.ease_cells(seconds);
        let is_led = self.mode == DitherMode::Pointer && self.pointer.is_some();
        let is_moving = is_travelling || is_easing;
        if is_led && !is_moving {
            return Pace::Rest;
        }
        Pace::Frame
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let color = pen.ink.opacity(DOT_ALPHA);
        let dot = size(self.dot, self.dot);
        pen.together(|pen| {
            for (index, level) in self.shown.iter().enumerate() {
                let column = index % self.columns;
                let row = index / self.columns;
                let is_lit = *level > threshold_at(column, row);
                if is_lit {
                    let x = column as f64 * self.cell + self.inset;
                    let y = row as f64 * self.cell + self.inset;
                    pen.rect(point(x, y), dot, 0.0, color);
                }
            }
        });
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        self.pointer = Some(at);
    }

    fn pointer_left(&mut self) {
        self.pointer = None;
    }
}

const MODES: [DitherMode; 3] = [DitherMode::Pointer, DitherMode::Horizon, DitherMode::Noise];

fn value_of(mode: DitherMode) -> &'static str {
    match mode {
        DitherMode::Pointer => "pointer",
        DitherMode::Horizon => "horizon",
        DitherMode::Noise => "noise",
    }
}

fn label_of(mode: DitherMode) -> &'static str {
    match mode {
        DitherMode::Pointer => "Pointer",
        DitherMode::Horizon => "Horizon",
        DitherMode::Noise => "Noise",
    }
}

fn mode_of(value: &str) -> DitherMode {
    let found = MODES.into_iter().find(|mode| value_of(*mode) == value);
    found.unwrap_or(DitherMode::Pointer)
}

fn segment_of(mode: DitherMode) -> Segment {
    Segment::new(value_of(mode), label_of(mode))
}

const MODE_HOLD_MS: f64 = 5200.0;

pub struct Background03 {
    key: Key,
}

component!(Background03);
ndekoui_gpui::default_new!(Background03);

impl Background03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || DitherMode::Pointer);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Horizon)),
                AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Noise)),
                AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Pointer)),
            ],
            AutoplayOptions::new().loop_after(0.0),
        );
        let scene = use_hook(window, cx, || {
            CopyValue::new(DitherLight::new(DEFAULT_CELL))
        });
        let current = mode.get();
        scene.with_mut(|scene| scene.set_mode(current));
        let hue = Look::new().text_color(default_hue());
        DemoBand::new()
            .title("One light, drawn in dots")
            .background(Stage::new(scene).is_interactive(true).look(hue))
            .probe(autoplay.probe())
            .child(
                Segments::new()
                    .value(value_of(current))
                    .segments(MODES.map(segment_of).to_vec())
                    .on_value_change(move |value: String| mode.set(mode_of(&value)))
                    .label("How the light moves")
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border),
                    ),
            )
    }
}
