use dioxus::prelude::*;

use self::parts::demo_band::DemoBand;
use self::parts::hue::DEFAULT_HUE;
use self::parts::loops::use_scene;
use self::parts::math::MATH_JS;
use self::parts::seeded::SEEDED_JS;
use self::parts::stage_canvas::{StageCanvas, StageHandle, use_stage_handle};
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::demonstration::{PRESS_LEAD_MS, pressed_solid_of, use_press};
use crate::components::button::Button;

const DEFAULT_COUNT: f64 = 9.0;

/// Where the scene takes how many threads come in from each edge.
const COUNT_SLOT: &str = "__COUNT__";

/// The scene method that finds the target by a CSS selector and follows
/// its box.
const FOLLOW: &str = "follow";

/// The scene method that sends a light out along every thread.
const PULSE: &str = "pulse";

/// The threads, as page JavaScript that builds the scene and gives it
/// back, after `MATH_JS` and `SEEDED_JS`; `centreIn` comes with the stage.
///
/// Half the threads come in from the left edge and half from the right,
/// each at an even place on its edge, strayed a little, and all gather
/// through the target. A thread runs level from its edge, bends, and runs
/// level again into its place in the bundle. The threads tighten as the
/// pointer nears the target and part around the pointer. A pulse sends a
/// light out from the target along every thread, its tail fading behind
/// it; under reduced motion it lights every thread at once and fades. The
/// loop runs while the hand moves or a light travels.
///
/// Dioxus cannot hand an element to the page, so `follow(selector)` finds
/// the target a frame later, once the page has its mark, aims the threads
/// at it and aims them again each time its box changes, as React's effect
/// does. `pulse()` sends a light.
const THREAD_SCENE_JS: &str = r#"
const MIN_COUNT = 3;
const MAX_COUNT = 16;
const SAMPLES = 48;
const LAST_SAMPLE = SAMPLES - 1;
const OVERHANG_PX = 2;
const EDGE_FIRST = 0.06;
const EDGE_SPAN = 0.88;
const EDGE_JITTER = 0.35;
const WAIST_SHARE = 0.075;
const TIGHT_WAIST_PX = 3;
const EDGE_PULL = 0.16;
const LEAD = 0.42;
const TIGHT_LEAD = 0.24;
const TRAIL = 0.5;
const TIGHT_TRAIL = 0.3;
const CURL = 0.12;
const TIGHTEN_FAR_PX = 320;
const TIGHTEN_NEAR_PX = 40;
const TENSION_EASE_S = 0.32;
const PRESENCE_EASE_S = 0.2;
const SETTLED = 0.002;
const GONE = 0.01;
const PART_RADIUS_PX = 96;
const PART_PX = 22;
const THREAD_ALPHA = 0.24;
const PULSE_MS = 1300;
const MAX_PULSES = 3;
const TAIL = 0.22;
const TAIL_STEPS = 6;
const TAIL_STEP = TAIL / TAIL_STEPS;
const LIGHT_ALPHA = 0.9;
const LIGHT_WIDTH_PX = 1.5;
const LIGHT_IN = 0.06;
const LIGHT_OUT = 0.72;
const STILL_PULSE_MS = 900;
const STILL_LIGHT_ALPHA = 0.5;
const SEED = 12;
const NO_INKS = { hue: "transparent", line: "transparent" };
function perSideOf(count) {
  const whole = Math.round(count);
  return clamp(whole, MIN_COUNT, MAX_COUNT);
}
function sideOf(isFromLeft) {
  if (isFromLeft) {
    return 1;
  }
  return -1;
}
function edgeOf(share, gap, random) {
  const roll = random();
  const doubled = roll * 2;
  const centred = doubled - 1;
  const reach = EDGE_JITTER * gap;
  const stray = centred * reach;
  const strayed = share + stray;
  const placed = clamp(strayed, 0, 1);
  const along = placed * EDGE_SPAN;
  return EDGE_FIRST + along;
}
function curlOf(random) {
  const roll = random();
  const doubled = roll * 2;
  const centred = doubled - 1;
  const swing = centred * CURL;
  return 1 + swing;
}
function layThreads(loom, perSide) {
  const random = randomOf(SEED);
  const lastRank = perSide - 1;
  const gap = 1 / lastRank;
  for (let thread = 0; thread < loom.count; thread += 1) {
    const isFromLeft = thread < perSide;
    const rank = thread % perSide;
    const share = rank * gap;
    const spread = share * 2;
    loom.side[thread] = sideOf(isFromLeft);
    loom.edge[thread] = edgeOf(share, gap, random);
    loom.slot[thread] = spread - 1;
    loom.curl[thread] = curlOf(random);
  }
}
function loomOf(count) {
  const perSide = perSideOf(count);
  const total = perSide * 2;
  const points = total * SAMPLES;
  const loom = {
    count: total,
    isStill: false,
    inks: NO_INKS,
    width: 0,
    height: 0,
    side: new Int8Array(total),
    edge: new Float32Array(total),
    slot: new Float32Array(total),
    curl: new Float32Array(total),
    x: new Float32Array(points),
    y: new Float32Array(points),
    target: null,
    knot: { x: 0, y: 0 },
    isKnotStale: true,
    pointer: { x: 0, y: 0 },
    hasPointer: false,
    presence: 0,
    tension: 0,
    pulses: [],
  };
  layThreads(loom, perSide);
  return loom;
}
function fitLoom(loom, surface, isStill) {
  loom.width = surface.width;
  loom.height = surface.height;
  loom.isStill = isStill;
  loom.isKnotStale = true;
  loom.hasPointer = false;
  if (!isStill) {
    return;
  }
  loom.presence = 0;
  loom.tension = 0;
}
function placeKnot(loom, surface) {
  const halfWidth = surface.width / 2;
  const halfHeight = surface.height / 2;
  loom.isKnotStale = false;
  loom.knot = { x: halfWidth, y: halfHeight };
  if (!loom.target) {
    return;
  }
  const centre = centreIn(surface.canvas, loom.target);
  if (centre) {
    loom.knot = centre;
  }
}
function keepKnotPlaced(loom, surface) {
  if (loom.isKnotStale) {
    placeKnot(loom, surface);
  }
}
function tensionGoalOf(loom) {
  if (!loom.hasPointer) {
    return 0;
  }
  const offsetX = loom.pointer.x - loom.knot.x;
  const offsetY = loom.pointer.y - loom.knot.y;
  const distance = Math.hypot(offsetX, offsetY);
  return smoothstep(TIGHTEN_FAR_PX, TIGHTEN_NEAR_PX, distance);
}
function easedOf(current, goal, share) {
  const next = towards(current, goal, share);
  const gap = goal - next;
  const isClose = Math.abs(gap) < SETTLED;
  if (isClose) {
    return goal;
  }
  return next;
}
function easeHand(loom, seconds) {
  const presenceGoal = Number(loom.hasPointer);
  const tensionGoal = tensionGoalOf(loom);
  const presenceShare = shareOf(seconds, PRESENCE_EASE_S);
  const tensionShare = shareOf(seconds, TENSION_EASE_S);
  loom.presence = easedOf(loom.presence, presenceGoal, presenceShare);
  loom.tension = easedOf(loom.tension, tensionGoal, tensionShare);
  const isPresenceSettled = loom.presence === presenceGoal;
  const isTensionSettled = loom.tension === tensionGoal;
  const hasSettled = isPresenceSettled && isTensionSettled;
  return !hasSettled;
}
function easeOutOf(progress) {
  const left = 1 - progress;
  const squared = left * left;
  const cubed = squared * left;
  return 1 - cubed;
}
function poseOf(loom) {
  const { tension } = loom;
  const restWaist = loom.height * WAIST_SHARE;
  return {
    waist: towards(restWaist, TIGHT_WAIST_PX, tension),
    lead: towards(LEAD, TIGHT_LEAD, tension),
    trail: towards(TRAIL, TIGHT_TRAIL, tension),
    pull: tension * EDGE_PULL,
  };
}
function edgeXOf(loom, side) {
  if (side > 0) {
    return -OVERHANG_PX;
  }
  return loom.width + OVERHANG_PX;
}
function cubicOf(start, first, second, end, along) {
  const back = 1 - along;
  const backSquared = back * back;
  const alongSquared = along * along;
  const startWeight = backSquared * back;
  const firstWeight = 3 * backSquared * along;
  const secondWeight = 3 * back * alongSquared;
  const endWeight = alongSquared * along;
  const fromStart = startWeight * start;
  const fromFirst = firstWeight * first;
  const fromSecond = secondWeight * second;
  const fromEnd = endWeight * end;
  return fromStart + fromFirst + fromSecond + fromEnd;
}
function shapeThread(loom, thread, pose) {
  const { knot } = loom;
  const side = loom.side[thread];
  const startX = edgeXOf(loom, side);
  const restY = loom.edge[thread] * loom.height;
  const startY = towards(restY, knot.y, pose.pull);
  const lift = loom.slot[thread] * pose.waist;
  const endY = knot.y + lift;
  const across = knot.x - startX;
  const span = Math.abs(across);
  const curled = pose.lead * loom.curl[thread];
  const leadLength = span * curled;
  const trailLength = span * pose.trail;
  const leadStep = side * leadLength;
  const trailStep = side * trailLength;
  const firstX = startX + leadStep;
  const secondX = knot.x - trailStep;
  const base = thread * SAMPLES;
  for (let sample = 0; sample < SAMPLES; sample += 1) {
    const along = sample / LAST_SAMPLE;
    const index = base + sample;
    loom.x[index] = cubicOf(startX, firstX, secondX, knot.x, along);
    loom.y[index] = cubicOf(startY, startY, endY, endY, along);
  }
}
function shapeThreads(loom) {
  const pose = poseOf(loom);
  for (let thread = 0; thread < loom.count; thread += 1) {
    shapeThread(loom, thread, pose);
  }
}
function pushAway(loom, index, strength) {
  const offsetX = loom.x[index] - loom.pointer.x;
  const offsetY = loom.y[index] - loom.pointer.y;
  const isFarAcross = Math.abs(offsetX) > PART_RADIUS_PX;
  const isFarDown = Math.abs(offsetY) > PART_RADIUS_PX;
  if (isFarAcross || isFarDown) {
    return;
  }
  const distance = Math.hypot(offsetX, offsetY);
  const isOutside = distance >= PART_RADIUS_PX;
  const isOnIt = distance === 0;
  if (isOutside || isOnIt) {
    return;
  }
  const farness = distance / PART_RADIUS_PX;
  const nearness = 1 - farness;
  const falloff = nearness * nearness;
  const push = falloff * strength;
  const share = push / distance;
  const pushX = offsetX * share;
  const pushY = offsetY * share;
  loom.x[index] += pushX;
  loom.y[index] += pushY;
}
function partAround(loom) {
  const isAway = loom.presence < GONE;
  if (isAway) {
    return;
  }
  const looseness = 1 - loom.tension;
  const reach = PART_PX * loom.presence;
  const strength = reach * looseness;
  for (let index = 0; index < loom.x.length; index += 1) {
    pushAway(loom, index, strength);
  }
}
function pointAt(loom, base, place) {
  const lower = Math.floor(place);
  const next = lower + 1;
  const upper = Math.min(next, LAST_SAMPLE);
  const share = place - lower;
  const lowerIndex = base + lower;
  const upperIndex = base + upper;
  const x = towards(loom.x[lowerIndex], loom.x[upperIndex], share);
  const y = towards(loom.y[lowerIndex], loom.y[upperIndex], share);
  return { x, y };
}
function traceBetween(pen, loom, thread, from, to) {
  const start = from * LAST_SAMPLE;
  const end = to * LAST_SAMPLE;
  if (end <= start) {
    return;
  }
  const base = thread * SAMPLES;
  const first = pointAt(loom, base, start);
  const last = pointAt(loom, base, end);
  const firstWhole = Math.floor(start);
  const firstInside = firstWhole + 1;
  pen.moveTo(first.x, first.y);
  for (let sample = firstInside; sample < end; sample += 1) {
    const index = base + sample;
    pen.lineTo(loom.x[index], loom.y[index]);
  }
  pen.lineTo(last.x, last.y);
}
function drawThreads(pen, loom, surface) {
  const hairline = 1 / surface.pixelRatio;
  pen.globalAlpha = THREAD_ALPHA;
  pen.strokeStyle = loom.inks.line;
  pen.lineWidth = hairline;
  pen.beginPath();
  for (let thread = 0; thread < loom.count; thread += 1) {
    traceBetween(pen, loom, thread, 0, 1);
  }
  pen.stroke();
}
function envelopeOf(progress) {
  const rising = smoothstep(0, LIGHT_IN, progress);
  const fading = smoothstep(LIGHT_OUT, 1, progress);
  const remaining = 1 - fading;
  return rising * remaining;
}
function drawTailStep(pen, loom, head, step, strength) {
  const offset = step * TAIL_STEP;
  const from = head + offset;
  const to = from + TAIL_STEP;
  const end = Math.min(to, 1);
  const fading = step / TAIL_STEPS;
  const remaining = 1 - fading;
  pen.globalAlpha = strength * remaining;
  pen.beginPath();
  for (let thread = 0; thread < loom.count; thread += 1) {
    traceBetween(pen, loom, thread, from, end);
  }
  pen.stroke();
}
function drawTravellingLight(pen, loom, sentAt, now) {
  const age = now - sentAt;
  const raw = age / PULSE_MS;
  const progress = clamp(raw, 0, 1);
  const travelled = easeOutOf(progress);
  const head = 1 - travelled;
  const envelope = envelopeOf(progress);
  const strength = envelope * LIGHT_ALPHA;
  for (let step = 0; step < TAIL_STEPS; step += 1) {
    drawTailStep(pen, loom, head, step, strength);
  }
}
function drawStillLight(pen, loom, sentAt, now) {
  const age = now - sentAt;
  const raw = age / STILL_PULSE_MS;
  const progress = clamp(raw, 0, 1);
  const turn = progress * Math.PI;
  const swell = Math.sin(turn);
  pen.globalAlpha = swell * STILL_LIGHT_ALPHA;
  pen.beginPath();
  for (let thread = 0; thread < loom.count; thread += 1) {
    traceBetween(pen, loom, thread, 0, 1);
  }
  pen.stroke();
}
function drawLightOf(isStill) {
  if (isStill) {
    return drawStillLight;
  }
  return drawTravellingLight;
}
function drawLights(pen, loom, now) {
  const drawLight = drawLightOf(loom.isStill);
  pen.strokeStyle = loom.inks.hue;
  pen.lineWidth = LIGHT_WIDTH_PX;
  for (const sentAt of loom.pulses) {
    drawLight(pen, loom, sentAt, now);
  }
}
function drawLoom(loom, surface, now) {
  const { pen } = surface;
  keepKnotPlaced(loom, surface);
  shapeThreads(loom);
  partAround(loom);
  wipeSurface(surface);
  pen.lineCap = "butt";
  pen.lineJoin = "round";
  drawThreads(pen, loom, surface);
  drawLights(pen, loom, now);
}
function pulseMsOf(isStill) {
  if (isStill) {
    return STILL_PULSE_MS;
  }
  return PULSE_MS;
}
function liveOf(pulses, now, lasts) {
  const live = [];
  for (const sentAt of pulses) {
    const age = now - sentAt;
    const isLive = age < lasts;
    if (isLive) {
      live.push(sentAt);
    }
  }
  return live;
}
function sendLight(loom, now) {
  const isFull = loom.pulses.length >= MAX_PULSES;
  if (isFull) {
    loom.pulses.shift();
  }
  loom.pulses.push(now);
}
function stepLoom(loom, surface, seconds, now) {
  keepKnotPlaced(loom, surface);
  const isHandMoving = easeHand(loom, seconds);
  const lasts = pulseMsOf(loom.isStill);
  loom.pulses = liveOf(loom.pulses, now, lasts);
  drawLoom(loom, surface, now);
  const hasLight = loom.pulses.length > 0;
  const isMoving = isHandMoving || hasLight;
  if (isMoving) {
    return NEXT_FRAME;
  }
  return AT_REST;
}
function createThreadScene(count) {
  const loom = loomOf(count);
  return {
    ink(inks) {
      loom.inks = inks;
    },
    fit(surface, isStill) {
      fitLoom(loom, surface, isStill);
    },
    draw(surface) {
      const now = performance.now();
      drawLoom(loom, surface, now);
    },
    step(surface, seconds, now) {
      return stepLoom(loom, surface, seconds, now);
    },
    pointerMoved(x, y) {
      loom.pointer.x = x;
      loom.pointer.y = y;
      loom.hasPointer = true;
    },
    pointerLeft() {
      loom.hasPointer = false;
    },
    aimAt(target) {
      loom.target = target;
      loom.isKnotStale = true;
    },
    pulse() {
      const now = performance.now();
      sendLight(loom, now);
    },
  };
}
const scene = createThreadScene(__COUNT__);
let watch = null;
let frame = 0;
function unfollow() {
  cancelAnimationFrame(frame);
  watch?.disconnect();
  watch = null;
}
function aimAtFound(selector) {
  const element = document.querySelector(selector);
  function aim() {
    scene.aimAt(element);
    stage?.refresh();
  }
  aim();
  if (!element) {
    return;
  }
  watch = new ResizeObserver(aim);
  watch.observe(element);
}
scene.follow = (selector) => {
  unfollow();
  frame = requestAnimationFrame(() => aimAtFound(selector));
};
scene.dispose = unfollow;
return scene;
"#;

fn scene_of(count: f64) -> String {
    let per_side = count.to_string();
    let scene = THREAD_SCENE_JS.replace(COUNT_SLOT, &per_side);
    format!("{MATH_JS}{SEEDED_JS}{scene}")
}

/// The CSS selector of an element by its scene mark.
fn selector_of(mark: &str) -> String {
    format!("[data-ndekoui-scene=\"{mark}\"]")
}

/// Long enough for a light to reach the edges and fade before the
/// demonstration presses again.
const BETWEEN_PULSES_MS: f64 = 2600.0;

/// The control the demonstration presses.
const LIGHT: &str = "light";

/// Threads that gather through one button, which sends a light along
/// them. The band presses it while nobody else does.
#[component]
pub fn Background12() -> Element {
    let threads = use_stage_handle();
    // No script runs on the button: the mark only lets the threads find it.
    let target = use_scene(None);
    let (pressed, press) = use_press::<&'static str>();
    let lead = PRESS_LEAD_MS as f64;
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(BETWEEN_PULSES_MS, move || press.call(LIGHT)),
            AutoplayStep::new(lead, move || threads.tell(PULSE, "")),
        ],
        AutoplayOptions::new().loop_after(0.0),
    );
    let mark = target.mark();
    let selector = mark.as_deref().map(selector_of);
    let is_pressed = pressed() == Some(LIGHT);
    rsx! {
        DemoBand {
            autoplay_mark: autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            title: "Threads that gather through one button",
            background: rsx! {
                Threads { target: selector, handle: threads }
            },
            Button {
                onclick: move |_| threads.tell(PULSE, ""),
                class: pressed_solid_of(is_pressed),
                "data-ndekoui-scene": mark,
                onmounted: move |event| target.on_mounted(event),
                "Light the threads"
            }
        }
    }
}

/// Hairline threads that come in from the left and right edges and gather
/// through one element. They are in place from the start, tighten as the
/// pointer nears the target and part around the pointer, and a pulse,
/// through `handle`, sends a light out along every one. One canvas, drawn
/// only while something moves. It fills its parent, which must be
/// positioned. Under reduced motion the threads stand still, and a pulse
/// lights them all at once and fades.
#[component]
fn Threads(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. A
    /// light takes it.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// How many threads come in from each edge.
    #[props(default = DEFAULT_COUNT)]
    count: f64,
    /// The CSS selector of the element the threads gather through, once it
    /// is on the page.
    target: Option<String>,
    /// The threads tighten as the pointer nears the target, and part
    /// around the pointer.
    #[props(default = true)]
    interactive: bool,
    handle: StageHandle,
) -> Element {
    let scene = scene_of(count);
    let mut calls = Vec::new();
    if let Some(selector) = target {
        calls.push((FOLLOW, selector));
    }
    let caller_class = class.unwrap_or_default();
    rsx! {
        StageCanvas {
            scene,
            hue,
            is_interactive: interactive,
            class: caller_class,
            calls,
            handle,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
