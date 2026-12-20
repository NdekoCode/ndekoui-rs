//! Frames at thirty a second at most, for a background drawn on a canvas,
//! as page JavaScript a stage declares before it uses it.

/// `NEXT_FRAME`, `AT_REST` and `createFrameLoop(onFrame)`.
///
/// Between two frames there is one timer and no animation frame, so a
/// 120 Hz screen does not run four rounds of main-thread work for one
/// frame drawn. `onFrame(seconds, now)` draws one frame and answers how
/// many milliseconds it can wait for the next: `NEXT_FRAME` while the
/// picture moves, `AT_REST` once it rests, when nothing is asked for until
/// `wake`. A frame that comes late moves the picture no further than 50ms
/// would. Stopped or at rest, the loop holds no timer and asks for no
/// frame.
pub const FRAME_LOOP_JS: &str = r#"
const FRAMES_PER_SECOND = 30;
const FRAME_MS = 1000 / FRAMES_PER_SECOND;
const REFRESH_LEAD_MS = 5;
const TIMER_MS = FRAME_MS - REFRESH_LEAD_MS;
const MAX_STEP_S = 0.05;
const NEXT_FRAME = 0;
const AT_REST = Number.POSITIVE_INFINITY;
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
    const wait = onFrame(seconds, now);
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
    const now = performance.now();
    isStarted = true;
    lastFrameAt = now - FRAME_MS;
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
"#;
