use dioxus::document::Eval;
use dioxus::prelude::*;

use self::parts::canvas::CANVAS_JS;
use self::parts::use_scene_play::use_scene_play;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::demonstration::spoken_unless;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, PartialEq)]
enum FaceState {
    Idle,
    Listening,
    Thinking,
    Speaking,
}

const STATES: [FaceState; 4] = [
    FaceState::Idle,
    FaceState::Listening,
    FaceState::Thinking,
    FaceState::Speaking,
];

const FACE_STYLE: &str = "width:176px;height:176px";

/// Where the script takes the selector of the canvas.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Where the script takes the canvas helpers.
const CANVAS_SLOT: &str = "__CANVAS__";

/// What tells the script the face goes away.
const CLOSE: &str = "close";

/// Draws the face on the canvas the selector finds: one still frame, again
/// when the state or the theme changes, while it does not play; every
/// frame while it plays, easing towards the state it is told, its eyes
/// following the pointer anywhere on the page and blinking now and then,
/// a frame that comes late moving it by 50ms at most. It takes
/// `[state, isPlaying]` messages and `close`. The script runs in the page,
/// since Dioxus desktop and mobile run Rust outside the webview.
const FACE: &str = r#"
await new Promise(requestAnimationFrame);
const canvas = document.querySelector(`__SELECTOR__`);
if (!canvas) {
  return;
}
__CANVAS__
const STATES = ["idle", "listening", "thinking", "speaking"];
const TAU = Math.PI * 2;
const SIZE = 176;
const HEAD_WIDTH = 0.62;
const HEAD_HEIGHT = 0.58;
const HEAD_RADIUS = 0.2;
const EYE_WIDTH = 0.085;
const EYE_HEIGHT = 0.17;
const EYE_SPREAD = 0.115;
const EYE_LIFT = 0.03;
const LOOK_REACH_X = 0.045;
const LOOK_REACH_Y = 0.035;
const SHUT_EYE = 0.1;
const WIDER_WHEN_HEARD = 0.22;
const TALLER_WHEN_HEARD = 0.16;
const MOUTH_DROP = 0.145;
const MOUTH_WIDTH = 0.11;
const MOUTH_SHUT = 0.022;
const MOUTH_OPEN = 0.075;
const LISTENING_TILT_DEG = -7;
const THINKING_TILT_DEG = 3;
const BREATH_HERTZ = 0.25;
const BREATH_RISE = 0.008;
const TRAIL = [
  { x: 0.3, y: -0.3, radius: 0.022 },
  { x: 0.365, y: -0.37, radius: 0.028 },
  { x: 0.43, y: -0.425, radius: 0.034 },
];
const TRAIL_HERTZ = 0.9;
const TRAIL_LAG = 0.22;
const THINKING_LOOK = { x: 0.8, y: -0.85 };
const CENTRED_LOOK = { x: 0, y: 0 };
const POINTER_REACH_PX = 240;
const STATE_EASE_S = 0.22;
const LOOK_EASE_S = 0.12;
const MAX_STEP_S = 0.05;
const ATTACK = 0.45;
const RELEASE = 0.12;
const BLINK_MS = 150;
const BLINK_MIN_GAP_MS = 2200;
const BLINK_MAX_GAP_MS = 5200;
const VOICE_SEED = 1.6;

function waveAt(seconds, hertz, offset) {
  const turns = seconds * hertz;
  const angle = turns * TAU + offset;
  const sine = Math.sin(angle);
  return (sine + 1) / 2;
}

function smoothStep(edgeStart, edgeEnd, value) {
  const span = edgeEnd - edgeStart;
  const progress = (value - edgeStart) / span;
  const bounded = Math.min(1, Math.max(0, progress));
  const easing = 3 - 2 * bounded;
  return bounded * bounded * easing;
}

function speechLevelAt(time, seed) {
  const seconds = time / 1000;
  const syllables = waveAt(seconds, 4.7, seed);
  const words = waveAt(seconds, 1.4, seed * 1.9);
  const phrases = waveAt(seconds, 0.31, seed * 0.7);
  const grain = waveAt(seconds, 11.3, seed * 3.1);
  const voiced = smoothStep(0.2, 0.45, phrases);
  const wordShape = 0.35 + words * 0.65;
  const syllableShape = syllables * syllables;
  const texture = 0.85 + grain * 0.15;
  const level = syllableShape * wordShape * voiced * texture;
  const lifted = level * 1.25;
  return Math.min(1, lifted);
}

function radiansOf(degrees) {
  return (degrees * Math.PI) / 180;
}

function oneHotOf(state) {
  return {
    idle: Number(state === "idle"),
    listening: Number(state === "listening"),
    thinking: Number(state === "thinking"),
    speaking: Number(state === "speaking"),
  };
}

function paletteOf(surface) {
  return {
    skin: tokenOf(surface, "--primary"),
    feature: tokenOf(surface, "--primary-foreground"),
    ink: tokenOf(surface, "--foreground"),
  };
}

function traceBox(pen, left, top, width, height, radius) {
  const right = left + width;
  const bottom = top + height;
  pen.beginPath();
  pen.moveTo(left + radius, top);
  pen.arcTo(right, top, right, bottom, radius);
  pen.arcTo(right, bottom, left, bottom, radius);
  pen.arcTo(left, bottom, left, top, radius);
  pen.arcTo(left, top, right, top, radius);
  pen.closePath();
}

function fillPill(pen, centreX, centreY, width, height) {
  const shortSide = Math.min(width, height);
  const left = centreX - width / 2;
  const top = centreY - height / 2;
  traceBox(pen, left, top, width, height, shortSide / 2);
  pen.fill();
}

function drawHead(pen, size, skin) {
  const width = size * HEAD_WIDTH;
  const height = size * HEAD_HEIGHT;
  pen.fillStyle = skin;
  traceBox(pen, -width / 2, -height / 2, width, height, size * HEAD_RADIUS);
  pen.fill();
}

function drawEyes(pen, size, frame, feature) {
  const heard = frame.weights.listening * frame.level;
  const lid = Math.max(SHUT_EYE, frame.lid);
  const width = size * EYE_WIDTH * (1 + WIDER_WHEN_HEARD * heard);
  const openHeight = size * EYE_HEIGHT * (1 + TALLER_WHEN_HEARD * heard);
  const height = openHeight * lid;
  const lookX = frame.look.x * size * LOOK_REACH_X;
  const lookY = frame.look.y * size * LOOK_REACH_Y;
  const spread = size * EYE_SPREAD;
  const eyeY = lookY - size * EYE_LIFT;
  pen.fillStyle = feature;
  fillPill(pen, lookX - spread, eyeY, width, height);
  fillPill(pen, lookX + spread, eyeY, width, height);
}

function drawMouth(pen, size, frame, feature) {
  const shown = frame.weights.speaking;
  if (shown < 0.01) {
    return;
  }
  const opening = MOUTH_SHUT + MOUTH_OPEN * frame.level;
  pen.globalAlpha = shown;
  pen.fillStyle = feature;
  fillPill(pen, 0, size * MOUTH_DROP, size * MOUTH_WIDTH, size * opening);
  pen.globalAlpha = 1;
}

function drawTrail(pen, size, frame, ink) {
  const shown = frame.weights.thinking;
  if (shown < 0.01) {
    return;
  }
  const centre = size / 2;
  pen.fillStyle = ink;
  TRAIL.forEach((dot, index) => {
    const turns = frame.seconds * TRAIL_HERTZ - index * TRAIL_LAG;
    const wave = (Math.sin(turns * TAU) + 1) / 2;
    const light = 0.18 + wave * 0.42;
    const dotX = centre + dot.x * size;
    const dotY = centre + dot.y * size;
    pen.globalAlpha = shown * light;
    pen.beginPath();
    pen.arc(dotX, dotY, dot.radius * size, 0, TAU);
    pen.fill();
  });
  pen.globalAlpha = 1;
}

function drawFace(pen, size, frame, palette) {
  const centre = size / 2;
  const calm = frame.weights.idle + frame.weights.thinking;
  const breath = Math.sin(frame.seconds * TAU * BREATH_HERTZ);
  const rise = breath * size * BREATH_RISE * calm;
  const listeningTilt = radiansOf(LISTENING_TILT_DEG) * frame.weights.listening;
  const thinkingTilt = radiansOf(THINKING_TILT_DEG) * frame.weights.thinking;
  pen.clearRect(0, 0, size, size);
  pen.save();
  pen.translate(centre, centre + rise);
  pen.rotate(listeningTilt + thinkingTilt);
  drawHead(pen, size, palette.skin);
  drawEyes(pen, size, frame, palette.feature);
  drawMouth(pen, size, frame, palette.feature);
  pen.restore();
  drawTrail(pen, size, frame, palette.ink);
}

function stillLookOf(state) {
  if (state === "thinking") {
    return THINKING_LOOK;
  }
  return CENTRED_LOOK;
}

function stillFrameOf(state) {
  return {
    weights: oneHotOf(state),
    look: stillLookOf(state),
    lid: 1,
    level: 0.55,
    seconds: 0,
  };
}

function shareOf(seconds, easeSeconds) {
  const decay = Math.exp(-seconds / easeSeconds);
  return 1 - decay;
}

function towards(from, to, share) {
  const gap = to - from;
  return from + gap * share;
}

function easeWeights(weights, target, share) {
  for (const name of STATES) {
    weights[name] = towards(weights[name], target[name], share);
  }
}

function followOf(current, target) {
  const gap = target - current;
  if (gap > 0) {
    return current + gap * ATTACK;
  }
  return current + gap * RELEASE;
}

function lidAt(sinceBlinkMs) {
  const isBefore = sinceBlinkMs < 0;
  const isAfter = sinceBlinkMs >= BLINK_MS;
  if (isBefore || isAfter) {
    return 1;
  }
  const half = BLINK_MS / 2;
  const fromShut = Math.abs(sinceBlinkMs - half);
  return fromShut / half;
}

function blinkGapOf() {
  const spread = BLINK_MAX_GAP_MS - BLINK_MIN_GAP_MS;
  return BLINK_MIN_GAP_MS + Math.random() * spread;
}

function boundedOf(value) {
  const atLeast = Math.max(-1, value);
  return Math.min(1, atLeast);
}

let state = null;
let isPlaying = false;

function showStill() {
  function drawStill() {
    const pen = penOf(canvas, SIZE, SIZE);
    if (!pen) {
      return;
    }
    drawFace(pen, SIZE, stillFrameOf(state), paletteOf(canvas));
  }
  drawStill();
  return watchTheme(drawStill);
}

function play() {
  const pen = penOf(canvas, SIZE, SIZE);
  if (!pen) {
    return null;
  }
  const weights = oneHotOf(state);
  const look = { x: 0, y: 0 };
  const pointer = { x: 0, y: 0 };
  const shown = { weights, look, lid: 1, level: 0, seconds: 0 };
  const startedAt = performance.now();
  let palette = paletteOf(canvas);
  let last = startedAt;
  let blinkAt = startedAt + blinkGapOf();
  let frame = 0;

  function follow(event) {
    const box = canvas.getBoundingClientRect();
    const centreX = box.left + box.width / 2;
    const centreY = box.top + box.height / 2;
    const across = (event.clientX - centreX) / POINTER_REACH_PX;
    const down = (event.clientY - centreY) / POINTER_REACH_PX;
    pointer.x = boundedOf(across);
    pointer.y = boundedOf(down);
  }

  function draw(now) {
    const sinceLast = (now - last) / 1000;
    const step = Math.min(MAX_STEP_S, sinceLast);
    const elapsed = now - startedAt;
    last = now;
    const targetWeights = oneHotOf(state);
    const stateShare = shareOf(step, STATE_EASE_S);
    easeWeights(weights, targetWeights, stateShare);
    const thinking = weights.thinking;
    const lookShare = shareOf(step, LOOK_EASE_S);
    const targetX = towards(pointer.x, THINKING_LOOK.x, thinking);
    const targetY = towards(pointer.y, THINKING_LOOK.y, thinking);
    look.x = towards(look.x, targetX, lookShare);
    look.y = towards(look.y, targetY, lookShare);
    const hasBlinked = now - blinkAt >= BLINK_MS;
    if (hasBlinked) {
      blinkAt = now + blinkGapOf();
    }
    const heard = speechLevelAt(elapsed, VOICE_SEED);
    shown.lid = lidAt(now - blinkAt);
    shown.level = followOf(shown.level, heard);
    shown.seconds = elapsed / 1000;
    drawFace(pen, SIZE, shown, palette);
    frame = requestAnimationFrame(draw);
  }

  const stopWatching = watchTheme(() => {
    palette = paletteOf(canvas);
  });
  window.addEventListener("pointermove", follow, { passive: true });
  frame = requestAnimationFrame(draw);
  return () => {
    cancelAnimationFrame(frame);
    window.removeEventListener("pointermove", follow);
    stopWatching();
  };
}

let stop = null;
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [nextState, nextPlaying] = message;
  const playingChanged = nextPlaying !== isPlaying;
  const stillChanged = !nextPlaying && nextState !== state;
  state = nextState;
  isPlaying = nextPlaying;
  const shouldRestart = playingChanged || stillChanged;
  if (!shouldRestart) {
    continue;
  }
  stop?.();
  if (isPlaying) {
    stop = play();
  } else {
    stop = showStill();
  }
}
stop?.();
"#;

fn face_script_of(selector: &str) -> String {
    let script = FACE.replace(SELECTOR_SLOT, selector);
    script.replace(CANVAS_SLOT, CANVAS_JS)
}

fn word_of(state: FaceState) -> &'static str {
    match state {
        FaceState::Idle => "Idle",
        FaceState::Listening => "Listening",
        FaceState::Thinking => "Thinking",
        FaceState::Speaking => "Speaking",
    }
}

fn value_of(state: FaceState) -> &'static str {
    match state {
        FaceState::Idle => "idle",
        FaceState::Listening => "listening",
        FaceState::Thinking => "thinking",
        FaceState::Speaking => "speaking",
    }
}

fn state_of(value: &str) -> FaceState {
    let found = STATES.into_iter().find(|state| value_of(*state) == value);
    found.unwrap_or(START_STATE)
}

fn state_labels() -> Vec<String> {
    STATES.map(|state| word_of(state).to_string()).to_vec()
}

fn segments() -> Vec<Segment> {
    STATES
        .map(|state| Segment::new(value_of(state), word_of(state)))
        .to_vec()
}

/// The script, unless the face has not started it or has gone.
fn running_of(script: CopyValue<Option<Eval>>) -> Option<Eval> {
    let held = script.try_peek().ok()?;
    *held
}

/// Tells the running script the state and whether the face plays, when
/// either changed since it was last told.
fn tell(
    script: CopyValue<Option<Eval>>,
    mut told: CopyValue<Option<(FaceState, bool)>>,
    now: (FaceState, bool),
) {
    let Some(running) = running_of(script) else {
        return;
    };
    let last = *told.peek();
    if last == Some(now) {
        return;
    }
    let (state, is_playing) = now;
    let _ = running.send((value_of(state), is_playing));
    told.set(Some(now));
}

/// An agent face whose eyes follow the pointer and blink, then take on its
/// state: wide while it listens, up past a trail of dots while it thinks,
/// over a moving mouth while it speaks. It moves only while someone can
/// see it, and rests on a still frame otherwise. The page script draws it.
#[component]
fn AgentFace(state: FaceState) -> Element {
    let play = use_scene_play();
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let told = use_hook(|| CopyValue::new(None::<(FaceState, bool)>));
    use_drop(move || {
        let Some(running) = running_of(script) else {
            return;
        };
        let _ = running.send(CLOSE);
    });
    let has_mounted = play.mark().is_some();
    let is_started = script.peek().is_some();
    if has_mounted && !is_started {
        let source = face_script_of(&play.selector());
        let started = document::eval(&source);
        let mut kept = script;
        kept.set(Some(started));
    }
    tell(script, told, (state, play.is_playing));
    rsx! {
        canvas {
            "aria-hidden": "true",
            style: FACE_STYLE,
            class: "block",
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
        }
    }
}

const STATE_HOLD_MS: f64 = 2600.0;

const START_STATE: FaceState = FaceState::Listening;

/// An agent face that shows what an agent is doing (idle, listening,
/// thinking or speaking), its state rolling under it, with a control to
/// pick the state. It plays each state in turn while nobody takes over.
#[component]
pub fn Illustration10() -> Element {
    let mut state = use_signal(|| START_STATE);
    let steps = vec![
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(FaceState::Thinking)),
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(FaceState::Speaking)),
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(FaceState::Idle)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(STATE_HOLD_MS)
        .on_reset(move || state.set(START_STATE));
    let autoplay = use_autoplay(steps, options);
    let current = state();
    let word = word_of(current);
    let message = spoken_unless(autoplay.is_autoplaying(), word).to_string();
    rsx! {
        div {
            class: "flex w-full max-w-[20rem] flex-col items-center gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            AgentFace { state: current }
            p { class: "text-sm font-medium",
                WordRoll { text: word, labels: state_labels() }
            }
            Segments {
                value: value_of(current),
                segments: segments(),
                on_value_change: move |value: String| state.set(state_of(&value)),
                label: "Agent state",
                class: "w-full max-w-[19rem]",
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
