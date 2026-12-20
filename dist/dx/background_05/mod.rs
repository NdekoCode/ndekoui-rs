use dioxus::prelude::*;

use self::parts::demo_band::{BandAlign, DemoBand};
use self::parts::hue::DEFAULT_HUE;
use self::parts::math::MATH_JS;
use self::parts::seeded::SEEDED_JS;
use self::parts::stage_canvas::StageCanvas;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::demonstration::{PRESS_LEAD_MS, pressed_solid_of, use_press};
use crate::components::button::Button;

const DEFAULT_SQUARE: f64 = 4.0;

const DEFAULT_GAP: f64 = 4.0;

/// A square outside the word never gets darker than this: the grid stays a
/// texture behind text.
const DEFAULT_CEILING: f64 = 0.3;

/// Where the scene takes its options, as one object.
const OPTIONS_SLOT: &str = "__OPTIONS__";

/// The scene method that sets the word.
const SET_WORD: &str = "setWord";

/// The squares, as page JavaScript that builds the scene and gives it
/// back, after `MATH_JS` and `SEEDED_JS`.
///
/// Squares flicker under a low ceiling, a few at a time: each picks a new
/// level and eases there, and only the squares in the middle of a flicker
/// are drawn. A word is drawn as text on a sheet one pixel a square, in the
/// face the canvas inherits, and the squares it inks sit higher, so it
/// reads by opacity alone. The first word is there at once; a later word
/// surfaces, each square at its own moment. The still picture shows the
/// grid at rest, the word in it. `setWord(word)` sets the word.
const FLICKER_SCENE_JS: &str = r#"
const WORD_FLOOR = 0.55;
const WORD_CEILING = 0.9;
const FLICKER_MS = 520;
const FLICKER_RATE = 0.04;
const WORD_SPREAD_MS = 700;
const WORD_HEIGHT_SHARE = 0.44;
const WORD_WIDTH_SHARE = 0.86;
const WORD_WEIGHT = 600;
const INK_THRESHOLD = 110;
const ALPHA_OFFSET = 3;
const CHANNELS = 4;
const FAINT = 0.004;
const SEED = 20261112;
const NO_INKS = { hue: "transparent", line: "transparent" };
function wholePixelsOf(length) {
  const rounded = Math.round(length);
  return Math.max(1, rounded);
}
function gridOf({ size, gap, maxOpacity, wordAt }) {
  const square = wholePixelsOf(size);
  const space = wholePixelsOf(gap);
  const halfSpace = space / 2;
  return {
    square,
    gap: space,
    pitch: square + space,
    bleed: Math.min(1, halfSpace),
    ceiling: clamp(maxOpacity, 0, 1),
    wordAt: clamp(wordAt, 0, 1),
    isStill: false,
    inks: NO_INKS,
    family: "sans-serif",
    columns: 0,
    rows: 0,
    offsetX: 0,
    offsetY: 0,
    level: new Float32Array(0),
    from: new Float32Array(0),
    to: new Float32Array(0),
    startsAt: new Float64Array(0),
    isBusy: new Uint8Array(0),
    busy: new Int32Array(0),
    busyCount: 0,
    isWord: new Uint8Array(0),
    word: "",
    hasShownWord: false,
    owed: 0,
    random: randomOf(SEED),
  };
}
function levelFor(grid, index) {
  const roll = grid.random();
  const isInWord = grid.isWord[index] === 1;
  if (isInWord) {
    const span = WORD_CEILING - WORD_FLOOR;
    const lift = roll * span;
    return WORD_FLOOR + lift;
  }
  const dim = roll * roll;
  return dim * grid.ceiling;
}
function fontOf(grid, pixels) {
  return `${WORD_WEIGHT} ${pixels}px ${grid.family}`;
}
function readWord(grid) {
  const { columns, rows, word } = grid;
  const count = columns * rows;
  const mask = new Uint8Array(count);
  const hasNoWord = word === "";
  if (hasNoWord || count === 0) {
    return mask;
  }
  const sheet = document.createElement("canvas");
  sheet.width = columns;
  sheet.height = rows;
  const pen = sheet.getContext("2d");
  if (!pen) {
    return mask;
  }
  const tallest = rows * WORD_HEIGHT_SHARE;
  const widest = columns * WORD_WIDTH_SHARE;
  const centreX = columns / 2;
  const centreY = rows * grid.wordAt;
  pen.font = fontOf(grid, tallest);
  const measured = pen.measureText(word).width;
  const width = Math.max(1, measured);
  const room = widest / width;
  const fit = Math.min(1, room);
  const fitted = tallest * fit;
  pen.font = fontOf(grid, fitted);
  pen.textAlign = "center";
  pen.textBaseline = "middle";
  pen.fillText(word, centreX, centreY);
  const pixels = pen.getImageData(0, 0, columns, rows).data;
  for (let index = 0; index < count; index += 1) {
    const firstChannel = index * CHANNELS;
    const alphaAt = firstChannel + ALPHA_OFFSET;
    const hasInk = pixels[alphaAt] > INK_THRESHOLD;
    mask[index] = Number(hasInk);
  }
  return mask;
}
function beginFlicker(grid, index, startsAt) {
  grid.from[index] = grid.level[index];
  grid.to[index] = levelFor(grid, index);
  grid.startsAt[index] = startsAt;
  const isListed = grid.isBusy[index] === 1;
  if (isListed) {
    return;
  }
  grid.isBusy[index] = 1;
  grid.busy[grid.busyCount] = index;
  grid.busyCount += 1;
}
function settleLevels(grid) {
  for (let index = 0; index < grid.level.length; index += 1) {
    grid.level[index] = levelFor(grid, index);
  }
  grid.busyCount = 0;
  grid.isBusy.fill(0);
}
function takeWord(grid, now) {
  const mask = readWord(grid);
  const isAtOnce = grid.isStill || !grid.hasShownWord;
  grid.hasShownWord = true;
  for (let index = 0; index < mask.length; index += 1) {
    const hasChanged = mask[index] !== grid.isWord[index];
    grid.isWord[index] = mask[index];
    if (hasChanged && isAtOnce) {
      grid.level[index] = levelFor(grid, index);
    }
    if (hasChanged && !isAtOnce) {
      const delay = grid.random() * WORD_SPREAD_MS;
      const startsAt = now + delay;
      beginFlicker(grid, index, startsAt);
    }
  }
}
function countAlong(length, grid) {
  const roomy = length + grid.gap;
  const count = Math.floor(roomy / grid.pitch);
  return Math.max(0, count);
}
function offsetOf(length, count, grid) {
  const pitched = count * grid.pitch;
  const spanned = pitched - grid.gap;
  const spare = length - spanned;
  return Math.floor(spare / 2);
}
function layGrid(grid, surface, isStill) {
  const columns = countAlong(surface.width, grid);
  const rows = countAlong(surface.height, grid);
  const count = columns * rows;
  grid.columns = columns;
  grid.rows = rows;
  grid.offsetX = offsetOf(surface.width, columns, grid);
  grid.offsetY = offsetOf(surface.height, rows, grid);
  grid.isStill = isStill;
  grid.family = getComputedStyle(surface.canvas).fontFamily;
  grid.level = new Float32Array(count);
  grid.from = new Float32Array(count);
  grid.to = new Float32Array(count);
  grid.startsAt = new Float64Array(count);
  grid.isBusy = new Uint8Array(count);
  grid.busy = new Int32Array(count);
  grid.busyCount = 0;
  grid.owed = 0;
  grid.random = randomOf(SEED);
  grid.isWord = readWord(grid);
  settleLevels(grid);
}
function paintSquare(pen, grid, index) {
  const column = index % grid.columns;
  const row = Math.floor(index / grid.columns);
  const across = column * grid.pitch;
  const down = row * grid.pitch;
  const x = grid.offsetX + across;
  const y = grid.offsetY + down;
  const rim = grid.bleed * 2;
  const wiped = grid.square + rim;
  const wipedX = x - grid.bleed;
  const wipedY = y - grid.bleed;
  pen.clearRect(wipedX, wipedY, wiped, wiped);
  const level = grid.level[index];
  if (level < FAINT) {
    return;
  }
  pen.globalAlpha = level;
  pen.fillRect(x, y, grid.square, grid.square);
}
function drawGrid(grid, surface) {
  const { pen } = surface;
  wipeSurface(surface);
  pen.fillStyle = grid.inks.hue;
  for (let index = 0; index < grid.level.length; index += 1) {
    paintSquare(pen, grid, index);
  }
}
function startFlickers(grid, seconds, now) {
  const count = grid.level.length;
  const perSecond = count * FLICKER_RATE;
  grid.owed += perSecond * seconds;
  while (grid.owed >= 1) {
    grid.owed -= 1;
    const roll = grid.random() * count;
    const pick = Math.floor(roll);
    const isFree = grid.isBusy[pick] === 0;
    if (isFree) {
      beginFlicker(grid, pick, now);
    }
  }
}
function advanceSquare(pen, grid, index, now) {
  const age = now - grid.startsAt[index];
  if (age < 0) {
    return false;
  }
  const progress = Math.min(1, age / FLICKER_MS);
  const eased = smoothstep(0, 1, progress);
  grid.level[index] = towards(grid.from[index], grid.to[index], eased);
  paintSquare(pen, grid, index);
  return progress === 1;
}
function advanceFlickers(pen, grid, now) {
  let slot = 0;
  while (slot < grid.busyCount) {
    const index = grid.busy[slot];
    const hasEnded = advanceSquare(pen, grid, index, now);
    if (hasEnded) {
      const last = grid.busyCount - 1;
      grid.isBusy[index] = 0;
      grid.busy[slot] = grid.busy[last];
      grid.busyCount = last;
    }
    if (!hasEnded) {
      slot += 1;
    }
  }
}
function stepGrid(grid, surface, seconds, now) {
  if (grid.isStill) {
    return AT_REST;
  }
  surface.pen.fillStyle = grid.inks.hue;
  startFlickers(grid, seconds, now);
  advanceFlickers(surface.pen, grid, now);
  return NEXT_FRAME;
}
function createFlickerScene(options) {
  const grid = gridOf(options);
  return {
    ink(inks) {
      grid.inks = inks;
    },
    fit(surface, isStill) {
      layGrid(grid, surface, isStill);
    },
    draw(surface) {
      drawGrid(grid, surface);
    },
    step(surface, seconds, now) {
      return stepGrid(grid, surface, seconds, now);
    },
    setWord(word) {
      const isSameWord = word === grid.word;
      if (isSameWord) {
        return;
      }
      grid.word = word;
      takeWord(grid, performance.now());
    },
  };
}
return createFlickerScene(__OPTIONS__);
"#;

#[derive(Clone, Copy)]
struct GridOptions {
    size: f64,
    gap: f64,
    max_opacity: f64,
    word_at: f64,
}

fn scene_of(options: GridOptions) -> String {
    let GridOptions {
        size,
        gap,
        max_opacity,
        word_at,
    } = options;
    let object =
        format!("{{ size: {size}, gap: {gap}, maxOpacity: {max_opacity}, wordAt: {word_at} }}");
    let scene = FLICKER_SCENE_JS.replace(OPTIONS_SLOT, &object);
    format!("{MATH_JS}{SEEDED_JS}{scene}")
}

const WORDS: [&str; 3] = ["ndeko", "quiet", "fields"];

/// The word sits above the middle of the band, clear of the headline at
/// its foot.
const WORD_AT: f64 = 0.38;

const WORD_HOLD_MS: f64 = 3600.0;

/// The control the demonstration presses.
const NEXT: &str = "next";

fn word_of(round: usize) -> &'static str {
    let index = round % WORDS.len();
    WORDS[index]
}

/// A grid where a new word surfaces square by square, with a button that
/// sets the next word. The band presses it while nobody else does.
#[component]
pub fn Background05() -> Element {
    let mut round = use_signal(|| 0_usize);
    let (pressed, press) = use_press::<&'static str>();
    let mut show_next_word = move || *round.write() += 1;
    let lead = PRESS_LEAD_MS as f64;
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(WORD_HOLD_MS, move || press.call(NEXT)),
            AutoplayStep::new(lead, show_next_word),
        ],
        AutoplayOptions::new().loop_after(0.0),
    );
    let word = word_of(round());
    let is_pressed = pressed() == Some(NEXT);
    rsx! {
        DemoBand {
            autoplay_mark: autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            align: BandAlign::End,
            title: "A word surfaces from the grid",
            background: rsx! {
                FlickeringGrid { word, word_at: WORD_AT }
            },
            Button {
                onclick: move |_| show_next_word(),
                class: pressed_solid_of(is_pressed),
                "Next word"
            }
        }
    }
}

/// A grid of small squares that flicker under a low ceiling, a few at a
/// time, on one canvas. A word can be set into it: its squares sit higher,
/// and a new word surfaces square by square. Only the squares in the
/// middle of a flicker are drawn. It fills its parent, which must be
/// positioned. Under reduced motion the grid stands still, the word in it.
#[component]
fn FlickeringGrid(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. The
    /// squares wear it.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// The side of a square, in pixels.
    #[props(default = DEFAULT_SQUARE)]
    size: f64,
    /// The space between two squares, in pixels.
    #[props(default = DEFAULT_GAP)]
    gap: f64,
    /// The darkest a square outside the word gets, from 0 to 1.
    #[props(default = DEFAULT_CEILING)]
    max_opacity: f64,
    /// A word whose squares sit higher than the rest. It reads by opacity
    /// alone.
    #[props(into, default)]
    word: String,
    /// Where the middle of the word sits down the grid, from 0 at the top
    /// to 1 at the bottom.
    #[props(default = 0.5)]
    word_at: f64,
) -> Element {
    let options = GridOptions {
        size,
        gap,
        max_opacity,
        word_at,
    };
    let scene = scene_of(options);
    let calls = vec![(SET_WORD, word)];
    let caller_class = class.unwrap_or_default();
    rsx! {
        StageCanvas {
            scene,
            hue,
            class: caller_class,
            calls,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
