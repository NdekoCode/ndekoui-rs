use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::geometry::{degrees_of, radians_of, rounded};
use crate::components::motion_globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::demonstration::spoken_unless;
use crate::components::live_region::LiveRegion;

struct WheelPlace {
    id: &'static str,
    name: &'static str,
    location: GlobeLocation,
}

/// A point of the sphere of radius one: towards longitude zero, towards
/// longitude 90 east, towards the north pole.
type Direction = [f64; 3];

const ITEM_PX: f64 = 36.0;

/// The wheel is a drum: each item sits this many degrees further round it
/// than the one before.
const STEP_DEG: f64 = 22.0;

const QUARTER_TURN_DEG: f64 = 90.0;

const SMALLEST_SCALE: f64 = 0.72;

const EARTH_RADIUS_KM: f64 = 6371.0;

/// A round trip over fibre covers about a hundred kilometres each way per
/// millisecond, after a fixed cost at both ends.
const FIXED_LATENCY_MS: f64 = 8.0;

const KM_PER_ROUND_TRIP_MS: f64 = 50.0;

/// How far to the side of the route the globe looks from. Seen from
/// straight above the middle of the route, its arc lies edge on and reads
/// as a straight line.
const VIEW_ASIDE_DEG: f64 = 20.0;

const WHEEL_CLASS: &str = "bg-foreground/[0.03] focus-visible:ring-ring focus-visible:ring-offset-background relative h-44 w-full max-w-56 shrink-0 cursor-grab touch-none overflow-hidden rounded-xl outline-none select-none focus-visible:ring-2 focus-visible:ring-offset-2 active:cursor-grabbing @md:w-44";

const BAND_CLASS: &str =
    "bg-foreground/[0.06] absolute inset-x-2 top-1/2 h-9 -translate-y-1/2 rounded-lg";

const OPTION_CLASS: &str = "text-muted-foreground aria-selected:text-foreground absolute inset-x-0 top-1/2 -mt-[18px] flex h-9 cursor-pointer items-center justify-center text-[15px] font-medium transition-colors duration-150";

/// Where the script takes the mark of the wheel.
const MARK_SLOT: &str = "__MARK__";

/// Where the script takes the region the wheel starts on.
const START_SLOT: &str = "__START__";

/// What tells the script the wheel goes away.
const CLOSE: &str = "close";

/// The wheel moves outside Dioxus: a drag and a glide write the pose of
/// every option to its element, and frames are asked for only while it
/// turns. The script sends the index of each region that reaches the
/// centre, and takes `[index, isStill]` each time the index or the motion
/// setting changes from outside: it glides there unless the index is one
/// it sent itself. Pointer, keys and clicks on the options are heard here.
/// The script runs in the page, since Dioxus desktop and mobile run Rust
/// outside the webview.
const WHEEL: &str = r#"
await new Promise(requestAnimationFrame);
const host = document.querySelector(`[data-ndekoui-wheel="__MARK__"]`);
if (!host) {
  return;
}
const ITEM_PX = 36;
const STEP_DEG = 22;
const HALF_TURN_DEG = 180;
const QUARTER_TURN_DEG = 90;
const SMALLEST_SCALE = 0.72;
const DRAG_AFTER_PX = 4;
const GIVE_PAST_END = 0.35;
const MOMENTUM_MS = 260;
const HELD_STILL_MS = 80;
const GLIDE_EASE_MS = 130;
const MAX_STEP_MS = 50;
const SETTLED_WITHIN = 0.002;
const MAX_ECHOES = 16;
const KEY_STEPS = { ArrowUp: -1, ArrowDown: 1 };
function rounded(value) {
  const hundredths = Math.round(value * 100);
  return hundredths / 100;
}
function radiansOf(degrees) {
  return (degrees * Math.PI) / HALF_TURN_DEG;
}
function degreesOf(radians) {
  return (radians * HALF_TURN_DEG) / Math.PI;
}
const STEP_RAD = radiansOf(STEP_DEG);
const DRUM_RADIUS_PX = ITEM_PX / Math.sin(STEP_RAD);
function poseOf(offset) {
  const angle = offset * STEP_DEG;
  const isBehind = Math.abs(angle) >= QUARTER_TURN_DEG;
  if (isBehind) {
    return { transform: "translateY(0px) scale(0)", opacity: 0 };
  }
  const radians = radiansOf(angle);
  const facing = Math.cos(radians);
  const drop = Math.sin(radians) * DRUM_RADIUS_PX;
  const grown = (1 - SMALLEST_SCALE) * facing;
  const down = rounded(drop);
  const scale = rounded(SMALLEST_SCALE + grown);
  return {
    transform: `translateY(${down}px) scale(${scale})`,
    opacity: rounded(facing * facing),
  };
}
function boundedIndexOf(index, lastIndex) {
  const atLeastFirst = Math.max(0, index);
  return Math.min(lastIndex, atLeastFirst);
}
function withGiveOf(raw, lastIndex) {
  if (raw < 0) {
    return raw * GIVE_PAST_END;
  }
  if (raw > lastIndex) {
    const past = raw - lastIndex;
    return lastIndex + past * GIVE_PAST_END;
  }
  return raw;
}
function shareOf(elapsedMs, easeMs) {
  const decay = Math.exp(-elapsedMs / easeMs);
  return 1 - decay;
}
function createWheel(host, items, startIndex, onNearest) {
  const lastIndex = Math.max(items.length - 1, 0);
  const echoes = [];
  let position = startIndex;
  let target = startIndex;
  let reported = startIndex;
  let velocity = 0;
  let isPressed = false;
  let isDragging = false;
  let pressY = 0;
  let grabY = 0;
  let grabPosition = 0;
  let lastMoveAt = 0;
  let frame = 0;
  let lastTick = 0;
  function paint() {
    items.forEach((item, index) => {
      const pose = poseOf(index - position);
      item.style.transform = pose.transform;
      item.style.opacity = `${pose.opacity}`;
    });
  }
  function report() {
    const closest = Math.round(position);
    const nearest = boundedIndexOf(closest, lastIndex);
    if (nearest === reported) {
      return;
    }
    reported = nearest;
    echoes.push(nearest);
    if (echoes.length > MAX_ECHOES) {
      echoes.shift();
    }
    onNearest(nearest);
  }
  function show() {
    paint();
    report();
  }
  function tick(now) {
    const sinceLast = now - lastTick;
    const elapsed = Math.min(sinceLast, MAX_STEP_MS);
    const gap = target - position;
    const share = shareOf(elapsed, GLIDE_EASE_MS);
    lastTick = now;
    position += gap * share;
    const isSettled = Math.abs(target - position) < SETTLED_WITHIN;
    if (isSettled) {
      position = target;
      frame = 0;
      show();
      return;
    }
    show();
    frame = requestAnimationFrame(tick);
  }
  function wake() {
    if (frame !== 0) {
      return;
    }
    lastTick = performance.now();
    frame = requestAnimationFrame(tick);
  }
  function sleep() {
    cancelAnimationFrame(frame);
    frame = 0;
  }
  function aimAt(index, isInstant) {
    target = boundedIndexOf(index, lastIndex);
    if (isInstant) {
      sleep();
      position = target;
      show();
      return;
    }
    wake();
  }
  function tappedIndexOf(event) {
    const box = host.getBoundingClientRect();
    const middle = box.top + box.height / 2;
    const fromMiddle = (event.clientY - middle) / DRUM_RADIUS_PX;
    const atLeast = Math.max(-1, fromMiddle);
    const reach = Math.min(1, atLeast);
    const radians = Math.asin(reach);
    const itemsAway = degreesOf(radians) / STEP_DEG;
    return Math.round(position + itemsAway);
  }
  return {
    isEcho(index) {
      const at = echoes.indexOf(index);
      if (at === -1) {
        return false;
      }
      echoes.splice(0, at + 1);
      return true;
    },
    glideTo(index, isInstant) {
      const isThere = position === index;
      const isHeading = target === index;
      if (isThere && isHeading) {
        return;
      }
      echoes.length = 0;
      aimAt(index, isInstant);
    },
    step(by, isInstant) {
      aimAt(target + by, isInstant);
    },
    press(event) {
      const isMainButton = event.button === 0;
      if (!isMainButton) {
        return;
      }
      isPressed = true;
      isDragging = false;
      pressY = event.clientY;
      host.setPointerCapture(event.pointerId);
    },
    drag(event) {
      if (!isPressed) {
        return;
      }
      if (!isDragging) {
        const travelled = Math.abs(event.clientY - pressY);
        if (travelled < DRAG_AFTER_PX) {
          return;
        }
        isDragging = true;
        grabY = event.clientY;
        grabPosition = position;
        lastMoveAt = event.timeStamp;
        velocity = 0;
        sleep();
      }
      const pulled = (grabY - event.clientY) / ITEM_PX;
      const next = withGiveOf(grabPosition + pulled, lastIndex);
      const sinceLast = event.timeStamp - lastMoveAt;
      const elapsed = Math.max(sinceLast, 1);
      const speed = (next - position) / elapsed;
      velocity = velocity * 0.6 + speed * 0.4;
      position = next;
      lastMoveAt = event.timeStamp;
      show();
    },
    release(event, isInstant) {
      if (!isPressed) {
        return;
      }
      const wasDragging = isDragging;
      isPressed = false;
      isDragging = false;
      if (!wasDragging) {
        const tapped = tappedIndexOf(event);
        aimAt(tapped, isInstant);
        return;
      }
      const stillFor = event.timeStamp - lastMoveAt;
      if (stillFor > HELD_STILL_MS) {
        velocity = 0;
      }
      const landing = Math.round(position + velocity * MOMENTUM_MS);
      aimAt(landing, isInstant);
    },
    cancel(isInstant) {
      const closest = Math.round(position);
      isPressed = false;
      isDragging = false;
      aimAt(closest, isInstant);
    },
    dispose() {
      sleep();
    },
  };
}
const found = host.querySelectorAll('[role="option"]');
const items = Array.from(found);
const lastIndex = items.length - 1;
const wheel = createWheel(host, items, __START__, (nearest) => dioxus.send(nearest));
let isStill = false;
function turnWithKeys(event) {
  const step = KEY_STEPS[event.key];
  if (step !== undefined) {
    event.preventDefault();
    wheel.step(step, isStill);
    return;
  }
  if (event.key === "Home") {
    event.preventDefault();
    wheel.glideTo(0, isStill);
    return;
  }
  if (event.key === "End") {
    event.preventDefault();
    wheel.glideTo(lastIndex, isStill);
  }
}
const onDown = (event) => wheel.press(event);
const onMove = (event) => wheel.drag(event);
const onUp = (event) => wheel.release(event, isStill);
const onCancel = () => wheel.cancel(isStill);
host.addEventListener("keydown", turnWithKeys);
host.addEventListener("pointerdown", onDown);
host.addEventListener("pointermove", onMove);
host.addEventListener("pointerup", onUp);
host.addEventListener("pointercancel", onCancel);
const clicks = items.map((item, index) => {
  const onClick = () => wheel.glideTo(index, isStill);
  item.addEventListener("click", onClick);
  return onClick;
});
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [index, still] = message;
  isStill = still;
  if (wheel.isEcho(index)) {
    continue;
  }
  wheel.glideTo(index, isStill);
}
host.removeEventListener("keydown", turnWithKeys);
host.removeEventListener("pointerdown", onDown);
host.removeEventListener("pointermove", onMove);
host.removeEventListener("pointerup", onUp);
host.removeEventListener("pointercancel", onCancel);
items.forEach((item, index) => item.removeEventListener("click", clicks[index]));
wheel.dispose();
"#;

/// The number of the next wheel.
static NEXT_WHEEL: AtomicU64 = AtomicU64::new(0);

fn next_wheel_number() -> u64 {
    NEXT_WHEEL.fetch_add(1, Ordering::Relaxed)
}

/// `Math.round`: a half goes up, toward positive infinity, where Rust's
/// `round` goes away from zero.
fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

fn drum_radius_px() -> f64 {
    let step = radians_of(STEP_DEG);
    let reach = step.sin();
    ITEM_PX / reach
}

/// An option's style as the wheel stands when it mounts, as React writes
/// its style object on the server.
fn pose_style_of(offset: f64) -> String {
    let angle = offset * STEP_DEG;
    let is_behind = angle.abs() >= QUARTER_TURN_DEG;
    if is_behind {
        return "transform:translateY(0px) scale(0);opacity:0".to_string();
    }
    let radians = radians_of(angle);
    let facing = radians.cos();
    let rise = radians.sin();
    let fall = rise * drum_radius_px();
    let shrink = 1.0 - SMALLEST_SCALE;
    let grown = shrink * facing;
    let down = rounded(fall);
    let raw_scale = SMALLEST_SCALE + grown;
    let scale = rounded(raw_scale);
    let presence = facing * facing;
    let opacity = rounded(presence);
    format!("transform:translateY({down}px) scale({scale});opacity:{opacity}")
}

fn distance_km_of(from: GlobeLocation, to: GlobeLocation) -> f64 {
    let from_latitude = radians_of(from.0);
    let to_latitude = radians_of(to.0);
    let latitude_gap = to_latitude - from_latitude;
    let longitude_degrees_gap = to.1 - from.1;
    let longitude_gap = radians_of(longitude_degrees_gap);
    let half_latitude_gap = latitude_gap / 2.0;
    let half_longitude_gap = longitude_gap / 2.0;
    let latitude_sine = half_latitude_gap.sin();
    let longitude_sine = half_longitude_gap.sin();
    let latitude_chord = latitude_sine * latitude_sine;
    let longitude_chord = longitude_sine * longitude_sine;
    let from_ring = from_latitude.cos();
    let to_ring = to_latitude.cos();
    let shrink = from_ring * to_ring;
    let shrunk_chord = shrink * longitude_chord;
    let chord = latitude_chord + shrunk_chord;
    let half_chord = chord.sqrt();
    let half_angle = half_chord.asin();
    let angle = 2.0 * half_angle;
    EARTH_RADIUS_KM * angle
}

/// A rough round trip between two places, from the distance alone. It is
/// an estimate for a demo, never a measure.
fn latency_ms_of(from: GlobeLocation, to: GlobeLocation) -> f64 {
    let distance = distance_km_of(from, to);
    let travel = distance / KM_PER_ROUND_TRIP_MS;
    let latency = FIXED_LATENCY_MS + travel;
    js_round(latency)
}

fn direction_of(location: GlobeLocation) -> Direction {
    let latitude_angle = radians_of(location.0);
    let longitude_angle = radians_of(location.1);
    let ring = latitude_angle.cos();
    let x = ring * longitude_angle.cos();
    let y = ring * longitude_angle.sin();
    let z = latitude_angle.sin();
    [x, y, z]
}

fn location_of(direction: Direction) -> GlobeLocation {
    let [x, y, z] = direction;
    let flat = x.hypot(y);
    let latitude_angle = z.atan2(flat);
    let longitude_angle = y.atan2(x);
    let latitude = degrees_of(latitude_angle);
    let longitude = degrees_of(longitude_angle);
    (rounded(latitude), rounded(longitude))
}

fn sum_of(first: Direction, second: Direction) -> Direction {
    let x = first[0] + second[0];
    let y = first[1] + second[1];
    let z = first[2] + second[2];
    [x, y, z]
}

fn scaled_of(direction: Direction, factor: f64) -> Direction {
    let [x, y, z] = direction;
    [x * factor, y * factor, z * factor]
}

/// A route with no length or no side has no direction there: it stays at
/// zero instead of dividing by it.
fn unit_of(direction: Direction) -> Direction {
    let [x, y, z] = direction;
    let flat = x.hypot(y);
    let length = flat.hypot(z);
    if length == 0.0 {
        return direction;
    }
    scaled_of(direction, 1.0 / length)
}

fn cross_of(first: Direction, second: Direction) -> Direction {
    let x_up = first[1] * second[2];
    let x_down = first[2] * second[1];
    let y_up = first[2] * second[0];
    let y_down = first[0] * second[2];
    let z_up = first[0] * second[1];
    let z_down = first[1] * second[0];
    [x_up - x_down, y_up - y_down, z_up - z_down]
}

/// The pole of the circle the route runs along, taken on its southern
/// side: looked at from there, the arc bows upwards.
fn south_side_of(start: Direction, end: Direction) -> Direction {
    let across = cross_of(start, end);
    let pole = unit_of(across);
    let is_northern = pole[2] > 0.0;
    if is_northern {
        return scaled_of(pole, -1.0);
    }
    pole
}

/// Where the globe turns to: the middle of the route seen from a little to
/// its south, so both ends stay in sight when they can.
fn view_of(from: GlobeLocation, to: GlobeLocation) -> GlobeLocation {
    let start = direction_of(from);
    let end = direction_of(to);
    let sum = sum_of(start, end);
    let middle = unit_of(sum);
    let side = south_side_of(start, end);
    let aside = radians_of(VIEW_ASIDE_DEG);
    let middle_share = aside.cos();
    let side_share = aside.sin();
    let from_middle = scaled_of(middle, middle_share);
    let from_side = scaled_of(side, side_share);
    let view = sum_of(from_middle, from_side);
    location_of(view)
}

fn markers_of(region: &WheelPlace) -> Vec<GlobeMarker> {
    let visitor_marker = GlobeMarker {
        location: VISITOR.location,
        size: None,
        label: Some(format!("Visitor in {}", VISITOR.name)),
    };
    let region_marker = GlobeMarker {
        location: region.location,
        size: None,
        label: Some(format!("Region {}", region.name)),
    };
    vec![visitor_marker, region_marker]
}

/// The region at `index`. The wheel and the tour only ever give an index
/// of the list; one past it would read the last region.
fn region_at(index: usize) -> &'static WheelPlace {
    let last = REGIONS.len() - 1;
    let bounded = index.min(last);
    &REGIONS[bounded]
}

fn option_id_of(base_id: &str, place: &WheelPlace) -> String {
    format!("{base_id}-{}", place.id)
}

fn region_names() -> Vec<String> {
    REGIONS.iter().map(|place| place.name.to_string()).collect()
}

/// One option of the wheel, as it is first drawn.
struct WheelOption {
    key: &'static str,
    id: String,
    is_selected: bool,
    style: String,
    name: &'static str,
}

fn options_of(base_id: &str, index: usize, start_index: usize) -> Vec<WheelOption> {
    let mut options = Vec::new();
    for (place_index, place) in REGIONS.iter().enumerate() {
        let offset = place_index as f64 - start_index as f64;
        let option = WheelOption {
            key: place.id,
            id: option_id_of(base_id, place),
            is_selected: place_index == index,
            style: pose_style_of(offset),
            name: place.name,
        };
        options.push(option);
    }
    options
}

fn script_of(number: u64, start_index: usize) -> String {
    let mark = number.to_string();
    let start = start_index.to_string();
    let source = WHEEL.replace(MARK_SLOT, &mark);
    source.replace(START_SLOT, &start)
}

/// The value of the wheel's mark, once it has mounted, so the server render
/// matches React's.
fn mark_of(number: u64, has_mounted: bool) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(number.to_string())
}

/// The script, unless the wheel has not started it or has gone.
fn running_of(script: CopyValue<Option<Eval>>) -> Option<Eval> {
    let held = script.try_peek().ok()?;
    *held
}

/// Stops the script the wheel runs, if any.
fn stop(script: CopyValue<Option<Eval>>) {
    let Some(running) = running_of(script) else {
        return;
    };
    let _ = running.send(CLOSE);
}

/// Tells the running script the index at the centre and whether motion is
/// reduced, when either changed since it was last told.
fn tell(
    script: CopyValue<Option<Eval>>,
    mut told: CopyValue<Option<(usize, bool)>>,
    now: (usize, bool),
) {
    let Some(running) = running_of(script) else {
        return;
    };
    let last = *told.peek();
    if last == Some(now) {
        return;
    }
    let _ = running.send(now);
    told.set(Some(now));
}

/// Hands each region the wheel brings to its centre to `on_index_change`.
async fn listen(mut script: Eval, on_index_change: EventHandler<usize>) {
    loop {
        let received = script.recv::<usize>().await;
        match received {
            Ok(nearest) => on_index_change.call(nearest),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// A wheel of server regions next to a globe: turning the wheel, by drag,
/// tap, click or keys, draws the route from the visitor to the region at
/// its centre and rolls the estimated round trip.
#[component]
fn RegionWheel(
    /// The region at the centre of the wheel. The wheel glides to it when it
    /// changes from outside.
    index: usize,
    /// Called as the wheel turns, each time another region reaches its
    /// centre.
    on_index_change: EventHandler<usize>,
) -> Element {
    let number = use_hook(next_wheel_number);
    let mut is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let told = use_hook(|| CopyValue::new(None::<(usize, bool)>));
    let start_index = use_hook(|| index);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let base_id = use_id();
    use_drop(move || stop(script));
    let has_mounted = is_mounted();
    let is_started = script.peek().is_some();
    // Nothing runs on the server: the wheel has not mounted there.
    if has_mounted && !is_started {
        let source = script_of(number, start_index);
        let started = document::eval(&source);
        let mut kept = script;
        kept.set(Some(started));
        spawn(listen(started, on_index_change));
    }
    tell(script, told, (index, is_still));
    let region = region_at(index);
    let active_id = option_id_of(&base_id, region);
    let options = options_of(&base_id, index, start_index);
    let focus = view_of(VISITOR.location, region.location);
    let arc = GlobeArc {
        from: VISITOR.location,
        to: region.location,
    };
    let latency_ms = latency_ms_of(VISITOR.location, region.location);
    let globe_label = format!("Route from {} to {}", VISITOR.name, region.name);
    let visitor_name = VISITOR.name;
    rsx! {
        div { class: "@container w-full max-w-[34rem]",
            div { class: "flex flex-col items-center gap-4 @md:flex-row @md:gap-6",
                div {
                    role: "listbox",
                    "aria-label": "Server region",
                    "aria-activedescendant": active_id,
                    tabindex: "0",
                    class: WHEEL_CLASS,
                    "data-ndekoui-wheel": mark_of(number, has_mounted),
                    onmounted: move |_| is_mounted.set(true),
                    span { "aria-hidden": "true", class: BAND_CLASS }
                    for option in options {
                        div {
                            key: "{option.key}",
                            id: option.id,
                            role: "option",
                            aria_selected: "{option.is_selected}",
                            style: option.style,
                            class: OPTION_CLASS,
                            "{option.name}"
                        }
                    }
                }
                div { class: "flex w-full min-w-0 flex-1 flex-col items-center gap-2",
                    Globe {
                        focus: Some(focus),
                        markers: markers_of(region),
                        arcs: vec![arc],
                        auto_rotate: false,
                        label: globe_label,
                        class: "max-w-56",
                    }
                    div { class: "flex flex-col items-center",
                        p { class: "text-muted-foreground flex items-baseline gap-1 text-xs",
                            "{visitor_name}"
                            " to"
                            WordRoll { text: region.name, labels: region_names() }
                        }
                        p { class: "text-2xl leading-8 font-semibold tabular-nums",
                            MotionNumber { value: latency_ms }
                            span { class: "text-muted-foreground ms-1 text-sm font-normal",
                                "ms"
                            }
                        }
                        p { class: "text-muted-foreground text-xs", "Estimate for this demo" }
                    }
                }
            }
        }
    }
}

const VISITOR: WheelPlace = WheelPlace {
    id: "lagos",
    name: "Lagos",
    location: (6.5, 3.4),
};

static REGIONS: [WheelPlace; 9] = [
    WheelPlace {
        id: "oregon",
        name: "Oregon",
        location: (45.5, -122.7),
    },
    WheelPlace {
        id: "virginia",
        name: "Virginia",
        location: (38.9, -77.5),
    },
    WheelPlace {
        id: "sao-paulo",
        name: "São Paulo",
        location: (-23.5, -46.6),
    },
    WheelPlace {
        id: "dublin",
        name: "Dublin",
        location: (53.3, -6.3),
    },
    WheelPlace {
        id: "frankfurt",
        name: "Frankfurt",
        location: (50.1, 8.7),
    },
    WheelPlace {
        id: "cape-town",
        name: "Cape Town",
        location: (-33.9, 18.4),
    },
    WheelPlace {
        id: "mumbai",
        name: "Mumbai",
        location: (19.1, 72.9),
    },
    WheelPlace {
        id: "singapore",
        name: "Singapore",
        location: (1.35, 103.8),
    },
    WheelPlace {
        id: "tokyo",
        name: "Tokyo",
        location: (35.7, 139.7),
    },
];

const START_INDEX: usize = 4;

const TOUR: [usize; 4] = [8, 2, 5, 1];

const TOUR_HOLD_MS: f64 = 2800.0;

fn tour_step_of(mut index: Signal<usize>, stop: usize) -> AutoplayStep {
    AutoplayStep::new(TOUR_HOLD_MS, move || index.set(stop))
}

fn announcement_of(index: usize) -> String {
    let region = region_at(index);
    let latency_ms = latency_ms_of(VISITOR.location, region.location);
    format!(
        "{}, about {latency_ms} milliseconds from {}",
        region.name, VISITOR.name
    )
}

/// A wheel of server regions that turns a globe to the route from the
/// visitor to the picked region, with an estimated round trip. It tours
/// four regions while nobody takes over.
#[component]
pub fn Illustration11() -> Element {
    let mut index = use_signal(|| START_INDEX);
    let steps: Vec<AutoplayStep> = TOUR.iter().map(|stop| tour_step_of(index, *stop)).collect();
    let options = AutoplayOptions::new()
        .loop_after(TOUR_HOLD_MS)
        .on_reset(move || index.set(START_INDEX));
    let autoplay = use_autoplay(steps, options);
    let current = index();
    let announcement = announcement_of(current);
    let message = spoken_unless(autoplay.is_autoplaying(), &announcement).to_string();
    rsx! {
        div {
            class: "flex w-full justify-center",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            RegionWheel {
                index: current,
                on_index_change: move |next: usize| index.set(next),
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
