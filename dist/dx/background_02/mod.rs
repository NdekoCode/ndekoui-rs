use dioxus::prelude::*;

use self::parts::demo_band::DemoBand;
use self::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use self::parts::math::MATH_JS;
use self::parts::stage_canvas::StageCanvas;
use crate::components::button::Button;

const DEFAULT_PITCH: f64 = 20.0;

/// Where the scene takes the distance between two cubes.
const SIZE_SLOT: &str = "__SIZE__";

/// The floor of cubes, as page JavaScript that builds the scene and gives
/// it back, after `MATH_JS`.
///
/// Cubes sit on every other crossing of a grid one pitch wide and half a
/// pitch tall, so each owns a square of one pitch that no other cube
/// enters, and is wiped and drawn again without touching a neighbour. A
/// cube rises under the pointer on a spring that does not bounce, and a
/// slow wave crosses the field while nobody touches it; its top takes the
/// hue as it rises. Only the cubes that moved are drawn again, and the
/// loop sleeps until the next wave once nothing moves. The still picture
/// stands the cubes as if a pointer rested on them.
const CUBE_SCENE_JS: &str = r#"
const MIN_PITCH = 10;
const MAX_HEIGHT_SHARE = 0.5;
const REST_HEIGHT_SHARE = 0.1;
const CELL_ABOVE_SHARE = 0.75;
const POINTER_REACH_PX = 120;
const STIFFNESS = 150;
const DAMPING = dampingOf(STIFFNESS);
const SETTLED_PX = 0.02;
const REDRAW_PX = 0.08;
const WAVE_SPEED_PX = 240;
const WAVE_WIDTH_PX = 72;
const WAVE_REACH = 3;
const WAVE_MARGIN_PX = WAVE_WIDTH_PX * WAVE_REACH;
const WAVE_SHARE = 0.55;
const WAVE_PAUSE_MS = 2200;
const WAVE_ACROSS = 0.94;
const WAVE_DOWN = 0.34;
const LEFT_ALPHA = 0.1;
const RIGHT_ALPHA = 0.17;
const TOP_ALPHA = 0.06;
const TOP_HUE_ALPHA = 0.55;
const MIN_LIFT = 0.02;
const STILL_AT = { x: 0.7, y: 0.42 };
const NO_INKS = { hue: "transparent", line: "transparent" };
function fieldOf(size) {
  const pitch = Math.max(MIN_PITCH, size);
  const half = pitch / 2;
  const halfWidth = half - 1;
  const halfDepth = halfWidth / 2;
  const maxHeight = pitch * MAX_HEIGHT_SHARE;
  const restHeight = pitch * REST_HEIGHT_SHARE;
  const maxRise = maxHeight - restHeight;
  return {
    pitch,
    half,
    halfWidth,
    halfDepth,
    restHeight,
    maxRise,
    isStill: false,
    inks: NO_INKS,
    count: 0,
    centreX: new Float32Array(0),
    centreY: new Float32Array(0),
    along: new Float32Array(0),
    rise: new Float32Array(0),
    speed: new Float32Array(0),
    drawn: new Float32Array(0),
    pointer: { x: 0, y: 0 },
    hasPointer: false,
    isWaving: false,
    waveFront: 0,
    waveEnd: 0,
    nextWaveAt: 0,
  };
}
function bumpOf(field, index, pointer) {
  const offsetX = field.centreX[index] - pointer.x;
  const offsetY = field.centreY[index] - pointer.y;
  const isFarAcross = Math.abs(offsetX) > POINTER_REACH_PX;
  const isFarDown = Math.abs(offsetY) > POINTER_REACH_PX;
  if (isFarAcross || isFarDown) {
    return 0;
  }
  const distance = Math.hypot(offsetX, offsetY);
  const nearness = smoothstep(POINTER_REACH_PX, 0, distance);
  return nearness * field.maxRise;
}
function waveOf(field, index) {
  const behind = field.along[index] - field.waveFront;
  const reach = behind / WAVE_WIDTH_PX;
  const isOutOfReach = Math.abs(reach) > WAVE_REACH;
  if (isOutOfReach) {
    return 0;
  }
  const squared = reach * reach;
  const ridge = Math.exp(-squared);
  const lift = ridge * WAVE_SHARE;
  return lift * field.maxRise;
}
function targetOf(field, index) {
  let target = 0;
  if (field.hasPointer) {
    target += bumpOf(field, index, field.pointer);
  }
  if (field.isWaving) {
    target += waveOf(field, index);
  }
  return Math.min(target, field.maxRise);
}
function poseStill(field, surface) {
  const x = surface.width * STILL_AT.x;
  const y = surface.height * STILL_AT.y;
  const pointer = { x, y };
  for (let index = 0; index < field.count; index += 1) {
    field.rise[index] = bumpOf(field, index, pointer);
  }
}
function layCubes(field, surface, isStill) {
  const { pitch, half } = field;
  const columns = Math.ceil(surface.width / pitch) + 2;
  const rows = Math.ceil(surface.height / half) + 3;
  const capacity = columns * rows;
  const across = surface.width * WAVE_ACROSS;
  const down = surface.height * WAVE_DOWN;
  field.centreX = new Float32Array(capacity);
  field.centreY = new Float32Array(capacity);
  field.along = new Float32Array(capacity);
  field.rise = new Float32Array(capacity);
  field.speed = new Float32Array(capacity);
  field.drawn = new Float32Array(capacity);
  let count = 0;
  for (let row = 0; row < rows; row += 1) {
    const firstColumn = row % 2;
    for (let column = firstColumn; column < columns; column += 2) {
      const x = column * pitch;
      const y = row * half;
      const alongX = x * WAVE_ACROSS;
      const alongY = y * WAVE_DOWN;
      field.centreX[count] = x;
      field.centreY[count] = y;
      field.along[count] = alongX + alongY;
      count += 1;
    }
  }
  field.count = count;
  field.isStill = isStill;
  field.hasPointer = false;
  field.waveEnd = across + down + WAVE_MARGIN_PX;
  if (isStill) {
    poseStill(field, surface);
  }
}
function traceLeft(pen, field, index) {
  const x = field.centreX[index];
  const base = field.centreY[index];
  const height = field.restHeight + field.rise[index];
  const top = base - height;
  const left = x - field.halfWidth;
  const topFront = top + field.halfDepth;
  const baseFront = base + field.halfDepth;
  pen.moveTo(left, top);
  pen.lineTo(x, topFront);
  pen.lineTo(x, baseFront);
  pen.lineTo(left, base);
  pen.closePath();
}
function traceRight(pen, field, index) {
  const x = field.centreX[index];
  const base = field.centreY[index];
  const height = field.restHeight + field.rise[index];
  const top = base - height;
  const right = x + field.halfWidth;
  const topFront = top + field.halfDepth;
  const baseFront = base + field.halfDepth;
  pen.moveTo(x, topFront);
  pen.lineTo(right, top);
  pen.lineTo(right, base);
  pen.lineTo(x, baseFront);
  pen.closePath();
}
function traceTop(pen, field, index) {
  const x = field.centreX[index];
  const height = field.restHeight + field.rise[index];
  const top = field.centreY[index] - height;
  const back = top - field.halfDepth;
  const front = top + field.halfDepth;
  const left = x - field.halfWidth;
  const right = x + field.halfWidth;
  pen.moveTo(x, back);
  pen.lineTo(right, top);
  pen.lineTo(x, front);
  pen.lineTo(left, top);
  pen.closePath();
}
function tintTop(pen, field, index) {
  const lift = field.rise[index] / field.maxRise;
  if (lift < MIN_LIFT) {
    return;
  }
  pen.fillStyle = field.inks.hue;
  pen.globalAlpha = lift * TOP_HUE_ALPHA;
  pen.beginPath();
  traceTop(pen, field, index);
  pen.fill();
}
function fillFace(pen, field, index, alpha, trace) {
  pen.globalAlpha = alpha;
  pen.beginPath();
  trace(pen, field, index);
  pen.fill();
}
function paintCube(pen, field, index) {
  const cellLeft = field.centreX[index] - field.half;
  const cellAbove = field.pitch * CELL_ABOVE_SHARE;
  const cellTop = field.centreY[index] - cellAbove;
  pen.globalAlpha = 1;
  pen.clearRect(cellLeft, cellTop, field.pitch, field.pitch);
  pen.fillStyle = field.inks.line;
  fillFace(pen, field, index, LEFT_ALPHA, traceLeft);
  fillFace(pen, field, index, RIGHT_ALPHA, traceRight);
  fillFace(pen, field, index, TOP_ALPHA, traceTop);
  tintTop(pen, field, index);
  field.drawn[index] = field.rise[index];
}
function fillFaces(pen, field, alpha, trace) {
  pen.globalAlpha = alpha;
  pen.beginPath();
  for (let index = 0; index < field.count; index += 1) {
    trace(pen, field, index);
  }
  pen.fill();
}
function drawCubes(field, surface) {
  const { pen } = surface;
  wipeSurface(surface);
  pen.fillStyle = field.inks.line;
  fillFaces(pen, field, LEFT_ALPHA, traceLeft);
  fillFaces(pen, field, RIGHT_ALPHA, traceRight);
  fillFaces(pen, field, TOP_ALPHA, traceTop);
  for (let index = 0; index < field.count; index += 1) {
    tintTop(pen, field, index);
  }
  field.drawn.set(field.rise);
}
function advanceWave(field, seconds, now) {
  if (!field.isWaving) {
    const isDue = now >= field.nextWaveAt;
    if (isDue) {
      field.isWaving = true;
      field.waveFront = -WAVE_MARGIN_PX;
    }
    return;
  }
  field.waveFront += WAVE_SPEED_PX * seconds;
  const hasCrossed = field.waveFront > field.waveEnd;
  if (hasCrossed) {
    field.isWaving = false;
    field.nextWaveAt = now + WAVE_PAUSE_MS;
  }
}
function moveCube(field, index, seconds) {
  const target = targetOf(field, index);
  const gap = target - field.rise[index];
  const speed = springSpeedOf(gap, field.speed[index], STIFFNESS, DAMPING, seconds);
  const isClose = Math.abs(gap) < SETTLED_PX;
  const isSlow = Math.abs(speed) < SETTLED_PX;
  if (isClose && isSlow) {
    field.rise[index] = target;
    field.speed[index] = 0;
    return false;
  }
  const travel = speed * seconds;
  const moved = field.rise[index] + travel;
  field.rise[index] = clamp(moved, 0, field.maxRise);
  field.speed[index] = speed;
  return true;
}
function stepCubes(field, surface, seconds, now) {
  if (field.isStill) {
    return AT_REST;
  }
  advanceWave(field, seconds, now);
  let isMoving = false;
  for (let index = 0; index < field.count; index += 1) {
    const stillMoves = moveCube(field, index, seconds);
    const change = field.rise[index] - field.drawn[index];
    const isStale = Math.abs(change) > REDRAW_PX;
    if (isStale) {
      paintCube(surface.pen, field, index);
    }
    isMoving = isMoving || stillMoves;
  }
  if (isMoving || field.isWaving) {
    return NEXT_FRAME;
  }
  const untilWave = field.nextWaveAt - now;
  return Math.max(NEXT_FRAME, untilWave);
}
function createCubeScene(size) {
  const field = fieldOf(size);
  return {
    ink(inks) {
      field.inks = inks;
    },
    fit(surface, isStill) {
      layCubes(field, surface, isStill);
    },
    draw(surface) {
      drawCubes(field, surface);
    },
    step(surface, seconds, now) {
      return stepCubes(field, surface, seconds, now);
    },
    pointerMoved(x, y) {
      field.pointer.x = x;
      field.pointer.y = y;
      field.hasPointer = true;
    },
    pointerLeft() {
      field.hasPointer = false;
    },
  };
}
return createCubeScene(__SIZE__);
"#;

fn scene_of(size: f64) -> String {
    let pitch = size.to_string();
    let scene = CUBE_SCENE_JS.replace(SIZE_SLOT, &pitch);
    format!("{MATH_JS}{scene}")
}

/// A floor of cubes that rises under the pointer, with a button that steps
/// the hue.
#[component]
pub fn Background02() -> Element {
    let cycle = use_hue_cycle();
    let hue = cycle.hue();
    rsx! {
        DemoBand {
            title: "A floor of cubes that rises under the pointer",
            background: rsx! {
                CubeField { hue }
            },
            Button { onclick: move |_| cycle.next_hue(), "Change hue" }
        }
    }
}

/// A floor of small isometric cubes on one canvas. They rise under the
/// pointer, each on its own spring, and a slow wave crosses them while
/// nobody touches them. Only the cubes that move are drawn again, and
/// nothing is drawn while they rest. It fills its parent, which must be
/// positioned. Under reduced motion the cubes stand still.
#[component]
fn CubeField(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. A
    /// cube takes it as it rises.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// The distance between two cubes, in pixels.
    #[props(default = DEFAULT_PITCH)]
    size: f64,
    /// Cubes rise under the pointer. Without it, only the idle wave crosses
    /// the field.
    #[props(default = true)]
    interactive: bool,
) -> Element {
    let scene = scene_of(size);
    let caller_class = class.unwrap_or_default();
    rsx! {
        StageCanvas {
            scene,
            hue,
            is_interactive: interactive,
            class: caller_class,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
