//! The stage of the point field, as page JavaScript: Dioxus desktop and
//! mobile run Rust outside the webview, so the canvas is drawn in the page.

/// `mountStage(canvas, scene, { isStill })` and what it needs. It sizes the
/// canvas to its box and the screen density, reads the hue from the canvas
/// `color` and the neutral from its `text-decoration-color`, follows size,
/// theme and density changes, and runs the scene at 24 frames a second only
/// while the canvas shows and motion is allowed. Scroll wakes the loop. A
/// scene is `{ ink(inks), fit(surface, isStill), draw(surface),
/// step(surface, seconds) }`; `step` gives back how long to wait for the
/// next frame, `NEXT_FRAME` or `AT_REST`.
pub const CANVAS_STAGE_JS: &str = r#"
const MAX_PIXEL_RATIO = 2;
const FRAMES_PER_SECOND = 24;
const FRAME_MS = 1000 / FRAMES_PER_SECOND;
const REFRESH_LEAD_MS = 5;
const TIMER_MS = FRAME_MS - REFRESH_LEAD_MS;
const MAX_STEP_S = 0.05;
const THEME_WATCH = {
  attributes: true,
  attributeFilter: ["class", "data-theme"],
};
const DARK_SCHEME = "(prefers-color-scheme: dark)";
const NEXT_FRAME = 0;
const AT_REST = Number.POSITIVE_INFINITY;
function pixelRatioOf() {
  const screenRatio = window.devicePixelRatio || 1;
  return Math.min(screenRatio, MAX_PIXEL_RATIO);
}
function createSurface(canvas) {
  const pen = canvas.getContext("2d");
  if (!pen) {
    return null;
  }
  return { canvas, pen, width: 0, height: 0, pixelRatio: 1 };
}
function fitSurface(surface) {
  const { canvas, pen } = surface;
  const pixelRatio = pixelRatioOf();
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  surface.width = width;
  surface.height = height;
  surface.pixelRatio = pixelRatio;
  canvas.width = Math.round(width * pixelRatio);
  canvas.height = Math.round(height * pixelRatio);
  pen.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
}
function isFitted(surface) {
  const { canvas } = surface;
  const hasWidth = surface.width === canvas.clientWidth;
  const hasHeight = surface.height === canvas.clientHeight;
  const hasRatio = surface.pixelRatio === pixelRatioOf();
  const hasSize = hasWidth && hasHeight;
  return hasSize && hasRatio;
}
function wipeSurface(surface) {
  surface.pen.globalAlpha = 1;
  surface.pen.clearRect(0, 0, surface.width, surface.height);
}
function inksOf(canvas) {
  const style = getComputedStyle(canvas);
  return { hue: style.color, neutral: style.textDecorationColor };
}
function hasSameInks(first, second) {
  const hasSameHue = first.hue === second.hue;
  const hasSameNeutral = first.neutral === second.neutral;
  return hasSameHue && hasSameNeutral;
}
function densityQueryOf() {
  return `(resolution: ${window.devicePixelRatio}dppx)`;
}
function watchSurface(canvas, onResize, onTheme) {
  const sizeObserver = new ResizeObserver(() => onResize());
  const themeObserver = new MutationObserver(() => onTheme());
  const scheme = window.matchMedia(DARK_SCHEME);
  let density = window.matchMedia(densityQueryOf());
  function onScheme() {
    onTheme();
  }
  function onDensity() {
    density.removeEventListener("change", onDensity);
    density = window.matchMedia(densityQueryOf());
    density.addEventListener("change", onDensity);
    onResize();
  }
  sizeObserver.observe(canvas);
  themeObserver.observe(document.documentElement, THEME_WATCH);
  themeObserver.observe(document.body, THEME_WATCH);
  scheme.addEventListener("change", onScheme);
  density.addEventListener("change", onDensity);
  return () => {
    sizeObserver.disconnect();
    themeObserver.disconnect();
    scheme.removeEventListener("change", onScheme);
    density.removeEventListener("change", onDensity);
  };
}
function watchShowing(element, onChange) {
  let isOnScreen = false;
  let wasShowing = false;
  function report() {
    const isTabShown = document.visibilityState === "visible";
    const isShowing = isOnScreen && isTabShown;
    if (isShowing === wasShowing) {
      return;
    }
    wasShowing = isShowing;
    onChange(isShowing);
  }
  function onCrossing(entries) {
    const latest = entries.at(-1);
    if (!latest) {
      return;
    }
    isOnScreen = latest.isIntersecting;
    report();
  }
  const observer = new IntersectionObserver(onCrossing);
  observer.observe(element);
  document.addEventListener("visibilitychange", report);
  return () => {
    observer.disconnect();
    document.removeEventListener("visibilitychange", report);
  };
}
function createFrameLoop(onFrame) {
  let frame = 0;
  let timer;
  let isStarted = false;
  let lastFrameAt = 0;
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
  function schedule(wait) {
    clearPending();
    const now = performance.now();
    const sinceFrame = now - lastFrameAt;
    const untilCap = TIMER_MS - sinceFrame;
    const delay = Math.max(wait, untilCap);
    if (delay <= 0) {
      askForFrame();
      return;
    }
    timer = setTimeout(askForFrame, delay);
  }
  function tick(now) {
    frame = 0;
    const elapsedMs = now - lastFrameAt;
    const elapsed = elapsedMs / 1000;
    const forward = Math.max(0, elapsed);
    const seconds = Math.min(forward, MAX_STEP_S);
    lastFrameAt = now;
    const wait = onFrame(seconds);
    const isResting = wait === AT_REST;
    if (isResting || !isStarted) {
      return;
    }
    schedule(wait);
  }
  function start() {
    if (isStarted) {
      return;
    }
    isStarted = true;
    lastFrameAt = performance.now() - FRAME_MS;
    schedule(NEXT_FRAME);
  }
  function stop() {
    isStarted = false;
    clearPending();
  }
  function wake() {
    const isFrameComing = frame !== 0;
    if (!isStarted || isFrameComing) {
      return;
    }
    schedule(NEXT_FRAME);
  }
  return { start, stop, wake };
}
function stageOf(surface, scene, { isStill }) {
  const { canvas } = surface;
  let inks = inksOf(canvas);
  const loop = createFrameLoop((seconds) => scene.step(surface, seconds));
  function lay() {
    fitSurface(surface);
    scene.fit(surface, isStill);
    scene.draw(surface);
  }
  function onResize() {
    if (isFitted(surface)) {
      return;
    }
    lay();
    loop.wake();
  }
  function onTheme() {
    const latest = inksOf(canvas);
    if (hasSameInks(inks, latest)) {
      return;
    }
    inks = latest;
    scene.ink(inks);
    scene.draw(surface);
    loop.wake();
  }
  function onScroll() {
    loop.wake();
  }
  function onShowing(isShowing) {
    if (isShowing && !isStill) {
      window.addEventListener("scroll", onScroll, { passive: true });
      loop.start();
      return;
    }
    window.removeEventListener("scroll", onScroll);
    loop.stop();
  }
  scene.ink(inks);
  lay();
  const stopSurface = watchSurface(canvas, onResize, onTheme);
  const stopShowing = watchShowing(canvas, onShowing);
  return {
    dispose() {
      stopShowing();
      stopSurface();
      window.removeEventListener("scroll", onScroll);
      loop.stop();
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
