use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::Section;
use leptos::prelude::*;

use super::parts::demo_band::DemoBand;
use super::parts::frame_loop::{AT_REST, NEXT_FRAME};
use super::parts::hue::DEFAULT_HUE;
use super::parts::math::{Point, clamp, share_of, towards};
use super::parts::stage::{Scene, SharedScene};
use super::parts::stage_canvas::{StageCanvas, use_stage_handle};
use super::parts::surface::{Inks, Pen, Surface, wipe_surface};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::segments::{Segment, Segments};

/// How the light moves: a glow that follows the pointer, a light that
/// rises from the bottom edge, or noise that flows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum DitherMode {
    Pointer,
    Horizon,
    Noise,
}

const DEFAULT_CELL: f64 = 6.0;

const MIN_CELL: f64 = 4.0;

/// The 4 by 4 ordered dither: the rank at which each cell of a tile lights
/// up as the light grows.
const BAYER: [f64; 16] = [
    0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
];

const BAYER_SIDE: usize = 4;

/// A dot takes a third of its cell, and never less than two pixels.
const DOT_SHARE: f64 = 3.0;

const MIN_DOT: f64 = 2.0;

/// Dots are small and stay a tint: text sits above them and must stay easy
/// to read.
const DOT_ALPHA: f64 = 0.6;

/// The light never fills every cell: a few dots stay dark even at its
/// heart, so it keeps a grain.
const PEAK: f64 = 0.92;

/// Seconds for a cell to follow the light most of the way: a change of
/// mode fades instead of cutting.
const CELL_EASE_S: f64 = 0.2;

const SETTLED: f64 = 0.004;

const LIGHT_REACH_PX: f64 = 250.0;

const LIGHT_REACH_SQUARED: f64 = LIGHT_REACH_PX * LIGHT_REACH_PX;

const LIGHT_EASE_S: f64 = 0.3;

const LIGHT_HOME_PX: f64 = 0.5;

/// Without a pointer the light walks a slow loop, so the piece shows what
/// it does by itself.
const WALK_ACROSS: f64 = 0.3;

const WALK_DOWN: f64 = 0.22;

const WALK_ACROSS_SPEED: f64 = 0.31;

const WALK_DOWN_SPEED: f64 = 0.47;

const WALK_DOWN_PHASE: f64 = 1.3;

/// The share of the height the horizon light fills once it has risen.
const HORIZON_SHARE: f64 = 0.52;

const HORIZON_RISE_S: f64 = 0.9;

const HORIZON_BREATH: f64 = 0.04;

const HORIZON_BREATH_SPEED: f64 = 0.5;

/// The share of the height over which the light grows from nothing to its
/// peak, below the horizon.
const HORIZON_SPAN_SHARE: f64 = 0.44;

const SWELL_PX: f64 = 12.0;

const SWELL_WAVE: f64 = 0.014;

const SWELL_SPEED: f64 = 0.6;

#[derive(Clone, Copy)]
struct Wave {
    /// Radians a pixel: how tight the wave is.
    wave: f64,
    /// Radians a second: how fast it travels, and which way.
    speed: f64,
}

/// Four travelling waves add up to the noise: across, down and along both
/// diagonals.
const NOISE_ACROSS: Wave = Wave {
    wave: 0.021,
    speed: 0.42,
};

const NOISE_DOWN: Wave = Wave {
    wave: 0.029,
    speed: -0.33,
};

const NOISE_FALLING: Wave = Wave {
    wave: 0.013,
    speed: 0.27,
};

const NOISE_RISING: Wave = Wave {
    wave: 0.017,
    speed: -0.21,
};

const NOISE_GAIN: f64 = 0.21;

/// Where the light rests in the still picture, across and down the box.
const STILL_AT: Point = Point { x: 0.5, y: 0.42 };

const STILL_CLOCK: f64 = 2.4;

/// The light and the dots that draw it.
struct Dither {
    cell: f64,
    dot: f64,
    inset: f64,
    mode: DitherMode,
    is_still: bool,
    inks: Inks,
    columns: usize,
    rows: usize,
    width: f64,
    height: f64,
    /// The light each cell should show, and the light it shows now on its
    /// way there.
    target: Vec<f64>,
    shown: Vec<f64>,
    /// What is on the canvas: true where a dot is drawn.
    lit: Vec<bool>,
    clock: f64,
    light: Point,
    pointer: Point,
    has_pointer: bool,
    horizon_rise: f64,
    edge: Vec<f64>,
    across: Vec<f64>,
    down: Vec<f64>,
    falling: Vec<f64>,
    rising: Vec<f64>,
}

fn threshold_of(rank: usize) -> f64 {
    let centred = BAYER[rank] + 0.5;
    let count = BAYER.len() as f64;
    centred / count
}

fn dither_of(size: f64) -> Dither {
    let rounded = size.round();
    let cell = MIN_CELL.max(rounded);
    let third = cell / DOT_SHARE;
    let third = third.round();
    let dot = MIN_DOT.max(third);
    let margin = cell - dot;
    let half_margin = margin / 2.0;
    let inset = half_margin.floor();
    Dither {
        cell,
        dot,
        inset,
        mode: DitherMode::Pointer,
        is_still: false,
        inks: Inks::default(),
        columns: 0,
        rows: 0,
        width: 0.0,
        height: 0.0,
        target: Vec::new(),
        shown: Vec::new(),
        lit: Vec::new(),
        clock: 0.0,
        light: Point { x: 0.0, y: 0.0 },
        pointer: Point { x: 0.0, y: 0.0 },
        has_pointer: false,
        horizon_rise: 1.0,
        edge: Vec::new(),
        across: Vec::new(),
        down: Vec::new(),
        falling: Vec::new(),
        rising: Vec::new(),
    }
}

/// The middle of a cell, counted in cells from the edge of the box.
fn centre_of(cell: f64, cells: usize) -> f64 {
    let start = cells as f64 * cell;
    let half = cell / 2.0;
    start + half
}

/// A share of the box that swings around its middle as the clock runs.
fn swing_of(clock: f64, speed: f64, phase: f64, reach: f64) -> f64 {
    let turned = clock * speed;
    let turn = turned + phase;
    let swing = turn.sin();
    let offset = swing * reach;
    0.5 + offset
}

fn walk_of(field: &Dither) -> Point {
    let across = swing_of(field.clock, WALK_ACROSS_SPEED, 0.0, WALK_ACROSS);
    let down = swing_of(field.clock, WALK_DOWN_SPEED, WALK_DOWN_PHASE, WALK_DOWN);
    let x = field.width * across;
    let y = field.height * down;
    Point { x, y }
}

fn goal_of(field: &Dither) -> Point {
    if field.has_pointer {
        return field.pointer;
    }
    walk_of(field)
}

fn rest_light(field: &mut Dither) {
    field.light.x = field.width * STILL_AT.x;
    field.light.y = field.height * STILL_AT.y;
}

fn glow_of(squared: f64) -> f64 {
    if squared >= LIGHT_REACH_SQUARED {
        return 0.0;
    }
    let distance = squared.sqrt();
    let farness = distance / LIGHT_REACH_PX;
    let nearness = 1.0 - farness;
    let soft = nearness * nearness;
    soft * PEAK
}

/// A light around one point, falling off to nothing at its reach.
fn aim_pointer(field: &mut Dither) {
    let mut index = 0;
    for row in 0..field.rows {
        let y = centre_of(field.cell, row);
        let offset_y = y - field.light.y;
        let squared_y = offset_y * offset_y;
        for column in 0..field.columns {
            let x = centre_of(field.cell, column);
            let offset_x = x - field.light.x;
            let squared_x = offset_x * offset_x;
            let squared = squared_x + squared_y;
            field.target[index] = glow_of(squared);
            index += 1;
        }
    }
}

/// Where the horizon stands now, in pixels from the top: it rises once,
/// then breathes.
fn horizon_of(field: &Dither) -> f64 {
    let breath_turn = field.clock * HORIZON_BREATH_SPEED;
    let swing = breath_turn.sin();
    let breath = swing * HORIZON_BREATH;
    let risen = HORIZON_SHARE * field.horizon_rise;
    let filled = risen + breath;
    let empty = 1.0 - filled;
    field.height * empty
}

/// A light that rises from the bottom edge. Its upper edge swells along
/// the width.
fn aim_horizon(field: &mut Dither) {
    let level = horizon_of(field);
    let span = field.height * HORIZON_SPAN_SHARE;
    let drift = field.clock * SWELL_SPEED;
    for column in 0..field.columns {
        let x = centre_of(field.cell, column);
        let along = x * SWELL_WAVE;
        let turn = along + drift;
        let swell = turn.sin() * SWELL_PX;
        field.edge[column] = level + swell;
    }
    let mut index = 0;
    for row in 0..field.rows {
        let y = centre_of(field.cell, row);
        for column in 0..field.columns {
            let depth = y - field.edge[column];
            let reach = depth / span;
            let share = clamp(reach, 0.0, 1.0);
            field.target[index] = share * PEAK;
            index += 1;
        }
    }
}

/// One wave, worked out once for every row, column or diagonal it
/// crosses.
fn fill_band(band: &mut [f64], clock: f64, cell: f64, first_cell: f64, wave: Wave) {
    let drift = clock * wave.speed;
    let turn_per_cell = cell * wave.wave;
    for (index, value) in band.iter_mut().enumerate() {
        let cells = index as f64 + first_cell;
        let along = cells * turn_per_cell;
        let turn = along + drift;
        *value = turn.sin();
    }
}

/// Four waves that travel across, down and along both diagonals. Each
/// depends on one number a cell, so a cell only adds four numbers that
/// were worked out once a row, a column or a diagonal.
fn aim_noise(field: &mut Dither) {
    let clock = field.clock;
    let cell = field.cell;
    let rows = field.rows;
    let first_rising_cell = -(rows as f64);
    fill_band(&mut field.across, clock, cell, 0.0, NOISE_ACROSS);
    fill_band(&mut field.down, clock, cell, 0.0, NOISE_DOWN);
    fill_band(&mut field.falling, clock, cell, 0.0, NOISE_FALLING);
    fill_band(
        &mut field.rising,
        clock,
        cell,
        first_rising_cell,
        NOISE_RISING,
    );
    let mut index = 0;
    for row in 0..rows {
        let first_rising = rows - row;
        for column in 0..field.columns {
            let falling_index = column + row;
            let rising_index = column + first_rising;
            let straight = field.across[column] + field.down[row];
            let diagonal = field.falling[falling_index] + field.rising[rising_index];
            let sum = straight + diagonal;
            let swing = sum * NOISE_GAIN;
            let centred = 0.5 + swing;
            let level = clamp(centred, 0.0, 1.0);
            field.target[index] = level * PEAK;
            index += 1;
        }
    }
}

fn aim(field: &mut Dither) {
    match field.mode {
        DitherMode::Horizon => aim_horizon(field),
        DitherMode::Noise => aim_noise(field),
        DitherMode::Pointer => aim_pointer(field),
    }
}

fn dot_on(pen: &Pen, field: &Dither, column: usize, row: usize) {
    let cell_x = column as f64 * field.cell;
    let cell_y = row as f64 * field.cell;
    let x = cell_x + field.inset;
    let y = cell_y + field.inset;
    pen.fill_rect(x, y, field.dot, field.dot);
}

/// The whole cell is wiped, not the dot alone: on a screen of uneven
/// density a dot leaves a rim.
fn dot_off(pen: &Pen, field: &Dither, column: usize, row: usize) {
    let x = column as f64 * field.cell;
    let y = row as f64 * field.cell;
    pen.clear_rect(x, y, field.cell, field.cell);
}

fn is_lit_at(field: &Dither, index: usize, column: usize, row: usize) -> bool {
    let tile_row = row % BAYER_SIDE;
    let tile_column = column % BAYER_SIDE;
    let first_of_row = tile_row * BAYER_SIDE;
    let rank = first_of_row + tile_column;
    field.shown[index] > threshold_of(rank)
}

/// Every cell eases towards its light, and only a dot that crosses its
/// threshold is drawn or wiped. It answers whether any cell is still on its
/// way.
fn ease_cells(field: &mut Dither, surface: &Surface, share: f64) -> bool {
    let pen = &surface.pen;
    let mut is_easing = false;
    let mut index = 0;
    pen.set_fill(&field.inks.hue);
    pen.set_alpha(DOT_ALPHA);
    for row in 0..field.rows {
        for column in 0..field.columns {
            let gap = field.target[index] - field.shown[index];
            let step = gap * share;
            let is_on_its_way = gap.abs() > SETTLED;
            field.shown[index] += step;
            is_easing = is_easing || is_on_its_way;
            let is_lit = is_lit_at(field, index, column, row);
            let was_lit = field.lit[index];
            let is_lighting = is_lit && !was_lit;
            if is_lighting {
                dot_on(pen, field, column, row);
                field.lit[index] = true;
            }
            let is_going_out = was_lit && !is_lit;
            if is_going_out {
                dot_off(pen, field, column, row);
                field.lit[index] = false;
            }
            index += 1;
        }
    }
    is_easing
}

fn draw_dots(field: &mut Dither, surface: &Surface) {
    let pen = &surface.pen;
    let mut index = 0;
    wipe_surface(surface);
    pen.set_fill(&field.inks.hue);
    pen.set_alpha(DOT_ALPHA);
    for row in 0..field.rows {
        for column in 0..field.columns {
            let is_lit = is_lit_at(field, index, column, row);
            field.lit[index] = is_lit;
            if is_lit {
                dot_on(pen, field, column, row);
            }
            index += 1;
        }
    }
}

/// The still picture of the current mode: the light at rest, every cell
/// already where it is going.
fn pose_still(field: &mut Dither) {
    field.clock = STILL_CLOCK;
    field.horizon_rise = 1.0;
    rest_light(field);
    aim(field);
    field.shown.clone_from(&field.target);
}

fn lay_cells(field: &mut Dither, surface: &Surface, is_still: bool) {
    let across_cells = surface.width / field.cell;
    let columns = across_cells.ceil() as usize;
    let down_cells = surface.height / field.cell;
    let rows = down_cells.ceil() as usize;
    let count = columns * rows;
    let diagonals = columns + rows;
    field.columns = columns;
    field.rows = rows;
    field.width = surface.width;
    field.height = surface.height;
    field.is_still = is_still;
    field.has_pointer = false;
    field.target = vec![0.0; count];
    field.shown = vec![0.0; count];
    field.lit = vec![false; count];
    field.edge = vec![0.0; columns];
    field.across = vec![0.0; columns];
    field.down = vec![0.0; rows];
    field.falling = vec![0.0; diagonals];
    field.rising = vec![0.0; diagonals];
    rest_light(field);
    aim(field);
    field.shown.clone_from(&field.target);
}

/// The light eases after its goal. It answers whether it is still on its
/// way.
fn move_light(field: &mut Dither, seconds: f64) -> bool {
    let goal = goal_of(field);
    let share = share_of(seconds, LIGHT_EASE_S);
    field.light.x = towards(field.light.x, goal.x, share);
    field.light.y = towards(field.light.y, goal.y, share);
    let offset_x = goal.x - field.light.x;
    let offset_y = goal.y - field.light.y;
    let distance = offset_x.hypot(offset_y);
    distance > LIGHT_HOME_PX
}

/// The horizon and the noise never rest. The pointer light rests once it
/// has reached a pointer that stays still.
fn step_dots(field: &mut Dither, surface: &Surface, seconds: f64) -> f64 {
    if field.is_still {
        return AT_REST;
    }
    field.clock += seconds;
    let rise_share = share_of(seconds, HORIZON_RISE_S);
    field.horizon_rise = towards(field.horizon_rise, 1.0, rise_share);
    let is_travelling = move_light(field, seconds);
    aim(field);
    let cell_share = share_of(seconds, CELL_EASE_S);
    let is_easing = ease_cells(field, surface, cell_share);
    let is_pointer_mode = field.mode == DitherMode::Pointer;
    let is_led = is_pointer_mode && field.has_pointer;
    let is_moving = is_travelling || is_easing;
    if is_led && !is_moving {
        return AT_REST;
    }
    NEXT_FRAME
}

impl Dither {
    fn set_mode(&mut self, mode: DitherMode) {
        let is_horizon = mode == DitherMode::Horizon;
        let was_horizon = self.mode == DitherMode::Horizon;
        let is_new_horizon = is_horizon && !was_horizon;
        self.mode = mode;
        if is_new_horizon {
            self.horizon_rise = 0.0;
        }
    }
}

impl Scene for Dither {
    fn ink(&mut self, inks: &Inks) {
        self.inks = inks.clone();
    }

    fn fit(&mut self, surface: &Surface, is_still: bool) {
        lay_cells(self, surface, is_still);
    }

    fn draw(&mut self, surface: &Surface) {
        if self.is_still {
            pose_still(self);
        }
        draw_dots(self, surface);
    }

    fn step(&mut self, surface: &Surface, seconds: f64, _now: f64) -> f64 {
        step_dots(self, surface, seconds)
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

fn segments() -> Vec<Segment> {
    let segments = MODES.map(segment_of);
    Vec::from(segments)
}

/// Long enough to see a mode move before the demonstration shows the next
/// one.
const MODE_HOLD_MS: f64 = 5200.0;

/// One light drawn in dots, with the three ways it moves to pick from. The
/// band shows each in turn while nobody picks one.
#[component]
pub fn Background03() -> impl IntoView {
    let mode = RwSignal::new(DitherMode::Pointer);
    let steps = vec![
        AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Horizon)),
        AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Noise)),
        AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Pointer)),
    ];
    let options = AutoplayOptions::new().loop_after(0.0);
    let autoplay = use_autoplay::<Section>(steps, options);
    let value = Signal::derive(move || value_of(mode.get()).to_string());
    let choose = Callback::new(move |value: String| mode.set(mode_of(&value)));
    view! {
        <DemoBand
            node_ref=autoplay.node_ref
            title="One light, drawn in dots"
            background=move || view! { <DitherLight mode=mode /> }
        >
            <Segments
                value=value
                segments=segments()
                on_value_change=choose
                label="How the light moves"
                class="bg-card hairline-ring ring-border"
            />
        </DemoBand>
    }
}

/// A soft light drawn as crisp dots: a 4 by 4 ordered dither of a light
/// field, on one canvas. Each frame only draws or wipes the dots that cross
/// their threshold. It fills its parent, which must be positioned. Under
/// reduced motion the light stands still.
#[component]
fn DitherLight(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. The
    /// dots wear it.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// A glow that follows the pointer, a light that rises from the bottom
    /// edge, or noise that flows.
    #[prop(into, default = Signal::stored(DitherMode::Pointer))]
    mode: Signal<DitherMode>,
    /// The side of a dither cell, in pixels.
    #[prop(default = DEFAULT_CELL)]
    size: f64,
    /// In `Pointer` mode the glow follows the pointer. Without it, the glow
    /// walks by itself.
    #[prop(default = true)]
    interactive: bool,
) -> impl IntoView {
    let dither = Rc::new(RefCell::new(dither_of(size)));
    let scene: SharedScene = dither.clone();
    let stage = use_stage_handle();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let shown = mode.get();
        dither.borrow_mut().set_mode(shown);
        stage.refresh();
    });
    view! {
        <StageCanvas
            scene=scene
            hue=hue
            is_interactive=interactive
            class=class
            handle=stage
        />
    }
}
