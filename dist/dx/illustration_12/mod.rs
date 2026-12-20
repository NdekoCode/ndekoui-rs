use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};

use self::parts::canvas::CANVAS_JS;
use self::parts::use_scene_play::use_scene_play;
use crate::components::motion_dotted_map::dotted_map_points::{
    DOTTED_MAP_BOUNDS, DOTTED_MAP_HEIGHT, DOTTED_MAP_PATH, DOTTED_MAP_WIDTH,
};
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::demonstration::spoken_unless;
use crate::components::motion_presets::rise_presence_of;
use crate::components::live_region::LiveRegion;
use crate::components::toggle::ToggleSize;
use crate::components::toggle_group::{ToggleGroup, ToggleGroupItem};

struct HelloLanguage {
    /// The language tag, also set on the greeting: `ru`.
    tag: &'static str,
    name: &'static str,
    endonym: &'static str,
    script: &'static str,
    greeting: &'static str,
    is_right_to_left: bool,
    /// Where its greeting stands on the globe, and where the globe turns
    /// to when it is picked: latitude, longitude.
    centre: [f64; 2],
}

/// Another place of the globe, with the greeting written there.
struct HelloPlace {
    greeting: &'static str,
    /// Latitude, longitude.
    location: [f64; 2],
}

/// A greeting and where it stands, as the script takes it: latitude,
/// longitude.
type GreetingAt = (&'static str, [f64; 2]);

/// The land grid as the script takes it: its path, its width and height
/// in grid units, and the longitudes and latitudes it spans.
type MapSource = (&'static str, f64, f64, [f64; 4]);

/// The message that builds the globe: the map, the languages, the other
/// places and the row of the language picked first.
type BuildMessage = (
    &'static str,
    MapSource,
    Vec<GreetingAt>,
    Vec<GreetingAt>,
    usize,
);

/// What the script was last told.
#[derive(Clone, Copy, PartialEq)]
struct Told {
    is_playing: bool,
    index: usize,
}

/// Where the script takes the selector of the root of the globe.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Where the script takes the canvas helpers.
const CANVAS_SLOT: &str = "__CANVAS__";

/// What tells the script the globe goes away.
const CLOSE: &str = "close";

/// One canvas for the whole globe, found under the root the selector
/// finds. It is drawn again only when something changes what it shows: a
/// turn, a drag, a spin, a word that fades, a new size or a new theme.
/// The first message builds it: `["build", map, languages, places,
/// startIndex]`. Then it takes `["live", isPlaying]`, `["turn", index]`
/// and `close`. The script runs in the page, since Dioxus desktop and
/// mobile run Rust outside the webview, and it follows the pointer on the
/// canvas itself.
const GLOBE: &str = r#"
await new Promise(requestAnimationFrame);
const root = document.querySelector(`__SELECTOR__`);
const canvas = root?.querySelector("canvas");
if (!canvas) {
  return;
}
__CANVAS__
const NO_LANGUAGE = -1;
const TAU = Math.PI * 2;
const HALF_TURN_DEG = 180;
const FULL_TURN_DEG = 360;
const RIM_PX = 2;
const BODY_ALPHA = 0.04;
const DOT_STEPS = 5;
const DOT_RIM_PX = 0.7;
const DOT_FRONT_PX = 1.2;
const DOT_RIM_ALPHA = 0.1;
const DOT_FRONT_ALPHA = 0.34;
const MAX_WORDS = 8;
const WORD_PX = 13;
const PICKED_WORD_PX = 15;
const WORD_WEIGHT = 500;
const WORD_PAD_PX = 3;
const WORD_GAP_PX = 4;
const WORD_FADE_FROM = 0.3;
const WORD_FADE_TO = 0.6;
const WORD_FADE_MS = 220;
const MIN_ALPHA = 0.01;
const PICKED_PASS = 0;
const SHOWN_PASS = 1;
const NEW_PASS = 2;
const PASSES = [PICKED_PASS, SHOWN_PASS, NEW_PASS];
const NO_INK = { left: 0, right: 0, ascent: 0, descent: 0 };
const TURN_MS = 950;
const ALREADY_THERE = 0.01;
const MAX_LATITUDE = 70;
const MOMENTUM_DECAY_MS = 420;
const HELD_STILL_MS = 80;
const MIN_SPIN = 0.002;
const MAX_SPIN = 0.6;
const MAX_STEP_MS = 50;

function degreesOf(radians) {
  return (radians * HALF_TURN_DEG) / Math.PI;
}

function radiansOf(degrees) {
  return (degrees * Math.PI) / HALF_TURN_DEG;
}

function nearestAngleOf(target, current) {
  const difference = target - current;
  const turns = Math.round(difference / FULL_TURN_DEG);
  const wrapped = difference - FULL_TURN_DEG * turns;
  return current + wrapped;
}

function shareOfStep(step) {
  return (step + 0.5) / DOT_STEPS;
}

function dotRadiusOf(step) {
  const share = shareOfStep(step);
  return DOT_RIM_PX + (DOT_FRONT_PX - DOT_RIM_PX) * share;
}

function dotAlphaOf(step) {
  const share = shareOfStep(step);
  return DOT_RIM_ALPHA + (DOT_FRONT_ALPHA - DOT_RIM_ALPHA) * share;
}

const DOT_STEP_INDEXES = Array.from({ length: DOT_STEPS }, (_, step) => step);
const DOT_RADII = DOT_STEP_INDEXES.map(dotRadiusOf);
const DOT_ALPHAS = DOT_STEP_INDEXES.map(dotAlphaOf);

function mapRunsOf() {
  const matches = DOTTED_MAP_PATH.matchAll(/M([\d.]+) ([\d.]+)h(\d+)/g);
  const runs = [];
  for (const match of matches) {
    runs.push({
      column: Number(match[1]),
      line: Number(match[2]),
      length: Number(match[3]),
    });
  }
  return runs;
}

function longitudeOf(column) {
  const share = column / DOTTED_MAP_WIDTH;
  return DOTTED_MAP_BOUNDS.lngMin + share * LONGITUDE_SPAN;
}

function latitudeOf(line) {
  const share = line / DOTTED_MAP_HEIGHT;
  return DOTTED_MAP_BOUNDS.latMax - share * LATITUDE_SPAN;
}

function vectorOf(latitudeDeg, longitudeDeg) {
  const latitude = radiansOf(latitudeDeg);
  const longitude = radiansOf(longitudeDeg);
  const ring = Math.cos(latitude);
  return {
    east: ring * Math.sin(longitude),
    north: Math.sin(latitude),
    front: ring * Math.cos(longitude),
  };
}

function landOf() {
  const vectors = [];
  for (const run of mapRunsOf()) {
    const latitude = latitudeOf(run.line);
    for (let step = 0; step <= run.length; step += 1) {
      const longitude = longitudeOf(run.column + step);
      vectors.push(vectorOf(latitude, longitude));
    }
  }
  const count = vectors.length;
  const land = {
    count,
    east: new Float32Array(count),
    north: new Float32Array(count),
    front: new Float32Array(count),
  };
  vectors.forEach((vector, index) => {
    land.east[index] = vector.east;
    land.north[index] = vector.north;
    land.front[index] = vector.front;
  });
  return land;
}

function wordsOf(languages, places) {
  const spoken = languages.map(([greeting, centre], index) => ({
    text: greeting,
    place: vectorOf(centre[0], centre[1]),
    language: index,
  }));
  const written = places.map(([greeting, location]) => ({
    text: greeting,
    place: vectorOf(location[0], location[1]),
    language: NO_LANGUAGE,
  }));
  return [...spoken, ...written];
}

function blankFrameOf() {
  return {
    x: 0,
    y: 0,
    facing: 0,
    emphasis: 0,
    size: WORD_PX,
    box: { left: 0, top: 0, right: 0, bottom: 0 },
    isPlaced: false,
  };
}

function fontOf(sizePx, family) {
  return `${WORD_WEIGHT} ${sizePx}px ${family}`;
}

function inkOf(state, text) {
  const known = state.inks.get(text);
  if (known) {
    return known;
  }
  const { pen } = state;
  if (!pen) {
    return NO_INK;
  }
  pen.font = fontOf(WORD_PX, state.family);
  pen.textAlign = "center";
  pen.textBaseline = "alphabetic";
  const metrics = pen.measureText(text);
  const ink = {
    left: metrics.actualBoundingBoxLeft,
    right: metrics.actualBoundingBoxRight,
    ascent: metrics.actualBoundingBoxAscent,
    descent: metrics.actualBoundingBoxDescent,
  };
  state.inks.set(text, ink);
  return ink;
}

function ink(state) {
  const { canvas } = state;
  state.family = getComputedStyle(canvas).fontFamily;
  state.dotColor = tokenOf(canvas, "--foreground");
  state.wordColor = tokenOf(canvas, "--muted-foreground");
  state.litColor = tokenOf(canvas, "--primary-ink");
  state.inks.clear();
}

function measure(state) {
  const { canvas } = state;
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  const shortSide = Math.min(width, height);
  const radius = shortSide / 2 - RIM_PX;
  state.width = width;
  state.height = height;
  state.centreX = width / 2;
  state.centreY = height / 2;
  state.radius = Math.max(radius, 0);
  state.pen = penOf(canvas, width, height);
}

function facingOf(state) {
  const longitude = radiansOf(state.longitude);
  const latitude = radiansOf(state.latitude);
  return {
    sinLongitude: Math.sin(longitude),
    cosLongitude: Math.cos(longitude),
    sinLatitude: Math.sin(latitude),
    cosLatitude: Math.cos(latitude),
  };
}

function see(facing, east, north, front, seen) {
  const turnedFront = east * facing.sinLongitude + front * facing.cosLongitude;
  seen.across = east * facing.cosLongitude - front * facing.sinLongitude;
  seen.up = north * facing.cosLatitude - turnedFront * facing.sinLatitude;
  seen.depth = north * facing.sinLatitude + turnedFront * facing.cosLatitude;
}

function lightOf(state, language) {
  if (language === NO_LANGUAGE) {
    return 0;
  }
  if (language === state.lit) {
    return state.glow;
  }
  if (language === state.fading) {
    return 1 - state.glow;
  }
  return 0;
}

function rampOf(from, to, value) {
  const progress = (value - from) / (to - from);
  const atLeast = Math.max(0, progress);
  const bounded = Math.min(1, atLeast);
  const squared = bounded * bounded;
  const easing = 3 - 2 * bounded;
  return squared * easing;
}

function frameWord(state, index, facing, seen) {
  const word = state.words[index];
  const frame = state.frames[index];
  const { place } = word;
  see(facing, place.east, place.north, place.front, seen);
  const emphasis = lightOf(state, word.language);
  const sizeGap = PICKED_WORD_PX - WORD_PX;
  const size = WORD_PX + sizeGap * emphasis;
  const scale = size / WORD_PX;
  const wordInk = inkOf(state, word.text);
  const halfHeight = ((wordInk.ascent + wordInk.descent) * scale) / 2;
  const reachLeft = wordInk.left * scale + WORD_PAD_PX;
  const reachRight = wordInk.right * scale + WORD_PAD_PX;
  const reachUp = halfHeight + WORD_PAD_PX;
  const x = state.centreX + seen.across * state.radius;
  const y = state.centreY - seen.up * state.radius;
  frame.x = x;
  frame.y = y;
  frame.facing = rampOf(WORD_FADE_FROM, WORD_FADE_TO, seen.depth);
  frame.emphasis = emphasis;
  frame.size = size;
  frame.isPlaced = false;
  frame.box.left = x - reachLeft;
  frame.box.right = x + reachRight;
  frame.box.top = y - reachUp;
  frame.box.bottom = y + reachUp;
}

function isWithinDisk(state, x, y) {
  const across = x - state.centreX;
  const down = y - state.centreY;
  const reach = state.radius - 1;
  const distanceSquared = across * across + down * down;
  return distanceSquared <= reach * reach;
}

function isInsideDisk(state, box) {
  const isTopLeftIn = isWithinDisk(state, box.left, box.top);
  const isTopRightIn = isWithinDisk(state, box.right, box.top);
  const isBottomLeftIn = isWithinDisk(state, box.left, box.bottom);
  const isBottomRightIn = isWithinDisk(state, box.right, box.bottom);
  const isTopIn = isTopLeftIn && isTopRightIn;
  const isBottomIn = isBottomLeftIn && isBottomRightIn;
  return isTopIn && isBottomIn;
}

function boxesOverlap(first, second) {
  const isLeftOf = first.right + WORD_GAP_PX <= second.left;
  const isRightOf = second.right + WORD_GAP_PX <= first.left;
  const isAbove = first.bottom + WORD_GAP_PX <= second.top;
  const isBelow = second.bottom + WORD_GAP_PX <= first.top;
  const isApartAcross = isLeftOf || isRightOf;
  const isApartDown = isAbove || isBelow;
  return !isApartAcross && !isApartDown;
}

function passOf(state, index) {
  const word = state.words[index];
  const isPicked = word.language === state.lit;
  if (isPicked) {
    return PICKED_PASS;
  }
  const isShown = state.shown[index] > 0.5;
  if (isShown) {
    return SHOWN_PASS;
  }
  return NEW_PASS;
}

function isInTheWay(state, otherIndex, isNewcomer) {
  const other = state.frames[otherIndex];
  const isVisible = state.shown[otherIndex] > MIN_ALPHA;
  const isLeaving = isNewcomer && isVisible;
  return other.isPlaced || isLeaving;
}

function collides(state, index, isNewcomer) {
  const { box } = state.frames[index];
  return state.frames.some((other, otherIndex) => {
    if (otherIndex === index) {
      return false;
    }
    if (!isInTheWay(state, otherIndex, isNewcomer)) {
      return false;
    }
    return boxesOverlap(other.box, box);
  });
}

function fits(state, index, placedCount) {
  const frame = state.frames[index];
  const hasRoom = placedCount < MAX_WORDS;
  const isFacing = frame.facing > 0;
  if (!hasRoom || !isFacing) {
    return false;
  }
  if (!isInsideDisk(state, frame.box)) {
    return false;
  }
  const isNewcomer = passOf(state, index) === NEW_PASS;
  return !collides(state, index, isNewcomer);
}

function placeWords(state) {
  let placedCount = 0;
  for (const pass of PASSES) {
    state.frames.forEach((frame, index) => {
      const isItsPass = passOf(state, index) === pass;
      if (!isItsPass) {
        return;
      }
      if (fits(state, index, placedCount)) {
        frame.isPlaced = true;
        placedCount += 1;
      }
    });
  }
}

function movedTowards(current, target, step) {
  if (current < target) {
    const raised = current + step;
    return Math.min(target, raised);
  }
  const lowered = current - step;
  return Math.max(target, lowered);
}

function fadeWords(state, elapsed) {
  const step = elapsed / WORD_FADE_MS;
  let isSettled = true;
  state.frames.forEach((frame, index) => {
    const target = Number(frame.isPlaced);
    let next = target;
    if (state.isLive) {
      next = movedTowards(state.shown[index], target, step);
    }
    state.shown[index] = next;
    if (next !== target) {
      isSettled = false;
    }
  });
  return isSettled;
}

function wordAlphaOf(state, index) {
  const frame = state.frames[index];
  return state.shown[index] * frame.facing;
}

function stepOfDepth(depth) {
  const step = Math.floor(depth * DOT_STEPS);
  return Math.min(DOT_STEPS - 1, step);
}

function drawDots(state, pen, facing, seen) {
  const { land } = state;
  const layers = DOT_STEP_INDEXES.map(() => new Path2D());
  for (let index = 0; index < land.count; index += 1) {
    see(facing, land.east[index], land.north[index], land.front[index], seen);
    if (seen.depth <= 0) {
      continue;
    }
    const step = stepOfDepth(seen.depth);
    const dotRadius = DOT_RADII[step];
    const x = state.centreX + seen.across * state.radius;
    const y = state.centreY - seen.up * state.radius;
    const layer = layers[step];
    layer.moveTo(x + dotRadius, y);
    layer.arc(x, y, dotRadius, 0, TAU);
  }
  pen.fillStyle = state.dotColor;
  layers.forEach((layer, step) => {
    pen.globalAlpha = DOT_ALPHAS[step];
    pen.fill(layer);
  });
}

function clearUnderWords(state, pen) {
  pen.globalCompositeOperation = "destination-out";
  pen.fillStyle = state.dotColor;
  state.frames.forEach((frame, index) => {
    const alpha = wordAlphaOf(state, index);
    if (alpha < MIN_ALPHA) {
      return;
    }
    const { box } = frame;
    const width = box.right - box.left;
    const height = box.bottom - box.top;
    pen.globalAlpha = alpha;
    pen.fillRect(box.left, box.top, width, height);
  });
  pen.globalCompositeOperation = "source-over";
}

function drawBody(state, pen) {
  pen.globalCompositeOperation = "destination-over";
  pen.globalAlpha = BODY_ALPHA;
  pen.fillStyle = state.dotColor;
  pen.beginPath();
  pen.arc(state.centreX, state.centreY, state.radius, 0, TAU);
  pen.fill();
  pen.globalCompositeOperation = "source-over";
}

function writeWord(pen, text, x, y, color, alpha) {
  if (alpha < MIN_ALPHA) {
    return;
  }
  pen.globalAlpha = alpha;
  pen.fillStyle = color;
  pen.fillText(text, x, y);
}

function drawWords(state, pen) {
  pen.textAlign = "center";
  pen.textBaseline = "alphabetic";
  state.frames.forEach((frame, index) => {
    const alpha = wordAlphaOf(state, index);
    if (alpha < MIN_ALPHA) {
      return;
    }
    const { text } = state.words[index];
    const wordInk = inkOf(state, text);
    const scale = frame.size / WORD_PX;
    const lift = ((wordInk.ascent - wordInk.descent) * scale) / 2;
    const baseline = frame.y + lift;
    const quietAlpha = alpha * (1 - frame.emphasis);
    const litAlpha = alpha * frame.emphasis;
    pen.font = fontOf(frame.size, state.family);
    writeWord(pen, text, frame.x, baseline, state.wordColor, quietAlpha);
    writeWord(pen, text, frame.x, baseline, state.litColor, litAlpha);
  });
}

function paint(state, pen, facing, seen) {
  pen.clearRect(0, 0, state.width, state.height);
  drawDots(state, pen, facing, seen);
  clearUnderWords(state, pen);
  drawBody(state, pen);
  drawWords(state, pen);
  pen.globalAlpha = 1;
}

function render(state) {
  const { pen } = state;
  const hasRoom = state.radius > 0;
  if (!pen || !hasRoom) {
    return;
  }
  const now = performance.now();
  const sinceLast = now - state.lastDrawAt;
  const elapsed = Math.min(sinceLast, MAX_STEP_MS);
  const facing = facingOf(state);
  const seen = { across: 0, up: 0, depth: 0 };
  state.lastDrawAt = now;
  state.frames.forEach((_, index) => frameWord(state, index, facing, seen));
  placeWords(state);
  state.areWordsSettled = fadeWords(state, elapsed);
  paint(state, pen, facing, seen);
}

function easedOf(progress) {
  if (progress < 0.5) {
    return 4 * progress ** 3;
  }
  const left = 2 - 2 * progress;
  return 1 - left ** 3 / 2;
}

function boundedLatitudeOf(latitude) {
  const atLeast = Math.max(-MAX_LATITUDE, latitude);
  return Math.min(MAX_LATITUDE, atLeast);
}

function boundedSpinOf(spin) {
  const atLeast = Math.max(-MAX_SPIN, spin);
  return Math.min(MAX_SPIN, atLeast);
}

function isSpinning(state) {
  const speed = Math.hypot(state.spinLongitude, state.spinLatitude);
  return speed > MIN_SPIN;
}

function stopSpin(state) {
  state.spinLongitude = 0;
  state.spinLatitude = 0;
}

function endLight(state) {
  state.glow = 1;
  state.fading = NO_LANGUAGE;
}

function arrive(state, turn) {
  state.longitude = turn.toLongitude;
  state.latitude = turn.toLatitude;
  state.turn = null;
  endLight(state);
}

function stepTurn(state, turn, now) {
  const progress = (now - turn.startedAt) / TURN_MS;
  if (progress >= 1) {
    arrive(state, turn);
    return;
  }
  const eased = easedOf(progress);
  const longitudeGap = turn.toLongitude - turn.fromLongitude;
  const latitudeGap = turn.toLatitude - turn.fromLatitude;
  state.longitude = turn.fromLongitude + longitudeGap * eased;
  state.latitude = turn.fromLatitude + latitudeGap * eased;
  state.glow = eased;
}

function stepSpin(state, elapsed) {
  const decay = Math.exp(-elapsed / MOMENTUM_DECAY_MS);
  const latitude = state.latitude + state.spinLatitude * elapsed;
  state.longitude += state.spinLongitude * elapsed;
  state.latitude = boundedLatitudeOf(latitude);
  state.spinLongitude *= decay;
  state.spinLatitude *= decay;
}

function step(state, now, elapsed) {
  if (state.turn) {
    stepTurn(state, state.turn, now);
    return;
  }
  stepSpin(state, elapsed);
}

function isAtRest(state) {
  const isTurning = state.turn !== null;
  const isHeld = state.grabbedBy !== null;
  const isCoasting = !isHeld && isSpinning(state);
  const isMoving = isTurning || isCoasting;
  return !isMoving && state.areWordsSettled;
}

function tick(state, now) {
  const sinceLast = now - state.lastTick;
  const elapsed = Math.min(sinceLast, MAX_STEP_MS);
  const isHeld = state.grabbedBy !== null;
  state.lastTick = now;
  if (!isHeld) {
    step(state, now, elapsed);
  }
  render(state);
  if (!isAtRest(state)) {
    state.frame = requestAnimationFrame((next) => tick(state, next));
    return;
  }
  state.frame = 0;
  if (!isHeld) {
    stopSpin(state);
  }
}

function wake(state) {
  const isAwake = state.frame !== 0;
  if (!state.isLive || isAwake) {
    return;
  }
  state.lastTick = performance.now();
  state.frame = requestAnimationFrame((now) => tick(state, now));
}

function sleep(state) {
  cancelAnimationFrame(state.frame);
  state.frame = 0;
}

function renderAndFollow(state) {
  render(state);
  if (!isAtRest(state)) {
    wake(state);
  }
}

function settle(state) {
  sleep(state);
  if (state.turn) {
    arrive(state, state.turn);
  }
  stopSpin(state);
  render(state);
}

function turnTo(state, index) {
  const place = state.centres[index];
  if (!place) {
    return;
  }
  const toLongitude = nearestAngleOf(place[1], state.longitude);
  const toLatitude = boundedLatitudeOf(place[0]);
  const longitudeGap = Math.abs(toLongitude - state.longitude);
  const latitudeGap = Math.abs(toLatitude - state.latitude);
  const isThere = longitudeGap + latitudeGap < ALREADY_THERE;
  const isSameLanguage = index === state.lit;
  if (isSameLanguage && isThere) {
    return;
  }
  if (!isSameLanguage) {
    state.fading = state.lit;
    state.lit = index;
    state.glow = 0;
  }
  stopSpin(state);
  state.turn = {
    fromLongitude: state.longitude,
    fromLatitude: state.latitude,
    toLongitude,
    toLatitude,
    startedAt: performance.now(),
  };
  if (!state.isLive) {
    settle(state);
    return;
  }
  wake(state);
}

function grab(state, event) {
  const isMainButton = event.button === 0;
  const isFree = state.grabbedBy === null;
  if (!isMainButton || !isFree) {
    return;
  }
  sleep(state);
  stopSpin(state);
  endLight(state);
  state.turn = null;
  state.grabbedBy = event.pointerId;
  state.lastX = event.clientX;
  state.lastY = event.clientY;
  state.lastMoveAt = event.timeStamp;
  state.canvas.setPointerCapture(event.pointerId);
  renderAndFollow(state);
}

function drag(state, event) {
  if (event.pointerId !== state.grabbedBy) {
    return;
  }
  const radius = Math.max(state.radius, 1);
  const degreesPerPixel = degreesOf(1 / radius);
  const sinceLast = event.timeStamp - state.lastMoveAt;
  const elapsed = Math.max(sinceLast, 1);
  const turned = (state.lastX - event.clientX) * degreesPerPixel;
  const tilted = (event.clientY - state.lastY) * degreesPerPixel;
  const spinLongitude = boundedSpinOf(turned / elapsed);
  const spinLatitude = boundedSpinOf(tilted / elapsed);
  state.longitude += turned;
  state.latitude = boundedLatitudeOf(state.latitude + tilted);
  state.spinLongitude = state.spinLongitude * 0.5 + spinLongitude * 0.5;
  state.spinLatitude = state.spinLatitude * 0.5 + spinLatitude * 0.5;
  state.lastX = event.clientX;
  state.lastY = event.clientY;
  state.lastMoveAt = event.timeStamp;
  renderAndFollow(state);
}

function release(state, event) {
  if (event.pointerId !== state.grabbedBy) {
    return;
  }
  const stillFor = event.timeStamp - state.lastMoveAt;
  const wasHeldStill = stillFor > HELD_STILL_MS;
  state.grabbedBy = null;
  if (wasHeldStill || !state.isLive) {
    stopSpin(state);
    renderAndFollow(state);
    return;
  }
  wake(state);
}

function setLive(state, isLive) {
  state.isLive = isLive;
  if (isLive) {
    return;
  }
  settle(state);
}

function refit(state) {
  measure(state);
  renderAndFollow(state);
}

function reink(state) {
  ink(state);
  renderAndFollow(state);
}

function createWordGlobe(canvas, languages, places, startIndex) {
  const centres = languages.map(([, centre]) => centre);
  const start = centres[startIndex] ?? [0, 0];
  const words = wordsOf(languages, places);
  const state = {
    canvas,
    pen: null,
    width: 0,
    height: 0,
    centreX: 0,
    centreY: 0,
    radius: 0,
    land: landOf(),
    words,
    frames: words.map(() => blankFrameOf()),
    shown: new Float32Array(words.length),
    areWordsSettled: true,
    inks: new Map(),
    centres,
    family: "",
    dotColor: "",
    wordColor: "",
    litColor: "",
    longitude: start[1],
    latitude: boundedLatitudeOf(start[0]),
    turn: null,
    lit: startIndex,
    fading: NO_LANGUAGE,
    glow: 1,
    spinLongitude: 0,
    spinLatitude: 0,
    grabbedBy: null,
    lastX: 0,
    lastY: 0,
    lastMoveAt: 0,
    isLive: false,
    frame: 0,
    lastTick: 0,
    lastDrawAt: 0,
  };

  ink(state);
  refit(state);
  const sizeObserver = new ResizeObserver(() => refit(state));
  sizeObserver.observe(canvas);
  const stopWatching = watchTheme(() => reink(state));

  return {
    turnTo: (index) => turnTo(state, index),
    setLive: (isLive) => setLive(state, isLive),
    grab: (event) => grab(state, event),
    drag: (event) => drag(state, event),
    release: (event) => release(state, event),
    dispose() {
      sleep(state);
      sizeObserver.disconnect();
      stopWatching();
    },
  };
}

const first = await dioxus.recv();
if (first === "close") {
  return;
}
const [, map, languages, places, startIndex] = first;
const [DOTTED_MAP_PATH, DOTTED_MAP_WIDTH, DOTTED_MAP_HEIGHT, bounds] = map;
const [lngMin, lngMax, latMin, latMax] = bounds;
const DOTTED_MAP_BOUNDS = { lngMin, lngMax, latMin, latMax };
const LONGITUDE_SPAN = DOTTED_MAP_BOUNDS.lngMax - DOTTED_MAP_BOUNDS.lngMin;
const LATITUDE_SPAN = DOTTED_MAP_BOUNDS.latMax - DOTTED_MAP_BOUNDS.latMin;
const globe = createWordGlobe(canvas, languages, places, startIndex);
const onDown = (event) => globe.grab(event);
const onMove = (event) => globe.drag(event);
const onUp = (event) => globe.release(event);
canvas.addEventListener("pointerdown", onDown);
canvas.addEventListener("pointermove", onMove);
canvas.addEventListener("pointerup", onUp);
canvas.addEventListener("pointercancel", onUp);
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [kind, value] = message;
  if (kind === "live") {
    globe.setLive(value);
  }
  if (kind === "turn") {
    globe.turnTo(value);
  }
}
canvas.removeEventListener("pointerdown", onDown);
canvas.removeEventListener("pointermove", onMove);
canvas.removeEventListener("pointerup", onUp);
canvas.removeEventListener("pointercancel", onUp);
globe.dispose();
"#;

fn globe_script_of(selector: &str) -> String {
    let script = GLOBE.replace(SELECTOR_SLOT, selector);
    script.replace(CANVAS_SLOT, CANVAS_JS)
}

fn map_of() -> MapSource {
    let bounds = [
        DOTTED_MAP_BOUNDS.lng_min,
        DOTTED_MAP_BOUNDS.lng_max,
        DOTTED_MAP_BOUNDS.lat_min,
        DOTTED_MAP_BOUNDS.lat_max,
    ];
    (DOTTED_MAP_PATH, DOTTED_MAP_WIDTH, DOTTED_MAP_HEIGHT, bounds)
}

fn spoken_of(language: &HelloLanguage) -> GreetingAt {
    (language.greeting, language.centre)
}

fn written_of(place: &HelloPlace) -> GreetingAt {
    (place.greeting, place.location)
}

/// The message that builds the globe, the language at `start_index`
/// picked.
fn build_of(start_index: usize) -> BuildMessage {
    let languages = LANGUAGES.iter().map(spoken_of).collect();
    let places = PLACES.iter().map(written_of).collect();
    ("build", map_of(), languages, places, start_index)
}

/// The script, unless the globe has not started it or has gone.
fn running_of(script: CopyValue<Option<Eval>>) -> Option<Eval> {
    let held = script.try_peek().ok()?;
    *held
}

/// Tells the running script whether the globe plays and which language is
/// picked, each when it changed since it was last told.
fn tell(script: CopyValue<Option<Eval>>, mut told: CopyValue<Option<Told>>, now: Told) {
    let Some(running) = running_of(script) else {
        return;
    };
    let last = *told.peek();
    let was_playing = last.map(|before| before.is_playing);
    let had_index = last.map(|before| before.index);
    if was_playing != Some(now.is_playing) {
        let _ = running.send(("live", now.is_playing));
    }
    if had_index != Some(now.index) {
        let _ = running.send(("turn", now.index));
    }
    told.set(Some(now));
}

fn language_of(index: usize) -> &'static HelloLanguage {
    &LANGUAGES[index]
}

/// The row of the language with `tag`, or the first one.
fn index_of(tag: &str) -> usize {
    let found = LANGUAGES.iter().position(|language| language.tag == tag);
    found.unwrap_or(0)
}

fn direction_of(language: &HelloLanguage) -> &'static str {
    if language.is_right_to_left {
        return "rtl";
    }
    "ltr"
}

/// The greeting of the picked language, rising in once the one before has
/// left.
#[component]
fn Greeting(language: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let shown = language_of(language);
    rsx! {
        p {
            lang: shown.tag,
            dir: direction_of(shown),
            class: "text-left text-4xl leading-[1.4] font-semibold",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{shown.greeting}"
        }
    }
}

/// A globe of dotted land with a greeting where each language is written,
/// the picked one lit and turned to the front. It turns to a language when
/// it is picked, and turns by hand, coasting when let go. The page script
/// draws it.
#[component]
fn HelloGlobe(
    /// The tag of the language that is picked.
    tag: String,
    on_tag_change: EventHandler<String>,
) -> Element {
    let play = use_scene_play();
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let told = use_hook(|| CopyValue::new(None::<Told>));
    let index = index_of(&tag);
    let start_index = use_hook(|| index);
    use_drop(move || {
        let Some(running) = running_of(script) else {
            return;
        };
        let _ = running.send(CLOSE);
    });
    let has_mounted = play.mark().is_some();
    let is_started = script.peek().is_some();
    if has_mounted && !is_started {
        let source = globe_script_of(&play.selector());
        let started = document::eval(&source);
        let _ = started.send(build_of(start_index));
        let mut kept = script;
        kept.set(Some(started));
    }
    let now = Told {
        is_playing: play.is_playing,
        index,
    };
    tell(script, told, now);
    let greeting_list = use_presence_list(&[index], |row: &usize| *row, PresenceMode::Wait);
    let greeting_rows = greeting_list.rows();
    let presence_motion = rise_presence_of(play.is_still);
    let language = language_of(index);
    let pressed = vec![language.tag.to_string()];
    let pick = move |pressed: Vec<String>| {
        let next = pressed.into_iter().next();
        let Some(next) = next else {
            return;
        };
        on_tag_change.call(next);
    };
    rsx! {
        div {
            class: "@container w-full max-w-[36rem]",
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            div { class: "flex flex-col items-center gap-4 @lg:flex-row @lg:gap-6",
                div { class: "relative aspect-square w-full max-w-72 shrink-0 @lg:w-60",
                    canvas {
                        "aria-hidden": "true",
                        class: "absolute inset-0 size-full cursor-grab touch-pan-y active:cursor-grabbing",
                    }
                }
                div { class: "flex w-full min-w-0 flex-1 flex-col gap-3",
                    div { class: "flex min-h-[4.75rem] flex-col justify-end gap-1",
                        for row in greeting_rows {
                            Greeting {
                                key: "{row.key}",
                                language: row.item,
                                presence: row.presence,
                                motion: presence_motion,
                            }
                        }
                        p { class: "text-muted-foreground text-xs",
                            "{language.name}, {language.script} script"
                        }
                    }
                    ToggleGroup {
                        aria_label: "Language",
                        value: pressed,
                        on_value_change: pick,
                        travel: true,
                        size: ToggleSize::Sm,
                        class: "grid w-full grid-cols-2 gap-0.5",
                        for item in LANGUAGES.iter() {
                            ToggleGroupItem {
                                key: "{item.tag}",
                                value: item.tag,
                                class: "min-w-0 justify-start gap-1.5 px-2 text-xs",
                                span { lang: item.tag, "{item.endonym}" }
                                span { class: "text-muted-foreground truncate font-normal",
                                    "{item.name}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

static LANGUAGES: [HelloLanguage; 10] = [
    HelloLanguage {
        tag: "en",
        name: "English",
        endonym: "English",
        script: "Latin",
        greeting: "Hello",
        is_right_to_left: false,
        centre: [39.0, -98.0],
    },
    HelloLanguage {
        tag: "ru",
        name: "Russian",
        endonym: "Русский",
        script: "Cyrillic",
        greeting: "Привет",
        is_right_to_left: false,
        centre: [58.0, 70.0],
    },
    HelloLanguage {
        tag: "ar",
        name: "Arabic",
        endonym: "العربية",
        script: "Arabic",
        greeting: "مرحبا",
        is_right_to_left: true,
        centre: [26.0, 38.0],
    },
    HelloLanguage {
        tag: "hi",
        name: "Hindi",
        endonym: "हिन्दी",
        script: "Devanagari",
        greeting: "नमस्ते",
        is_right_to_left: false,
        centre: [22.0, 79.0],
    },
    HelloLanguage {
        tag: "zh",
        name: "Chinese",
        endonym: "中文",
        script: "Han",
        greeting: "你好",
        is_right_to_left: false,
        centre: [34.0, 105.0],
    },
    HelloLanguage {
        tag: "ja",
        name: "Japanese",
        endonym: "日本語",
        script: "Kana",
        greeting: "こんにちは",
        is_right_to_left: false,
        centre: [37.0, 138.0],
    },
    HelloLanguage {
        tag: "ko",
        name: "Korean",
        endonym: "한국어",
        script: "Hangul",
        greeting: "안녕하세요",
        is_right_to_left: false,
        centre: [37.0, 127.5],
    },
    HelloLanguage {
        tag: "el",
        name: "Greek",
        endonym: "Ελληνικά",
        script: "Greek",
        greeting: "Γεια σου",
        is_right_to_left: false,
        centre: [38.5, 23.5],
    },
    HelloLanguage {
        tag: "he",
        name: "Hebrew",
        endonym: "עברית",
        script: "Hebrew",
        greeting: "שלום",
        is_right_to_left: true,
        centre: [31.5, 35.0],
    },
    HelloLanguage {
        tag: "th",
        name: "Thai",
        endonym: "ไทย",
        script: "Thai",
        greeting: "สวัสดี",
        is_right_to_left: false,
        centre: [15.0, 101.0],
    },
];

static PLACES: [HelloPlace; 23] = [
    HelloPlace {
        greeting: "Hola",
        location: [23.6, -102.5],
    },
    HelloPlace {
        greeting: "Bonjour",
        location: [50.0, -72.0],
    },
    HelloPlace {
        greeting: "Hola",
        location: [4.5, -74.0],
    },
    HelloPlace {
        greeting: "Hola",
        location: [-34.0, -64.0],
    },
    HelloPlace {
        greeting: "Olá",
        location: [-10.0, -52.0],
    },
    HelloPlace {
        greeting: "Aloha",
        location: [20.8, -156.3],
    },
    HelloPlace {
        greeting: "Hola",
        location: [40.0, -3.7],
    },
    HelloPlace {
        greeting: "Bonjour",
        location: [46.6, 2.4],
    },
    HelloPlace {
        greeting: "Hallo",
        location: [51.2, 10.4],
    },
    HelloPlace {
        greeting: "Hej",
        location: [62.0, 15.0],
    },
    HelloPlace {
        greeting: "Привіт",
        location: [49.0, 31.5],
    },
    HelloPlace {
        greeting: "Merhaba",
        location: [39.0, 35.0],
    },
    HelloPlace {
        greeting: "مرحبا",
        location: [31.8, -7.0],
    },
    HelloPlace {
        greeting: "Sannu",
        location: [12.0, 8.5],
    },
    HelloPlace {
        greeting: "Habari",
        location: [-3.4, 36.0],
    },
    HelloPlace {
        greeting: "Sawubona",
        location: [-28.5, 30.5],
    },
    HelloPlace {
        greeting: "سلام",
        location: [32.5, 54.0],
    },
    HelloPlace {
        greeting: "Привет",
        location: [62.0, 125.0],
    },
    HelloPlace {
        greeting: "Xin chào",
        location: [16.0, 107.8],
    },
    HelloPlace {
        greeting: "Kumusta",
        location: [12.9, 122.0],
    },
    HelloPlace {
        greeting: "Halo",
        location: [-2.5, 118.0],
    },
    HelloPlace {
        greeting: "Hello",
        location: [-25.0, 134.0],
    },
    HelloPlace {
        greeting: "Kia ora",
        location: [-41.0, 174.0],
    },
];

const START_TAG: &str = "en";

const TOUR: [&str; 5] = ["ja", "ar", "hi", "ru", "el"];

const TOUR_HOLD_MS: f64 = 3200.0;

fn announcement_of(tag: &str) -> String {
    let found = LANGUAGES.iter().find(|item| item.tag == tag);
    let Some(language) = found else {
        return String::new();
    };
    format!("{}: {}", language.name, language.greeting)
}

fn tour_step_of(mut tag: Signal<String>, stop: &'static str) -> AutoplayStep {
    AutoplayStep::new(TOUR_HOLD_MS, move || tag.set(stop.to_string()))
}

/// A globe that says hello in the language picked under it, touring a few
/// languages while nobody takes over.
#[component]
pub fn Illustration12() -> Element {
    let mut tag = use_signal(|| START_TAG.to_string());
    let steps: Vec<AutoplayStep> = TOUR
        .into_iter()
        .map(|stop| tour_step_of(tag, stop))
        .collect();
    let options = AutoplayOptions::new()
        .loop_after(TOUR_HOLD_MS)
        .on_reset(move || tag.set(START_TAG.to_string()));
    let autoplay = use_autoplay(steps, options);
    let current = tag();
    let announcement = announcement_of(&current);
    let message = spoken_unless(autoplay.is_autoplaying(), &announcement).to_string();
    rsx! {
        div {
            class: "flex w-full justify-center",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            HelloGlobe {
                tag: current,
                on_tag_change: move |next: String| tag.set(next),
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
