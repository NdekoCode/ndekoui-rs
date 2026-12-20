use dioxus::document::Eval;
use dioxus::prelude::*;

use self::parts::use_hover::use_hover;
use self::parts::use_play_while_seen::use_play_while_seen;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::segments::{Segment, Segments};

/// A word, or an icon drawn from one SVG path in a square of `size` units,
/// as an icon of 24 by 24 is. `label` says what the icon shows, read by
/// screen readers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum GlyphShape {
    Word {
        text: &'static str,
    },
    Icon {
        path: &'static str,
        size: f64,
        label: &'static str,
    },
}

/// What the art was last told: its shape, whether it plays, and whether it
/// rests on still frames.
type Told = (GlyphShape, bool, bool);

/// Where the script takes the selector of the art.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// What tells the script the art goes away.
const CLOSE: &str = "close";

const ART_CLASS: &str = "relative aspect-[2/1] w-full";

const OVERLAY_CLASS: &str = "selection:bg-primary/20 absolute inset-0 flex items-center justify-center leading-none font-semibold whitespace-nowrap text-transparent selection:text-transparent forced-colors:text-[color:CanvasText]";

const WORD_CANVAS_CLASS: &str = "text-foreground absolute inset-0 size-full forced-colors:hidden";

const ICON_CANVAS_CLASS: &str = "text-foreground absolute inset-0 size-full";

/// Draws the art in the box the selector finds, on its canvas, and keeps
/// the readable word over it the size of the drawn one. It owns every
/// frame: it asks for frames only while it plays, thirty a second while
/// something moves and twenty while it only shimmers, none off screen;
/// under reduced motion it draws a still frame on each change. The pointer
/// over the box lights the characters near it and a press sends a ripple.
/// It takes `["state", kind, body, size, isPlaying, isStill]`, where the
/// body is the word or the icon's path, `["point", across, down]` and
/// `["ripple", across, down]` in shares of the art, `["release"]` and
/// `close`. The script runs in the page, since Dioxus desktop and mobile
/// run Rust outside the webview.
const ART: &str = r#"
await new Promise(requestAnimationFrame);
const box = document.querySelector(`__SELECTOR__`);
if (!box) {
  return;
}
const canvas = box.querySelector("canvas");
const overlay = box.querySelector("span");
if (!canvas || !overlay) {
  return;
}
const DEFAULT_RAMP = "·:-=+*#%@";
const CELL_W = 8;
const CELL_H = 12;
const GLYPH_FONT_PX = 11;
const GLYPH_FONT = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
const MAX_PIXEL_RATIO = 2;
const WORD_HEIGHT_SHARE = 0.78;
const WORD_WIDTH_SHARE = 0.9;
const ICON_SHARE = 0.86;
const COVERED_FROM = 0.3;
const LIGHT_ACROSS = -Math.SQRT1_2;
const LIGHT_DOWN = -Math.SQRT1_2;
const SLOPE_GAIN = 6;
const FLAT_LIGHT = 0.55;
const SHIMMER = 0.08;
const SHIMMER_HERTZ = 0.22;
const SWEEP_PERIOD_S = 5.5;
const SWEEP_GAIN = 0.32;
const SWEEP_WIDTH = 0.09;
const POINTER_REACH_PX = 70;
const POINTER_GAIN = 0.55;
const RIPPLE_SPEED_PX_S = 260;
const RIPPLE_WIDTH_PX = 18;
const RIPPLE_GAIN = 0.6;
const RIPPLE_LIFE_MS = 1300;
const MORPH_MS = 760;
const MORPH_SWEEP_MS = 260;
const GHOST_FADE_MS = 320;
const BUSY_FRAME_MS = 33;
const IDLE_FRAME_MS = 50;
const POINTER_SETTLED_MS = 400;
const TAU = Math.PI * 2;

function noiseAt(index, seed) {
  const angle = index * 12.9898 + seed * 78.233;
  const sine = Math.sin(angle) * 43758.5453;
  return sine - Math.floor(sine);
}

function pixelRatioOf() {
  const screenRatio = window.devicePixelRatio || 1;
  return Math.min(screenRatio, MAX_PIXEL_RATIO);
}

function clampUnit(value) {
  const atLeast = Math.max(0, value);
  return Math.min(1, atLeast);
}

function smoothStep(from, to, value) {
  const progress = clampUnit((value - from) / (to - from));
  return progress * progress * (3 - 2 * progress);
}

function easeInOut(progress) {
  if (progress < 0.5) {
    return 4 * progress * progress * progress;
  }
  const fromEnd = -2 * progress + 2;
  return 1 - (fromEnd * fromEnd * fromEnd) / 2;
}

function shapeKeyOf(shape) {
  if (shape.kind === "word") {
    return `word:${shape.text}`;
  }
  return `icon:${shape.size}:${shape.path}`;
}

function layoutOf(width, height) {
  const cols = Math.max(1, Math.floor(width / CELL_W));
  const rows = Math.max(1, Math.floor(height / CELL_H));
  const originX = (width - cols * CELL_W) / 2;
  const originY = (height - rows * CELL_H) / 2;
  return { width, height, cols, rows, originX, originY };
}

function drawWord(pen, text, width, height, family) {
  const tallest = height * WORD_HEIGHT_SHARE;
  pen.font = `600 ${tallest}px ${family}`;
  const measured = pen.measureText(text).width;
  const room = width * WORD_WIDTH_SHARE;
  let size = tallest;
  if (measured > room) {
    size = (tallest * room) / measured;
  }
  pen.font = `600 ${size}px ${family}`;
  pen.textAlign = "center";
  pen.textBaseline = "middle";
  pen.fillText(text, width / 2, height / 2);
  return size;
}

function drawIcon(pen, path, size, width, height) {
  const side = Math.min(width, height) * ICON_SHARE;
  const scale = side / size;
  const left = (width - side) / 2;
  const top = (height - side) / 2;
  pen.setTransform(scale, 0, 0, scale, left, top);
  pen.fill(new Path2D(path));
}

function coverageOf(shape, layout, family) {
  const width = layout.cols * CELL_W;
  const height = layout.rows * CELL_H;
  const coverage = new Float32Array(layout.cols * layout.rows);
  const sketch = document.createElement("canvas");
  sketch.width = width;
  sketch.height = height;
  const pen = sketch.getContext("2d", { willReadFrequently: true });
  if (!pen) {
    return { coverage, wordSize: 0 };
  }
  pen.fillStyle = "black";
  let wordSize = 0;
  if (shape.kind === "word") {
    wordSize = drawWord(pen, shape.text, width, height, family);
  }
  if (shape.kind === "icon") {
    drawIcon(pen, shape.path, shape.size, width, height);
  }
  const pixels = pen.getImageData(0, 0, width, height).data;
  const samplesAcross = 4;
  const samplesDown = 4;
  const sampleCount = samplesAcross * samplesDown;
  for (let row = 0; row < layout.rows; row += 1) {
    for (let col = 0; col < layout.cols; col += 1) {
      let total = 0;
      for (let down = 0; down < samplesDown; down += 1) {
        const y = Math.floor(row * CELL_H + ((down + 0.5) * CELL_H) / samplesDown);
        for (let across = 0; across < samplesAcross; across += 1) {
          const x = Math.floor(col * CELL_W + ((across + 0.5) * CELL_W) / samplesAcross);
          const alphaIndex = (y * width + x) * 4 + 3;
          total += pixels[alphaIndex];
        }
      }
      coverage[row * layout.cols + col] = total / (sampleCount * 255);
    }
  }
  return { coverage, wordSize };
}

function coverageAt(coverage, layout, col, row) {
  const boundedCol = Math.min(layout.cols - 1, Math.max(0, col));
  const boundedRow = Math.min(layout.rows - 1, Math.max(0, row));
  return coverage[boundedRow * layout.cols + boundedCol];
}

function softened(coverage, layout) {
  const soft = new Float32Array(coverage.length);
  for (let row = 0; row < layout.rows; row += 1) {
    for (let col = 0; col < layout.cols; col += 1) {
      let total = 0;
      for (let down = -1; down <= 1; down += 1) {
        for (let across = -1; across <= 1; across += 1) {
          total += coverageAt(coverage, layout, col + across, row + down);
        }
      }
      soft[row * layout.cols + col] = total / 9;
    }
  }
  return soft;
}

function fieldOf(coverage, layout) {
  const hill = softened(softened(coverage, layout), layout);
  const cells = [];
  const brightness = [];
  for (let col = 0; col < layout.cols; col += 1) {
    for (let row = 0; row < layout.rows; row += 1) {
      const index = row * layout.cols + col;
      const covered = coverage[index];
      if (covered < COVERED_FROM) {
        continue;
      }
      const left = coverageAt(hill, layout, col - 1, row);
      const right = coverageAt(hill, layout, col + 1, row);
      const above = coverageAt(hill, layout, col, row - 1);
      const below = coverageAt(hill, layout, col, row + 1);
      const slopeAcross = (right - left) / (2 * CELL_W);
      const slopeDown = (below - above) / (2 * CELL_H);
      const facing = -(slopeAcross * LIGHT_ACROSS + slopeDown * LIGHT_DOWN);
      const lit = clampUnit(FLAT_LIGHT + facing * SLOPE_GAIN * CELL_W);
      const edgeSoftening = 0.75 + 0.25 * covered;
      cells.push(index);
      brightness.push(lit * edgeSoftening);
    }
  }
  return { cells, brightness };
}

function emptySwarm(count) {
  return {
    count,
    fromX: new Float32Array(count),
    fromY: new Float32Array(count),
    fromLight: new Float32Array(count),
    toX: new Float32Array(count),
    toY: new Float32Array(count),
    toLight: new Float32Array(count),
    delay: new Float32Array(count),
    phase: new Float32Array(count),
  };
}

function emptyGhosts(count) {
  return {
    count,
    x: new Float32Array(count),
    y: new Float32Array(count),
    light: new Float32Array(count),
  };
}

function cellLeftOf(layout, cell) {
  const col = cell % layout.cols;
  return layout.originX + col * CELL_W;
}

function cellTopOf(layout, cell) {
  const row = Math.floor(cell / layout.cols);
  return layout.originY + row * CELL_H;
}

function travelOf(swarm, index, sinceMorph) {
  const started = sinceMorph - swarm.delay[index];
  const progress = clampUnit(started / MORPH_MS);
  return easeInOut(progress);
}

function settledSwarmOf(field, layout) {
  const count = field.cells.length;
  const swarm = emptySwarm(count);
  for (let index = 0; index < count; index += 1) {
    const cell = field.cells[index];
    const x = cellLeftOf(layout, cell);
    const y = cellTopOf(layout, cell);
    const light = field.brightness[index];
    swarm.fromX[index] = x;
    swarm.toX[index] = x;
    swarm.fromY[index] = y;
    swarm.toY[index] = y;
    swarm.fromLight[index] = light;
    swarm.toLight[index] = light;
    swarm.phase[index] = noiseAt(index, 7) * TAU;
  }
  return swarm;
}

function standingOf(swarm, sinceMorph) {
  const x = new Float32Array(swarm.count);
  const y = new Float32Array(swarm.count);
  const light = new Float32Array(swarm.count);
  const order = [];
  for (let index = 0; index < swarm.count; index += 1) {
    const travel = travelOf(swarm, index, sinceMorph);
    x[index] = swarm.fromX[index] + (swarm.toX[index] - swarm.fromX[index]) * travel;
    y[index] = swarm.fromY[index] + (swarm.toY[index] - swarm.fromY[index]) * travel;
    light[index] =
      swarm.fromLight[index] + (swarm.toLight[index] - swarm.fromLight[index]) * travel;
    order.push(index);
  }
  order.sort((first, second) => {
    const across = x[first] - x[second];
    if (across !== 0) {
      return across;
    }
    return y[first] - y[second];
  });
  return { x, y, light, order };
}

function morphedSwarmOf(current, sinceMorph, field, layout) {
  const count = field.cells.length;
  const swarm = emptySwarm(count);
  const standing = standingOf(current, sinceMorph);
  const oldCount = current.count;
  const isTaken = new Uint8Array(oldCount);
  for (let index = 0; index < count; index += 1) {
    const cell = field.cells[index];
    const toX = cellLeftOf(layout, cell);
    const toY = cellTopOf(layout, cell);
    const toLight = field.brightness[index];
    swarm.toX[index] = toX;
    swarm.toY[index] = toY;
    swarm.toLight[index] = toLight;
    swarm.phase[index] = noiseAt(index, 7) * TAU;
    swarm.delay[index] = (toX / Math.max(1, layout.width)) * MORPH_SWEEP_MS;
    if (oldCount === 0) {
      swarm.fromX[index] = toX;
      swarm.fromY[index] = toY;
      continue;
    }
    const share = Math.floor((index * oldCount) / count);
    const source = standing.order[share];
    isTaken[source] = 1;
    swarm.fromX[index] = standing.x[source];
    swarm.fromY[index] = standing.y[source];
    swarm.fromLight[index] = standing.light[source];
  }
  const leftOver = [];
  for (let index = 0; index < oldCount; index += 1) {
    if (isTaken[index] === 0) {
      leftOver.push(index);
    }
  }
  const ghosts = emptyGhosts(leftOver.length);
  leftOver.forEach((source, index) => {
    ghosts.x[index] = standing.x[source];
    ghosts.y[index] = standing.y[source];
    ghosts.light[index] = standing.light[source];
  });
  return { swarm, ghosts };
}

function atlasOf(glyphs, ink, lit) {
  const ratio = pixelRatioOf();
  const cellWidth = CELL_W * ratio;
  const cellHeight = CELL_H * ratio;
  const atlasCanvas = document.createElement("canvas");
  atlasCanvas.width = Math.ceil(glyphs.length * cellWidth);
  atlasCanvas.height = Math.ceil(2 * cellHeight);
  const pen = atlasCanvas.getContext("2d");
  if (!pen) {
    return null;
  }
  pen.font = `500 ${GLYPH_FONT_PX * ratio}px ${GLYPH_FONT}`;
  pen.textAlign = "center";
  pen.textBaseline = "middle";
  glyphs.forEach((glyph, index) => {
    const x = index * cellWidth + cellWidth / 2;
    pen.fillStyle = ink;
    pen.fillText(glyph, x, cellHeight / 2);
    pen.fillStyle = lit;
    pen.fillText(glyph, x, cellHeight + cellHeight / 2);
  });
  return { canvas: atlasCanvas, glyphCount: glyphs.length, ratio };
}

function inkOf(element) {
  const styles = getComputedStyle(element);
  const lit = styles.getPropertyValue("--primary").trim();
  return { ink: styles.color, lit: lit || styles.color };
}

function watchTheme(onChange) {
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["class", "style", "data-theme"],
  });
  return () => observer.disconnect();
}

function sweepAt(seconds, x, y, layout) {
  const cycle = (seconds % SWEEP_PERIOD_S) / SWEEP_PERIOD_S;
  const centre = cycle * 1.6 - 0.3;
  const across = x / Math.max(1, layout.width);
  const down = y / Math.max(1, layout.height);
  const diagonal = (across + down) / 2;
  const gap = (diagonal - centre) / SWEEP_WIDTH;
  return SWEEP_GAIN * Math.exp(-gap * gap);
}

function pointerGlowAt(pointer, x, y) {
  if (!pointer) {
    return 0;
  }
  const distance = Math.hypot(x - pointer.x, y - pointer.y);
  const nearness = Math.max(0, 1 - distance / POINTER_REACH_PX);
  return POINTER_GAIN * nearness * nearness;
}

function rippleAt(ripples, now, x, y) {
  let total = 0;
  for (const ripple of ripples) {
    const age = now - ripple.startedAt;
    const reach = (age / 1000) * RIPPLE_SPEED_PX_S;
    const distance = Math.hypot(x - ripple.x, y - ripple.y);
    const gap = (distance - reach) / RIPPLE_WIDTH_PX;
    const fading = 1 - age / RIPPLE_LIFE_MS;
    total += RIPPLE_GAIN * Math.exp(-gap * gap) * Math.max(0, fading);
  }
  return total;
}

function drawGlyph(pen, atlas, light, alphaScale, x, y) {
  const bounded = clampUnit(light);
  const glyph = Math.min(atlas.glyphCount - 1, Math.floor(bounded * atlas.glyphCount));
  const alpha = (0.3 + 0.7 * bounded) * alphaScale;
  const litShare = smoothStep(0.7, 0.95, bounded);
  const inkAlpha = alpha * (1 - litShare);
  const litAlpha = alpha * litShare;
  const sourceWidth = CELL_W * atlas.ratio;
  const sourceHeight = CELL_H * atlas.ratio;
  const sourceX = glyph * sourceWidth;
  if (inkAlpha > 0.02) {
    pen.globalAlpha = inkAlpha;
    pen.drawImage(atlas.canvas, sourceX, 0, sourceWidth, sourceHeight, x, y, CELL_W, CELL_H);
  }
  if (litAlpha > 0.02) {
    pen.globalAlpha = litAlpha;
    pen.drawImage(
      atlas.canvas,
      sourceX,
      sourceHeight,
      sourceWidth,
      sourceHeight,
      x,
      y,
      CELL_W,
      CELL_H
    );
  }
}

function frameWaitOf(isBusy) {
  if (isBusy) {
    return BUSY_FRAME_MS;
  }
  return IDLE_FRAME_MS;
}

function overlayFontOf(shape, size) {
  if (shape.kind === "word") {
    return `${Math.round(size * 100) / 100}px`;
  }
  return "";
}

function createGlyphEngine(firstShape, isStill, firstPlaying) {
  const glyphs = Array.from(DEFAULT_RAMP);
  const ripples = [];
  let shape = firstShape;
  let shapeKey = shapeKeyOf(shape);
  let isPlaying = firstPlaying;
  let layout = layoutOf(box.clientWidth, box.clientHeight);
  let backingRatio = pixelRatioOf();
  let swarm = emptySwarm(0);
  let ghosts = emptyGhosts(0);
  let atlas = null;
  let pointer = null;
  let morphAt = Number.NEGATIVE_INFINITY;
  let ghostsAt = Number.NEGATIVE_INFINITY;
  let shimmerSeconds = 0;
  let lastFrameAt = 0;
  let frame = 0;
  let timer;
  const pen = canvas.getContext("2d");

  function rebuildAtlas() {
    const colours = inkOf(canvas);
    atlas = atlasOf(glyphs, colours.ink, colours.lit);
  }

  function sizeCanvas() {
    backingRatio = pixelRatioOf();
    const width = Math.round(layout.width * backingRatio);
    const height = Math.round(layout.height * backingRatio);
    if (canvas.width !== width) {
      canvas.width = width;
    }
    if (canvas.height !== height) {
      canvas.height = height;
    }
  }

  function fieldForShape() {
    const family = getComputedStyle(box).fontFamily;
    const drawn = coverageOf(shape, layout, family);
    overlay.style.fontSize = overlayFontOf(shape, drawn.wordSize);
    return fieldOf(drawn.coverage, layout);
  }

  function settle() {
    swarm = settledSwarmOf(fieldForShape(), layout);
    ghosts = emptyGhosts(0);
    morphAt = Number.NEGATIVE_INFINITY;
  }

  function isMorphing(now) {
    const sinceMorph = now - morphAt;
    return sinceMorph < MORPH_MS + MORPH_SWEEP_MS;
  }

  function dropOldRipples(now) {
    for (let index = ripples.length - 1; index >= 0; index -= 1) {
      const age = now - ripples[index].startedAt;
      if (age > RIPPLE_LIFE_MS) {
        ripples.splice(index, 1);
      }
    }
  }

  function isBusyAt(now) {
    const isPointerMoving = pointer !== null && now - pointer.movedAt < POINTER_SETTLED_MS;
    const hasRipples = ripples.length > 0;
    return isMorphing(now) || hasRipples || isPointerMoving;
  }

  function drawGhosts(context, glyphAtlas, now) {
    const fading = 1 - (now - ghostsAt) / GHOST_FADE_MS;
    if (fading <= 0) {
      ghosts = emptyGhosts(0);
      return;
    }
    for (let index = 0; index < ghosts.count; index += 1) {
      drawGlyph(context, glyphAtlas, ghosts.light[index], fading, ghosts.x[index], ghosts.y[index]);
    }
  }

  function draw(now) {
    if (!pen || !atlas) {
      return;
    }
    pen.setTransform(backingRatio, 0, 0, backingRatio, 0, 0);
    pen.clearRect(0, 0, layout.width, layout.height);
    dropOldRipples(now);
    drawGhosts(pen, atlas, now);
    const sinceMorph = now - morphAt;
    const isMoving = !isStill;
    for (let index = 0; index < swarm.count; index += 1) {
      const travel = travelOf(swarm, index, sinceMorph);
      const x = swarm.fromX[index] + (swarm.toX[index] - swarm.fromX[index]) * travel;
      const y = swarm.fromY[index] + (swarm.toY[index] - swarm.fromY[index]) * travel;
      let light =
        swarm.fromLight[index] + (swarm.toLight[index] - swarm.fromLight[index]) * travel;
      light += pointerGlowAt(pointer, x + CELL_W / 2, y + CELL_H / 2);
      if (isMoving) {
        const wave = Math.sin(shimmerSeconds * SHIMMER_HERTZ * TAU + swarm.phase[index]);
        light += SHIMMER * wave;
        light += sweepAt(shimmerSeconds, x, y, layout);
        light += rippleAt(ripples, now, x + CELL_W / 2, y + CELL_H / 2);
      }
      drawGlyph(pen, atlas, light, 1, x, y);
    }
    pen.globalAlpha = 1;
  }

  function clearPending() {
    cancelAnimationFrame(frame);
    clearTimeout(timer);
    frame = 0;
    timer = undefined;
  }

  function askForFrame() {
    timer = undefined;
    frame = requestAnimationFrame(tick);
  }

  function scheduleIn(wait) {
    clearTimeout(timer);
    timer = setTimeout(askForFrame, wait);
  }

  function tick(now) {
    frame = 0;
    const elapsed = Math.max(0, now - lastFrameAt);
    lastFrameAt = now;
    shimmerSeconds += Math.min(elapsed, 100) / 1000;
    draw(now);
    if (!isPlaying) {
      return;
    }
    scheduleIn(frameWaitOf(isBusyAt(now)));
  }

  function start() {
    clearPending();
    lastFrameAt = performance.now();
    frame = requestAnimationFrame(tick);
  }

  function wake() {
    if (frame !== 0) {
      return;
    }
    const sinceFrame = performance.now() - lastFrameAt;
    const wait = Math.max(0, BUSY_FRAME_MS - sinceFrame);
    scheduleIn(wait);
  }

  function relayout() {
    layout = layoutOf(box.clientWidth, box.clientHeight);
    sizeCanvas();
    rebuildAtlas();
    settle();
    wake();
  }

  function setShape(next) {
    const nextKey = shapeKeyOf(next);
    if (nextKey === shapeKey) {
      return;
    }
    shape = next;
    shapeKey = nextKey;
    if (isStill) {
      settle();
      wake();
      return;
    }
    const now = performance.now();
    const morphed = morphedSwarmOf(swarm, now - morphAt, fieldForShape(), layout);
    swarm = morphed.swarm;
    ghosts = morphed.ghosts;
    morphAt = now;
    ghostsAt = now;
    wake();
  }

  function setPlaying(next) {
    if (next === isPlaying) {
      return;
    }
    isPlaying = next;
    if (next) {
      start();
      return;
    }
    clearPending();
  }

  function pointAt(x, y) {
    pointer = { x, y, movedAt: performance.now() };
    wake();
  }

  function release() {
    pointer = null;
    wake();
  }

  function ripple(x, y) {
    if (isStill) {
      return;
    }
    ripples.push({ x, y, startedAt: performance.now() });
    wake();
  }

  const resizer = new ResizeObserver(relayout);
  resizer.observe(box);
  const stopWatchingTheme = watchTheme(() => {
    rebuildAtlas();
    wake();
  });
  relayout();

  function dispose() {
    clearPending();
    resizer.disconnect();
    stopWatchingTheme();
  }

  return { setShape, setPlaying, pointAt, release, ripple, dispose };
}

function shapeOf(kind, body, size) {
  if (kind === "word") {
    return { kind, text: body };
  }
  return { kind, path: body, size };
}

let engine = null;
let isStill = null;

function follow(shape, isPlaying, nextStill) {
  const isSameEngine = engine !== null && nextStill === isStill;
  if (isSameEngine) {
    engine.setShape(shape);
    engine.setPlaying(isPlaying);
    return;
  }
  engine?.dispose();
  isStill = nextStill;
  engine = createGlyphEngine(shape, isStill, isPlaying);
}

function pointFromEvent(event) {
  if (event.pointerType === "touch") {
    return;
  }
  const bounds = box.getBoundingClientRect();
  engine?.pointAt(event.clientX - bounds.left, event.clientY - bounds.top);
}

function rippleFromPress(event) {
  const bounds = box.getBoundingClientRect();
  engine?.ripple(event.clientX - bounds.left, event.clientY - bounds.top);
}

function releasePointer() {
  engine?.release();
}

box.addEventListener("pointermove", pointFromEvent);
box.addEventListener("pointerleave", releasePointer);
box.addEventListener("pointerdown", rippleFromPress);
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [kind, first, second, third, fourth, fifth] = message;
  if (kind === "state") {
    follow(shapeOf(first, second, third), fourth, fifth);
    continue;
  }
  if (kind === "point") {
    engine?.pointAt(first * box.clientWidth, second * box.clientHeight);
    continue;
  }
  if (kind === "ripple") {
    engine?.ripple(first * box.clientWidth, second * box.clientHeight);
    continue;
  }
  releasePointer();
}
box.removeEventListener("pointermove", pointFromEvent);
box.removeEventListener("pointerleave", releasePointer);
box.removeEventListener("pointerdown", rippleFromPress);
engine?.dispose();
"#;

fn kind_of(shape: GlyphShape) -> &'static str {
    match shape {
        GlyphShape::Word { .. } => "word",
        GlyphShape::Icon { .. } => "icon",
    }
}

/// The word, or the path of the icon.
fn body_of(shape: GlyphShape) -> &'static str {
    match shape {
        GlyphShape::Word { text } => text,
        GlyphShape::Icon { path, .. } => path,
    }
}

fn size_of(shape: GlyphShape) -> f64 {
    let GlyphShape::Icon { size, .. } = shape else {
        return 0.0;
    };
    size
}

fn role_of(shape: GlyphShape) -> Option<&'static str> {
    let GlyphShape::Icon { .. } = shape else {
        return None;
    };
    Some("img")
}

fn label_of(shape: GlyphShape) -> Option<&'static str> {
    let GlyphShape::Icon { label, .. } = shape else {
        return None;
    };
    Some(label)
}

fn word_of(shape: GlyphShape) -> &'static str {
    let GlyphShape::Word { text } = shape else {
        return "";
    };
    text
}

fn canvas_class_of(shape: GlyphShape) -> &'static str {
    let GlyphShape::Word { .. } = shape else {
        return ICON_CANVAS_CLASS;
    };
    WORD_CANVAS_CLASS
}

/// Lights the art from outside, for a demonstration: React's imperative
/// handle. It holds the script that draws the art while it shows.
#[derive(Clone, Copy, PartialEq)]
struct GlyphArtHandle {
    script: CopyValue<Option<Eval>>,
}

impl GlyphArtHandle {
    /// The script, unless the art has not started it or has gone.
    fn running(&self) -> Option<Eval> {
        let script = self.script.try_peek().ok()?;
        *script
    }

    /// Lights the characters around a point given in shares of the art, as
    /// a pointer there would.
    fn point_at(&self, across: f64, down: f64) {
        let Some(running) = self.running() else {
            return;
        };
        let _ = running.send(("point", across, down));
    }

    fn release(&self) {
        let Some(running) = self.running() else {
            return;
        };
        let _ = running.send(("release",));
    }

    /// Sends a ripple from a point given in shares of the art.
    fn ripple(&self, across: f64, down: f64) {
        let Some(running) = self.running() else {
            return;
        };
        let _ = running.send(("ripple", across, down));
    }
}

/// A handle for the art, kept for the life of the component.
fn use_glyph_art_handle() -> GlyphArtHandle {
    let script = use_hook(|| CopyValue::new(None));
    GlyphArtHandle { script }
}

/// Tells the running script the shape and whether the art plays or rests,
/// when any of them changed since it was last told.
fn tell(handle: GlyphArtHandle, mut told: CopyValue<Option<Told>>, now: Told) {
    let Some(running) = handle.running() else {
        return;
    };
    let last = *told.peek();
    if last == Some(now) {
        return;
    }
    let (shape, is_playing, is_still) = now;
    let message = (
        "state",
        kind_of(shape),
        body_of(shape),
        size_of(shape),
        is_playing,
        is_still,
    );
    let _ = running.send(message);
    told.set(Some(now));
}

/// A word or an icon drawn in characters on one canvas, lit from the top
/// left: slopes that face the light take dense characters in the brand
/// ink, slopes in shade take faint ones, and a band of light crosses it
/// now and then. A new shape sends the characters travelling to their new
/// cells; the pointer lights the characters near it and a press sends a
/// ripple. A word stays in the page as text that can be selected and read;
/// an icon is read by its label. The page script draws it.
#[component]
fn GlyphArt(shape: GlyphShape, handle: GlyphArtHandle) -> Element {
    let seen = use_play_while_seen();
    let told = use_hook(|| CopyValue::new(None::<Told>));
    use_drop(move || {
        let Some(running) = handle.running() else {
            return;
        };
        let _ = running.send(CLOSE);
    });
    let has_mounted = seen.mark().is_some();
    let is_started = handle.running().is_some();
    if has_mounted && !is_started {
        let selector = seen.selector();
        let source = ART.replace(SELECTOR_SLOT, &selector);
        let started = document::eval(&source);
        let mut kept = handle.script;
        kept.set(Some(started));
    }
    tell(handle, told, (shape, seen.is_playing, seen.is_still));
    let word = word_of(shape);
    rsx! {
        div {
            role: role_of(shape),
            aria_label: label_of(shape),
            class: ART_CLASS,
            "data-ndekoui-seen": seen.mark(),
            onmounted: move |event| seen.on_mounted(event),
            canvas { "aria-hidden": "true", class: canvas_class_of(shape) }
            span { class: OVERLAY_CLASS, "{word}" }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ShapeChoice {
    Word,
    Bolt,
    Drop,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum GlyphBeat {
    Shape(ShapeChoice),
    Ripple { across: f64, down: f64 },
    Point { across: f64, down: f64 },
    Release,
}

const WORD_SHAPE: GlyphShape = GlyphShape::Word { text: "Light" };

const BOLT_SHAPE: GlyphShape = GlyphShape::Icon {
    path: "M13.2 1.8 4.6 13.4h6.1l-1.9 8.8 9.6-12.6h-6.3l1.1-7.8Z",
    size: 24.0,
    label: "A lightning bolt drawn in characters",
};

const DROP_SHAPE: GlyphShape = GlyphShape::Icon {
    path: "M12 2.5c4 4.8 6.5 8 6.5 11.5a6.5 6.5 0 0 1-13 0C5.5 10.5 8 7.3 12 2.5Z",
    size: 24.0,
    label: "A water drop drawn in characters",
};

fn shape_of(choice: ShapeChoice) -> GlyphShape {
    match choice {
        ShapeChoice::Word => WORD_SHAPE,
        ShapeChoice::Bolt => BOLT_SHAPE,
        ShapeChoice::Drop => DROP_SHAPE,
    }
}

fn value_of(choice: ShapeChoice) -> String {
    match choice {
        ShapeChoice::Word => "word".to_string(),
        ShapeChoice::Bolt => "bolt".to_string(),
        ShapeChoice::Drop => "drop".to_string(),
    }
}

fn choice_of(value: &str) -> ShapeChoice {
    match value {
        "bolt" => ShapeChoice::Bolt,
        "drop" => ShapeChoice::Drop,
        _ => ShapeChoice::Word,
    }
}

fn choices() -> Vec<Segment> {
    vec![
        Segment::new("word", "Word"),
        Segment::new("bolt", "Bolt"),
        Segment::new("drop", "Drop"),
    ]
}

/// A pointer passing across the middle of the art from left to right.
const PASS: [f64; 6] = [0.18, 0.3, 0.42, 0.54, 0.66, 0.78];

const PASS_STEP_MS: f64 = 110.0;

const LOOP_AFTER_MS: f64 = 2200.0;

fn glyph_beats() -> Vec<(f64, GlyphBeat)> {
    let mut beats = vec![
        (
            1600.0,
            GlyphBeat::Ripple {
                across: 0.32,
                down: 0.45,
            },
        ),
        (2400.0, GlyphBeat::Shape(ShapeChoice::Bolt)),
        (
            2200.0,
            GlyphBeat::Point {
                across: 0.06,
                down: 0.5,
            },
        ),
    ];
    for across in PASS {
        beats.push((PASS_STEP_MS, GlyphBeat::Point { across, down: 0.5 }));
    }
    beats.push((300.0, GlyphBeat::Release));
    beats.push((1600.0, GlyphBeat::Shape(ShapeChoice::Drop)));
    beats.push((
        2000.0,
        GlyphBeat::Ripple {
            across: 0.5,
            down: 0.62,
        },
    ));
    beats.push((2400.0, GlyphBeat::Shape(ShapeChoice::Word)));
    beats
}

fn play_beat(beat: GlyphBeat, mut choice: Signal<ShapeChoice>, art: GlyphArtHandle) {
    match beat {
        GlyphBeat::Shape(shape) => choice.set(shape),
        GlyphBeat::Ripple { across, down } => art.ripple(across, down),
        GlyphBeat::Point { across, down } => art.point_at(across, down),
        GlyphBeat::Release => art.release(),
    }
}

/// A word, a bolt and a drop drawn in characters that travel from one
/// shape to the next, lit by the pointer and rippled by a press. It shows
/// itself while nobody points at it.
#[component]
pub fn TextEffect04() -> Element {
    let mut choice = use_signal(|| ShapeChoice::Word);
    let art = use_glyph_art_handle();
    let hover = use_hover();
    let mut steps = Vec::new();
    for (after, beat) in glyph_beats() {
        steps.push(AutoplayStep::new(after, move || {
            play_beat(beat, choice, art)
        }));
    }
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || choice.set(ShapeChoice::Word))
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    // A light the demonstration's pointer left on the art goes out once a
    // person takes over.
    use_effect(move || {
        let autoplaying = autoplay.is_autoplaying();
        let hovered = hover.is_hovered();
        let is_demo_stopped = !autoplaying && !hovered;
        if is_demo_stopped {
            art.release();
        }
    });
    let current = choice();
    rsx! {
        div {
            class: "flex w-full max-w-[36rem] flex-col items-center gap-4",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            div {
                class: "w-full",
                onpointerenter: move |event| hover.starts(event),
                onpointerleave: move |_| hover.ends(),
                GlyphArt { shape: shape_of(current), handle: art }
            }
            Segments {
                value: value_of(current),
                segments: choices(),
                on_value_change: move |value: String| choice.set(choice_of(&value)),
                label: "Shape",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
