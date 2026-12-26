use super::frame_loop::FRAME_LOOP_JS;
use super::pointer::POINTER_JS;
use super::showing::SHOWING_JS;
use super::surface::SURFACE_JS;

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

pub fn stage_js() -> String {
    format!("{POINTER_JS}{SHOWING_JS}{FRAME_LOOP_JS}{SURFACE_JS}{STAGE_JS}")
}
