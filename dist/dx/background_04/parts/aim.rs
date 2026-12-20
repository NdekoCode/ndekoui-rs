use dioxus::prelude::*;

use super::loops::{Scene, loops_js};
use super::pointer::POINTER_JS;

/// A place in a box: from 0 at its left or top edge to 1 at its right or
/// bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub x: f64,
    pub y: f64,
}

/// How an aim walks, and how it follows a pointer.
#[derive(Clone, Copy, PartialEq)]
pub struct AimOptions {
    /// The round the aim walks while no pointer leads it. The first one is
    /// where it rests.
    pub waypoints: &'static [Aim],
    /// Milliseconds between two waypoints.
    pub step_ms: f64,
    /// Milliseconds of the glide to a waypoint: `step_ms` for a walk
    /// without a rest, less for one with rests.
    pub glide_ms: f64,
    /// Milliseconds for the aim to reach a pointer.
    pub follow_ms: f64,
    pub is_interactive: bool,
}

/// `watchAim`, after `loops_js()` and `POINTER_JS`.
///
/// The aim walks from waypoint to waypoint while the host shows and goes
/// to the pointer while one is over the host; hidden, its timer is gone
/// and the glide in flight lands at once.
const AIM_JS: &str = r#"
function watchAim(host, options) {
  const { waypoints, stepMs, glideMs, followMs, isInteractive, onAim } = options;
  const first = waypoints[0];
  if (!first) {
    return () => {};
  }
  let index = 0;
  let latest = first;
  let timer;
  let isShowing = false;
  let stopPointer = () => {};
  function clearStep() {
    clearTimeout(timer);
    timer = undefined;
  }
  function stepOn() {
    index = (index + 1) % waypoints.length;
    latest = waypoints[index] ?? first;
    onAim(latest, glideMs, false);
    timer = setTimeout(stepOn, stepMs);
  }
  function follow(x, y) {
    clearStep();
    latest = { x: x / host.offsetWidth, y: y / host.offsetHeight };
    onAim(latest, followMs, true);
  }
  function release() {
    if (isShowing) {
      stepOn();
    }
  }
  function show() {
    isShowing = true;
    if (isInteractive) {
      stopPointer = watchPointer(host, follow, release);
    }
    stepOn();
  }
  function hide() {
    isShowing = false;
    clearStep();
    stopPointer();
    stopPointer = () => {};
    onAim(latest, 0, false);
    landTransitions(host);
  }
  const stopShowing = watchShowing(host, (isNowShowing) => {
    if (isNowShowing) {
      show();
      return;
    }
    hide();
  });
  return () => {
    stopShowing();
    hide();
  };
}
"#;

/// Runs the aim of the scene's element, as `watchAim`.
const AIM_BODY: &str = r#"(host) => {
__HELPERS__
const onAim = __ON_AIM__;
return watchAim(host, {
  waypoints: __WAYPOINTS__,
  stepMs: __STEP_MS__,
  glideMs: __GLIDE_MS__,
  followMs: __FOLLOW_MS__,
  isInteractive: __INTERACTIVE__,
  onAim: (aim, durationMs, isFollowing) => onAim(host, aim, durationMs, isFollowing),
});
}"#;

fn waypoint_of(aim: &Aim) -> String {
    format!("{{\"x\":{},\"y\":{}}}", aim.x, aim.y)
}

/// The scene body that walks the aim with `options`. `on_aim` is the
/// JavaScript function `(host, aim, durationMs, isFollowing)` that sends
/// the picture there; a CSS transition carries it, so nothing is computed
/// on the way and no frame is asked for.
pub fn aim_body(options: &AimOptions, on_aim: &str) -> String {
    let loops = loops_js();
    let helpers = format!("{loops}{POINTER_JS}{AIM_JS}");
    let waypoints: Vec<String> = options.waypoints.iter().map(waypoint_of).collect();
    let waypoints = waypoints.join(",");
    let waypoints = format!("[{waypoints}]");
    let body = AIM_BODY.replace("__HELPERS__", &helpers);
    let body = body.replace("__ON_AIM__", on_aim);
    let body = body.replace("__WAYPOINTS__", &waypoints);
    let step_ms = options.step_ms.to_string();
    let body = body.replace("__STEP_MS__", &step_ms);
    let glide_ms = options.glide_ms.to_string();
    let body = body.replace("__GLIDE_MS__", &glide_ms);
    let follow_ms = options.follow_ms.to_string();
    let body = body.replace("__FOLLOW_MS__", &follow_ms);
    let is_interactive = options.is_interactive.to_string();
    body.replace("__INTERACTIVE__", &is_interactive)
}

/// Puts `hue` on the scene element's `color` as it changes, and leaves the
/// rest of its inline style to the aim, as React writes only what changed.
/// Call it on every render.
pub fn use_hue_on(scene: Scene, hue: &str) {
    let first = hue.to_string();
    let mut painted = use_hook(|| CopyValue::new(first));
    let is_same = *painted.peek() == hue;
    if is_same {
        return;
    }
    let has_mounted = scene.has_mounted();
    if !has_mounted {
        return;
    }
    scene.set_style("color", hue);
    painted.set(hue.to_string());
}
