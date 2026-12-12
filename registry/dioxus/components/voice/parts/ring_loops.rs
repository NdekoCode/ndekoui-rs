//! The laps of a ring's bars, made and steered in the page: Dioxus desktop
//! and mobile run Rust outside the webview, so the script holds the
//! animations and the component sends it what changes.

use super::ring_geometry::{LAP_MS, RingSpec, keyframes_json_of, lap_delay_of, lap_keyframes_of};
use super::ring_pace::BASE_PACE;

/// One animation per bar on transform and opacity, all with the same
/// keyframes: the browser's own animation engine plays them, so the page
/// does no work per frame. Every bar changes speed in the same task, so
/// the peak keeps its shape. A cancelled animation is left alone: playing
/// or even pausing it would bring it back and hold its bar in a pose its
/// ring has already left. When the ring goes quiet each bar glides from
/// the pose its lap left it in back to its resting style, unless reduced
/// motion stopped it or the ring is gone.
///
/// It takes `[kind, value, rate]` messages: `still`, `loop` and `live`
/// with 1 or 0, `pace` with the pace and its playback rate, and `close`.
const RING_LOOPS: &str = r#"
await new Promise(requestAnimationFrame);
const root = document.querySelector(`__SELECTOR__`);
if (!root) {
  return;
}
const KEYFRAMES = __KEYFRAMES__;
const DELAYS = __DELAYS__;
const LAND_TIMING = { duration: 300, easing: "cubic-bezier(0.23, 1, 0.32, 1)" };
function startRingLoops() {
  const bars = Array.from(root.querySelectorAll("[data-bar]"));
  const animations = bars.map((bar, index) =>
    bar.animate(KEYFRAMES, {
      duration: __LAP_MS__,
      delay: DELAYS[index] ?? 0,
      iterations: Infinity,
    })
  );
  return { animations, pace: __BASE_PACE__ };
}
function setLapPace(loops, pace, rate) {
  if (pace === loops.pace) {
    return;
  }
  loops.pace = pace;
  for (const animation of loops.animations) {
    animation.updatePlaybackRate(rate);
  }
}
function isCancelled(animation) {
  return animation.playState === "idle";
}
function playAll(animations) {
  for (const animation of animations) {
    if (!isCancelled(animation)) {
      animation.play();
    }
  }
}
function pauseAll(animations) {
  for (const animation of animations) {
    if (!isCancelled(animation)) {
      animation.pause();
    }
  }
}
function cancelAll(animations) {
  for (const animation of animations) {
    animation.cancel();
  }
}
function poseOf(element) {
  const styles = getComputedStyle(element);
  return { transform: styles.transform, opacity: styles.opacity };
}
function targetOf(animation) {
  const effect = animation.effect;
  if (effect instanceof KeyframeEffect) {
    return effect.target;
  }
  return null;
}
function landAll(animations) {
  const landings = [];
  for (const animation of animations) {
    const target = targetOf(animation);
    if (target?.isConnected) {
      landings.push({ target, shown: poseOf(target) });
    }
  }
  cancelAll(animations);
  const rests = landings.map((landing) => poseOf(landing.target));
  landings.forEach((landing, index) => {
    landing.target.animate([landing.shown, rests[index]], LAND_TIMING);
  });
}
let loops = null;
let isStill = false;
let isLive = false;
function finish() {
  if (!loops) {
    return;
  }
  const canGlide = root.isConnected && !isStill;
  if (canGlide) {
    landAll(loops.animations);
  } else {
    cancelAll(loops.animations);
  }
  loops = null;
}
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [kind, value, rate] = message;
  if (kind === "still") {
    isStill = value === 1;
  }
  if (kind === "loop") {
    finish();
    if (value === 1) {
      loops = startRingLoops();
      pauseAll(loops.animations);
    }
  }
  if (kind === "live") {
    isLive = value === 1;
    if (loops && isLive) {
      playAll(loops.animations);
    }
    if (loops && !isLive) {
      pauseAll(loops.animations);
    }
  }
  if (kind === "pace" && loops) {
    setLapPace(loops, value, rate);
  }
}
finish();
"#;

fn delays_json_of(bars: usize) -> String {
    let mut written = Vec::new();
    for index in 0..bars {
        let delay = lap_delay_of(index, bars);
        written.push(delay.to_string());
    }
    let joined = written.join(",");
    format!("[{joined}]")
}

/// The script that plays the laps of the ring the CSS `selector` finds.
pub fn ring_script_of(selector: &str, spec: RingSpec) -> String {
    let keyframes = lap_keyframes_of(spec);
    let keyframes = keyframes_json_of(&keyframes);
    let delays = delays_json_of(spec.bars);
    let lap = LAP_MS.to_string();
    let pace = BASE_PACE.to_string();
    let script = RING_LOOPS.replace("__SELECTOR__", selector);
    let script = script.replace("__KEYFRAMES__", &keyframes);
    let script = script.replace("__DELAYS__", &delays);
    let script = script.replace("__LAP_MS__", &lap);
    script.replace("__BASE_PACE__", &pace)
}
