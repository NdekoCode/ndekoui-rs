use dioxus::prelude::*;

use self::parts::demo_band::DemoBand;
use self::parts::hue::DEFAULT_HUE;
use self::parts::math::MATH_JS;
use self::parts::stage_canvas::StageCanvas;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::segments::{Segment, Segments};

/// How the light moves: a glow that follows the pointer, a light that
/// rises from the bottom edge, or noise that flows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum DitherMode {
    Pointer,
    Horizon,
    Noise,
}

const DEFAULT_CELL: f64 = 6.0;

/// Where the scene takes the side of a dither cell.
const SIZE_SLOT: &str = "__SIZE__";

/// The scene method that sets the mode.
const SET_MODE: &str = "setMode";

/// The light and the dots that draw it, as page JavaScript that builds the
/// scene and gives it back, after `MATH_JS`.
///
/// A 4 by 4 ordered dither of a light field: each cell eases towards its
/// light, and only a dot that crosses its threshold is drawn or wiped. The
/// light follows the pointer, or walks a slow loop without one, rises from
/// the bottom edge as a horizon that swells along the width, or flows as
/// the sum of four travelling waves. The horizon and the noise never rest;
/// the pointer light rests once it has reached a pointer that stays still.
/// The still picture holds the light at rest, every cell already where it
/// is going. `setMode(mode)` takes `pointer`, `horizon` or `noise`.
const DITHER_SCENE_JS: &str = r#"
const MIN_CELL = 4;
const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const BAYER_SIDE = 4;
function thresholdOf(rank) {
  const centred = rank + 0.5;
  return centred / BAYER.length;
}
const THRESHOLDS = BAYER.map(thresholdOf);
const DOT_SHARE = 3;
const MIN_DOT = 2;
const DOT_ALPHA = 0.6;
const PEAK = 0.92;
const CELL_EASE_S = 0.2;
const SETTLED = 0.004;
const LIGHT_REACH_PX = 250;
const LIGHT_REACH_SQUARED = LIGHT_REACH_PX * LIGHT_REACH_PX;
const LIGHT_EASE_S = 0.3;
const LIGHT_HOME_PX = 0.5;
const WALK_ACROSS = 0.3;
const WALK_DOWN = 0.22;
const WALK_ACROSS_SPEED = 0.31;
const WALK_DOWN_SPEED = 0.47;
const WALK_DOWN_PHASE = 1.3;
const HORIZON_SHARE = 0.52;
const HORIZON_RISE_S = 0.9;
const HORIZON_BREATH = 0.04;
const HORIZON_BREATH_SPEED = 0.5;
const HORIZON_SPAN_SHARE = 0.44;
const SWELL_PX = 12;
const SWELL_WAVE = 0.014;
const SWELL_SPEED = 0.6;
const NOISE_ACROSS = { wave: 0.021, speed: 0.42 };
const NOISE_DOWN = { wave: 0.029, speed: -0.33 };
const NOISE_FALLING = { wave: 0.013, speed: 0.27 };
const NOISE_RISING = { wave: 0.017, speed: -0.21 };
const NOISE_GAIN = 0.21;
const STILL_AT = { x: 0.5, y: 0.42 };
const STILL_CLOCK = 2.4;
const NO_INKS = { hue: "transparent", line: "transparent" };
function fieldOf(size) {
  const rounded = Math.round(size);
  const cell = Math.max(MIN_CELL, rounded);
  const third = Math.round(cell / DOT_SHARE);
  const dot = Math.max(MIN_DOT, third);
  const margin = cell - dot;
  const inset = Math.floor(margin / 2);
  return {
    cell,
    dot,
    inset,
    mode: "pointer",
    isStill: false,
    inks: NO_INKS,
    columns: 0,
    rows: 0,
    width: 0,
    height: 0,
    target: new Float32Array(0),
    shown: new Float32Array(0),
    lit: new Uint8Array(0),
    clock: 0,
    light: { x: 0, y: 0 },
    pointer: { x: 0, y: 0 },
    hasPointer: false,
    horizonRise: 1,
    edge: new Float32Array(0),
    across: new Float32Array(0),
    down: new Float32Array(0),
    falling: new Float32Array(0),
    rising: new Float32Array(0),
  };
}
function centreOf(field, cells) {
  const start = cells * field.cell;
  const half = field.cell / 2;
  return start + half;
}
function swingOf(clock, speed, phase, reach) {
  const turned = clock * speed;
  const turn = turned + phase;
  const swing = Math.sin(turn);
  const offset = swing * reach;
  return 0.5 + offset;
}
function walkOf(field) {
  const across = swingOf(field.clock, WALK_ACROSS_SPEED, 0, WALK_ACROSS);
  const down = swingOf(field.clock, WALK_DOWN_SPEED, WALK_DOWN_PHASE, WALK_DOWN);
  const x = field.width * across;
  const y = field.height * down;
  return { x, y };
}
function goalOf(field) {
  if (field.hasPointer) {
    return field.pointer;
  }
  return walkOf(field);
}
function restLight(field) {
  field.light.x = field.width * STILL_AT.x;
  field.light.y = field.height * STILL_AT.y;
}
function glowOf(squared) {
  if (squared >= LIGHT_REACH_SQUARED) {
    return 0;
  }
  const distance = Math.sqrt(squared);
  const farness = distance / LIGHT_REACH_PX;
  const nearness = 1 - farness;
  const soft = nearness * nearness;
  return soft * PEAK;
}
function aimPointer(field) {
  const { columns, rows, light, target } = field;
  let index = 0;
  for (let row = 0; row < rows; row += 1) {
    const y = centreOf(field, row);
    const offsetY = y - light.y;
    const squaredY = offsetY * offsetY;
    for (let column = 0; column < columns; column += 1) {
      const x = centreOf(field, column);
      const offsetX = x - light.x;
      const squaredX = offsetX * offsetX;
      const squared = squaredX + squaredY;
      target[index] = glowOf(squared);
      index += 1;
    }
  }
}
function horizonOf(field) {
  const breathTurn = field.clock * HORIZON_BREATH_SPEED;
  const swing = Math.sin(breathTurn);
  const breath = swing * HORIZON_BREATH;
  const risen = HORIZON_SHARE * field.horizonRise;
  const filled = risen + breath;
  const empty = 1 - filled;
  return field.height * empty;
}
function aimHorizon(field) {
  const { columns, rows, edge, target } = field;
  const level = horizonOf(field);
  const span = field.height * HORIZON_SPAN_SHARE;
  const drift = field.clock * SWELL_SPEED;
  for (let column = 0; column < columns; column += 1) {
    const x = centreOf(field, column);
    const along = x * SWELL_WAVE;
    const turn = along + drift;
    const swell = Math.sin(turn) * SWELL_PX;
    edge[column] = level + swell;
  }
  let index = 0;
  for (let row = 0; row < rows; row += 1) {
    const y = centreOf(field, row);
    for (let column = 0; column < columns; column += 1) {
      const depth = y - edge[column];
      const reach = depth / span;
      const share = clamp(reach, 0, 1);
      target[index] = share * PEAK;
      index += 1;
    }
  }
}
function fillBand(band, field, firstCell, wave) {
  const drift = field.clock * wave.speed;
  const turnPerCell = field.cell * wave.wave;
  for (let index = 0; index < band.length; index += 1) {
    const cells = index + firstCell;
    const along = cells * turnPerCell;
    const turn = along + drift;
    band[index] = Math.sin(turn);
  }
}
function aimNoise(field) {
  const { columns, rows, across, down, falling, rising, target } = field;
  fillBand(across, field, 0, NOISE_ACROSS);
  fillBand(down, field, 0, NOISE_DOWN);
  fillBand(falling, field, 0, NOISE_FALLING);
  fillBand(rising, field, -rows, NOISE_RISING);
  let index = 0;
  for (let row = 0; row < rows; row += 1) {
    const firstRising = rows - row;
    for (let column = 0; column < columns; column += 1) {
      const fallingIndex = column + row;
      const risingIndex = column + firstRising;
      const straight = across[column] + down[row];
      const diagonal = falling[fallingIndex] + rising[risingIndex];
      const sum = straight + diagonal;
      const swing = sum * NOISE_GAIN;
      const centred = 0.5 + swing;
      const level = clamp(centred, 0, 1);
      target[index] = level * PEAK;
      index += 1;
    }
  }
}
function aim(field) {
  if (field.mode === "horizon") {
    aimHorizon(field);
    return;
  }
  if (field.mode === "noise") {
    aimNoise(field);
    return;
  }
  aimPointer(field);
}
function dotOn(pen, field, column, row) {
  const cellX = column * field.cell;
  const cellY = row * field.cell;
  const x = cellX + field.inset;
  const y = cellY + field.inset;
  pen.fillRect(x, y, field.dot, field.dot);
}
function dotOff(pen, field, column, row) {
  const x = column * field.cell;
  const y = row * field.cell;
  pen.clearRect(x, y, field.cell, field.cell);
}
function isLitAt(field, index, column, row) {
  const tileRow = row % BAYER_SIDE;
  const tileColumn = column % BAYER_SIDE;
  const firstOfRow = tileRow * BAYER_SIDE;
  const rank = firstOfRow + tileColumn;
  return field.shown[index] > THRESHOLDS[rank];
}
function easeCells(field, surface, share) {
  const { columns, rows, target, shown, lit } = field;
  const { pen } = surface;
  let isEasing = false;
  let index = 0;
  pen.fillStyle = field.inks.hue;
  pen.globalAlpha = DOT_ALPHA;
  for (let row = 0; row < rows; row += 1) {
    for (let column = 0; column < columns; column += 1) {
      const gap = target[index] - shown[index];
      const step = gap * share;
      const isOnItsWay = Math.abs(gap) > SETTLED;
      shown[index] += step;
      isEasing = isEasing || isOnItsWay;
      const isLit = isLitAt(field, index, column, row);
      const wasLit = lit[index] === 1;
      if (isLit && !wasLit) {
        dotOn(pen, field, column, row);
        lit[index] = 1;
      }
      if (wasLit && !isLit) {
        dotOff(pen, field, column, row);
        lit[index] = 0;
      }
      index += 1;
    }
  }
  return isEasing;
}
function drawDots(field, surface) {
  const { columns, rows, lit } = field;
  const { pen } = surface;
  let index = 0;
  wipeSurface(surface);
  pen.fillStyle = field.inks.hue;
  pen.globalAlpha = DOT_ALPHA;
  for (let row = 0; row < rows; row += 1) {
    for (let column = 0; column < columns; column += 1) {
      const isLit = isLitAt(field, index, column, row);
      lit[index] = Number(isLit);
      if (isLit) {
        dotOn(pen, field, column, row);
      }
      index += 1;
    }
  }
}
function poseStill(field) {
  field.clock = STILL_CLOCK;
  field.horizonRise = 1;
  restLight(field);
  aim(field);
  field.shown.set(field.target);
}
function layCells(field, surface, isStill) {
  const columns = Math.ceil(surface.width / field.cell);
  const rows = Math.ceil(surface.height / field.cell);
  const count = columns * rows;
  const diagonals = columns + rows;
  field.columns = columns;
  field.rows = rows;
  field.width = surface.width;
  field.height = surface.height;
  field.isStill = isStill;
  field.hasPointer = false;
  field.target = new Float32Array(count);
  field.shown = new Float32Array(count);
  field.lit = new Uint8Array(count);
  field.edge = new Float32Array(columns);
  field.across = new Float32Array(columns);
  field.down = new Float32Array(rows);
  field.falling = new Float32Array(diagonals);
  field.rising = new Float32Array(diagonals);
  restLight(field);
  aim(field);
  field.shown.set(field.target);
}
function moveLight(field, seconds) {
  const goal = goalOf(field);
  const share = shareOf(seconds, LIGHT_EASE_S);
  field.light.x = towards(field.light.x, goal.x, share);
  field.light.y = towards(field.light.y, goal.y, share);
  const offsetX = goal.x - field.light.x;
  const offsetY = goal.y - field.light.y;
  const distance = Math.hypot(offsetX, offsetY);
  return distance > LIGHT_HOME_PX;
}
function stepDots(field, surface, seconds) {
  if (field.isStill) {
    return AT_REST;
  }
  field.clock += seconds;
  const riseShare = shareOf(seconds, HORIZON_RISE_S);
  field.horizonRise = towards(field.horizonRise, 1, riseShare);
  const isTravelling = moveLight(field, seconds);
  aim(field);
  const cellShare = shareOf(seconds, CELL_EASE_S);
  const isEasing = easeCells(field, surface, cellShare);
  const isLed = field.mode === "pointer" && field.hasPointer;
  const isMoving = isTravelling || isEasing;
  if (isLed && !isMoving) {
    return AT_REST;
  }
  return NEXT_FRAME;
}
function createDitherScene(size) {
  const field = fieldOf(size);
  return {
    ink(inks) {
      field.inks = inks;
    },
    fit(surface, isStill) {
      layCells(field, surface, isStill);
    },
    draw(surface) {
      if (field.isStill) {
        poseStill(field);
      }
      drawDots(field, surface);
    },
    step(surface, seconds) {
      return stepDots(field, surface, seconds);
    },
    pointerMoved(x, y) {
      field.pointer.x = x;
      field.pointer.y = y;
      field.hasPointer = true;
    },
    pointerLeft() {
      field.hasPointer = false;
    },
    setMode(mode) {
      const isNewHorizon = mode === "horizon" && field.mode !== "horizon";
      field.mode = mode;
      if (isNewHorizon) {
        field.horizonRise = 0;
      }
    },
  };
}
return createDitherScene(__SIZE__);
"#;

fn scene_of(size: f64) -> String {
    let cell = size.to_string();
    let scene = DITHER_SCENE_JS.replace(SIZE_SLOT, &cell);
    format!("{MATH_JS}{scene}")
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
pub fn Background03() -> Element {
    let mut mode = use_signal(|| DitherMode::Pointer);
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Horizon)),
            AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Noise)),
            AutoplayStep::new(MODE_HOLD_MS, move || mode.set(DitherMode::Pointer)),
        ],
        AutoplayOptions::new().loop_after(0.0),
    );
    let choose = move |value: String| mode.set(mode_of(&value));
    let current = mode();
    rsx! {
        DemoBand {
            autoplay_mark: autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            title: "One light, drawn in dots",
            background: rsx! {
                DitherLight { mode: current }
            },
            Segments {
                value: value_of(current),
                segments: segments(),
                on_value_change: choose,
                label: "How the light moves",
                class: "bg-card hairline-ring ring-border",
            }
        }
    }
}

/// A soft light drawn as crisp dots: a 4 by 4 ordered dither of a light
/// field, on one canvas. Each frame only draws or wipes the dots that cross
/// their threshold. It fills its parent, which must be positioned. Under
/// reduced motion the light stands still.
#[component]
fn DitherLight(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. The
    /// dots wear it.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// A glow that follows the pointer, a light that rises from the bottom
    /// edge, or noise that flows.
    #[props(default = DitherMode::Pointer)]
    mode: DitherMode,
    /// The side of a dither cell, in pixels.
    #[props(default = DEFAULT_CELL)]
    size: f64,
    /// In `Pointer` mode the glow follows the pointer. Without it, the glow
    /// walks by itself.
    #[props(default = true)]
    interactive: bool,
) -> Element {
    let scene = scene_of(size);
    let shown = value_of(mode).to_string();
    let calls = vec![(SET_MODE, shown)];
    let caller_class = class.unwrap_or_default();
    rsx! {
        StageCanvas {
            scene,
            hue,
            is_interactive: interactive,
            class: caller_class,
            calls,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
