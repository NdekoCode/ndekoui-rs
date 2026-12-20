use dioxus::document::Eval;
use dioxus::prelude::*;

use super::data::GLANCES;

/// Where the script takes the mark of the face.
const MARK_SLOT: &str = "__MARK__";

/// Where the script takes the round of glances.
const GLANCES_SLOT: &str = "__GLANCES__";

/// Turns the eyes toward the pointer, glances about while no pointer
/// leads them and blinks now and then, until it receives anything. The
/// look is written to two custom properties of the drawing, so a moving
/// pointer renders nothing. Stopped, the eyes come back to the middle.
const GAZE: &str = r#"
await new Promise(requestAnimationFrame);
const drawing = document.querySelector(`[data-ndekoui-face="__MARK__"]`);
if (!drawing) {
  return;
}
const GLANCES = __GLANCES__;
const MAX_SHIFT = 2;
const FULL_LOOK_PX = 220;
const GLANCE_EVERY_MS = 1900;
const BLINK_GAPS_MS = [3200, 2400, 4200, 2900];
const BLINK_MS = 160;
const BLINK_FRAMES = [
  { transform: "scaleY(1)" },
  { transform: "scaleY(0.1)" },
  { transform: "scaleY(1)" },
];
const CENTRE = { x: 0, y: 0 };
function gazeToward(dx, dy) {
  const distance = Math.hypot(dx, dy);
  if (distance === 0) {
    return CENTRE;
  }
  const strength = Math.min(1, distance / FULL_LOOK_PX);
  const unitX = dx / distance;
  const unitY = dy / distance;
  return { x: unitX * strength, y: unitY * strength };
}
let isFollowing = false;
let frame = 0;
let pointerX = 0;
let pointerY = 0;
let glanceIndex = 0;
let blinkIndex = 0;
let glanceTimer;
let blinkTimer;
function look(gaze) {
  const shiftX = gaze.x * MAX_SHIFT;
  const shiftY = gaze.y * MAX_SHIFT;
  drawing.style.setProperty("--gaze-x", String(shiftX));
  drawing.style.setProperty("--gaze-y", String(shiftY));
}
function followPointer() {
  frame = 0;
  const box = drawing.getBoundingClientRect();
  const centreX = box.left + box.width / 2;
  const centreY = box.top + box.height / 2;
  const dx = pointerX - centreX;
  const dy = pointerY - centreY;
  look(gazeToward(dx, dy));
}
function onPointerMove(event) {
  isFollowing = true;
  pointerX = event.clientX;
  pointerY = event.clientY;
  if (frame === 0) {
    frame = requestAnimationFrame(followPointer);
  }
}
function onPointerLeave() {
  isFollowing = false;
  look(CENTRE);
}
function glanceAbout() {
  glanceTimer = setTimeout(() => {
    if (!isFollowing) {
      const position = glanceIndex % GLANCES.length;
      look(GLANCES[position]);
      glanceIndex += 1;
    }
    glanceAbout();
  }, GLANCE_EVERY_MS);
}
function closeEyes() {
  const eyes = drawing.querySelectorAll("[data-eye]");
  eyes.forEach((eye) => eye.animate(BLINK_FRAMES, { duration: BLINK_MS }));
}
function blinkSometimes() {
  const position = blinkIndex % BLINK_GAPS_MS.length;
  const gap = BLINK_GAPS_MS[position];
  blinkIndex += 1;
  blinkTimer = setTimeout(() => {
    closeEyes();
    blinkSometimes();
  }, gap);
}
const root = document.documentElement;
window.addEventListener("pointermove", onPointerMove, { passive: true });
root.addEventListener("pointerleave", onPointerLeave);
glanceAbout();
blinkSometimes();
await dioxus.recv();
window.removeEventListener("pointermove", onPointerMove);
root.removeEventListener("pointerleave", onPointerLeave);
cancelAnimationFrame(frame);
clearTimeout(glanceTimer);
clearTimeout(blinkTimer);
look(CENTRE);
"#;

/// The round of glances as a script array.
fn glances_script() -> String {
    let mut points = Vec::new();
    for glance in GLANCES {
        let point = format!("{{ x: {}, y: {} }}", glance.x, glance.y);
        points.push(point);
    }
    let listed = points.join(", ");
    format!("[{listed}]")
}

/// Ends the running script, if any.
fn stop_gaze(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut stored) = script.try_write() else {
        return;
    };
    let running = stored.take();
    let Some(running) = running else {
        return;
    };
    // Any message stops the script, and a page already gone has nothing
    // left to stop.
    let _ = running.send(true);
}

fn follow_gaze(mut script: CopyValue<Option<Eval>>, mark: &str, is_active: bool) {
    let is_running = script.peek().is_some();
    let is_unchanged = is_active == is_running;
    if is_unchanged {
        return;
    }
    if !is_active {
        stop_gaze(script);
        return;
    }
    let glances = glances_script();
    let source = GAZE.replace(MARK_SLOT, mark);
    let source = source.replace(GLANCES_SLOT, &glances);
    let started = document::eval(&source);
    script.set(Some(started));
}

/// Turns the eyes of the face marked `mark` toward the pointer while
/// `is_active` holds. With no pointer they glance about on their own, and
/// they blink now and then. The face is only active once it has mounted
/// and shows, so nothing runs on the server.
pub fn use_gaze(mark: &str, is_active: bool) {
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    follow_gaze(script, mark, is_active);
    use_drop(move || stop_gaze(script));
}
