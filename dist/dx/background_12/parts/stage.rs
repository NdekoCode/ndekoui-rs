//! Puts a scene on a canvas, as page JavaScript a stage script runs.

use super::frame_loop::FRAME_LOOP_JS;
use super::pointer::POINTER_JS;
use super::showing::SHOWING_JS;
use super::surface::SURFACE_JS;

/// `mountStage(canvas, scene, { isStill, isInteractive })`, after the
/// pointer, showing, frame loop and surface scripts.
///
/// A scene draws; the stage decides when. A scene is an object with
/// `ink(inks)`, `fit(surface, isStill)`, `draw(surface)`, `step(surface,
/// seconds, now)`, which answers how long it can wait for its next frame,
/// and, when it follows the pointer, `pointerMoved(x, y)` and
/// `pointerLeft()`. The stage sizes the canvas for the screen, reads its
/// colours, and runs the loop of the scene only while the canvas is on
/// screen in a visible tab. It draws one frame when it is set up, so the
/// picture is there before anything moves. It gives back `refresh`,
/// `reink` and `dispose`, or `null` when the canvas has no 2D context.
const STAGE_JS: &str = r#"
function idle() {}
function stageOf(surface, scene, { isStill, isInteractive }) {
  const { canvas } = surface;
  const followsPointer = isInteractive && !isStill;
  let isShowing = false;
  let stopPointer = idle;
  let inks = inksOf(canvas);
  const loop = createFrameLoop((seconds, now) => scene.step(surface, seconds, now));
  function wake() {
    if (isShowing) {
      loop.wake();
    }
  }
  function lay() {
    fitSurface(surface);
    scene.fit(surface, isStill);
    scene.draw(surface);
  }
  function onPointerMove(x, y) {
    scene.pointerMoved?.(x, y);
    wake();
  }
  function onPointerLeave() {
    scene.pointerLeft?.();
    wake();
  }
  function show() {
    isShowing = true;
    if (followsPointer) {
      stopPointer = watchPointer(canvas, onPointerMove, onPointerLeave);
    }
    loop.start();
  }
  function hide() {
    isShowing = false;
    stopPointer();
    stopPointer = idle;
    loop.stop();
  }
  function onShowing(isNowShowing) {
    if (isNowShowing) {
      show();
      return;
    }
    hide();
  }
  function onResize() {
    if (isFitted(surface)) {
      return;
    }
    lay();
    wake();
  }
  function reink() {
    const latest = inksOf(canvas);
    if (hasSameInks(inks, latest)) {
      return;
    }
    inks = latest;
    scene.ink(inks);
    scene.draw(surface);
    wake();
  }
  function refresh() {
    const isOutOfLoop = isStill || !isShowing;
    if (isOutOfLoop) {
      scene.draw(surface);
    }
    wake();
  }
  scene.ink(inks);
  lay();
  const stopSurface = watchSurface(canvas, onResize, reink);
  const stopShowing = watchShowing(canvas, onShowing);
  return {
    refresh,
    reink,
    dispose() {
      stopShowing();
      stopSurface();
      hide();
    },
  };
}
function mountStage(canvas, scene, options) {
  const surface = createSurface(canvas);
  if (!surface) {
    return null;
  }
  return stageOf(surface, scene, options);
}
"#;

/// Everything a stage script declares before it mounts a scene.
pub fn stage_js() -> String {
    format!("{POINTER_JS}{SHOWING_JS}{FRAME_LOOP_JS}{SURFACE_JS}{STAGE_JS}")
}
