// The drag of one element, as motion 14.9.1's drag moves it. The script
// follows the pointer and draws the element, since Dioxus desktop and
// mobile run Rust outside the webview. Rust computes the element's release
// and glides with ndekoui-core and sends them back as one value per
// millisecond, which the script plays once a frame, at whole milliseconds
// as motion samples them. The pointer's path, its speed and the elastic
// pull past the bounds repeat motion's PanSession, getVelocity,
// applyConstraints and calcViewportConstraints, as `drag.rs` in
// ndekoui-core ports them.
const mark = "__MARK__";
const element = document.querySelector(`[data-ndekoui-drag="${mark}"]`);
if (!element) {
  return;
}
const threshold = 3;
// Marks the element while a drag holds it, so a slide of its list leaves
// it under the pointer.
const heldMark = "data-ndekoui-drag-held";
const pathWindow = 100;
const valueWindow = 30;
const millisecondsPerSecond = 1000;
const textInputs = new Set(["INPUT", "SELECT", "TEXTAREA"]);
const scrollingOverflows = new Set(["auto", "scroll"]);
const axes = ["x", "y"];
const passiveCapture = { capture: true, passive: true };
// The axes a drag holds on the page, as motion's drag lock.
globalThis.ndekouiDragAxes ??= { x: false, y: false };
const held = globalThis.ndekouiDragAxes;
let options = null;
let session = null;
let lock = null;
let isDragging = false;
let origin = { x: 0, y: 0 };
let bounds = null;
const offset = { x: 0, y: 0 };
const speeds = { x: speedAt(0), y: speedAt(0) };
let playing = null;
// Whether the list moves the element to another place, which the page
// does not show yet, and where the element stood before, as
// Reorder.Group waits for its render.
let isReordering = false;
let layoutBefore = null;
let request = null;
let requestCount = 0;
let isOpen = true;

// The speed of a value, as motion's MotionValue measures it.
function speedAt(value) {
  const time = performance.now();
  return { current: value, updatedAt: time, previous: undefined, previousAt: time };
}

// The changes of one frame share its time, and the speed reads the last.
function setSpeed(speed, value, time) {
  const isNewFrame = speed.updatedAt !== time;
  if (isNewFrame) {
    speed.previous = speed.current;
    speed.previousAt = speed.updatedAt;
  }
  speed.current = value;
  speed.updatedAt = time;
}

function velocityOf(speed, time) {
  const hasPrevious = speed.previous !== undefined;
  if (!hasPrevious) {
    return 0;
  }
  const age = time - speed.updatedAt;
  const isStale = age > valueWindow;
  if (isStale) {
    return 0;
  }
  const gap = speed.updatedAt - speed.previousAt;
  const span = Math.min(gap, valueWindow);
  if (!span) {
    return 0;
  }
  const change = speed.current - speed.previous;
  const framesPerSecond = millisecondsPerSecond / span;
  return change * framesPerSecond;
}

function between(from, to) {
  const x = to.x - from.x;
  const y = to.y - from.y;
  return { x, y };
}

// As motion's getVelocity, over the last 100 ms of the path.
function velocityOfPath(history) {
  const count = history.length;
  const zero = { x: 0, y: 0 };
  if (count < 2) {
    return zero;
  }
  const last = history[count - 1];
  let index = count - 1;
  let reference = null;
  while (index >= 0) {
    reference = history[index];
    const age = last.timestamp - reference.timestamp;
    const isOlder = age > pathWindow;
    if (isOlder) {
      break;
    }
    index -= 1;
  }
  const pressAge = last.timestamp - history[0].timestamp;
  const isPress = reference === history[0];
  const hasMore = count > 2;
  const longestWindow = pathWindow * 2;
  const isStale = pressAge > longestWindow;
  const skipsPress = isPress && hasMore && isStale;
  if (skipsPress) {
    reference = history[1];
  }
  const elapsed = last.timestamp - reference.timestamp;
  const seconds = elapsed / millisecondsPerSecond;
  if (seconds === 0) {
    return zero;
  }
  const travel = between(reference, last);
  let x = travel.x / seconds;
  let y = travel.y / seconds;
  if (x === Infinity) {
    x = 0;
  }
  if (y === Infinity) {
    y = 0;
  }
  return { x, y };
}

// As motion's getPanInfo.
function panInfoOf(point, history) {
  const last = history[history.length - 1];
  const delta = between(last, point);
  const offset = between(history[0], point);
  const velocity = velocityOfPath(history);
  return { point, delta, offset, velocity };
}

function isPrimaryPointer(event) {
  const isMouse = event.pointerType === "mouse";
  if (isMouse) {
    const hasButton = typeof event.button === "number";
    if (!hasButton) {
      return true;
    }
    return event.button <= 0;
  }
  return event.isPrimary !== false;
}

function pagePointOf(event) {
  return { x: event.pageX, y: event.pageY };
}

function movesAlong(direction, axis) {
  const isBoth = direction === "both";
  if (isBoth) {
    return true;
  }
  return direction === axis;
}

function mix(from, to, progress) {
  const span = to - from;
  const part = span * progress;
  return from + part;
}

// As motion's applyConstraints.
function constrain(point, axisBounds, elastic) {
  const hasMin = axisBounds.min !== null;
  const isBelow = hasMin && point < axisBounds.min;
  if (isBelow) {
    return mix(axisBounds.min, point, elastic.min);
  }
  const hasMax = axisBounds.max !== null;
  const isAbove = hasMax && point > axisBounds.max;
  if (isAbove) {
    return mix(axisBounds.max, point, elastic.max);
  }
  return point;
}

// As motion's calcViewportAxisConstraints.
function boundsInside(start, length, containerStart, containerLength) {
  const end = start + length;
  const containerEnd = containerStart + containerLength;
  let min = containerStart - start;
  let max = containerEnd - end;
  const isContainerSmaller = containerLength < length;
  if (isContainerSmaller) {
    const swapped = min;
    min = max;
    max = swapped;
  }
  return { min, max };
}

function resolveBounds() {
  const limits = options.limits;
  const isBounded = limits.kind === "bounds";
  if (isBounded) {
    return { x: limits.x, y: limits.y };
  }
  const isInside = limits.kind === "inside";
  if (!isInside) {
    return null;
  }
  const area = document.querySelector(`[data-ndekoui-drag-area="${limits.area}"]`);
  if (!area) {
    return null;
  }
  const drawn = element.getBoundingClientRect();
  const container = area.getBoundingClientRect();
  const left = drawn.left - offset.x;
  const top = drawn.top - offset.y;
  const x = boundsInside(left, drawn.width, container.left, container.width);
  const y = boundsInside(top, drawn.height, container.top, container.height);
  return { x, y };
}

function takeLock(direction) {
  const movesX = movesAlong(direction, "x");
  const movesY = movesAlong(direction, "y");
  const isXTaken = movesX && held.x;
  const isYTaken = movesY && held.y;
  const isTaken = isXTaken || isYTaken;
  if (isTaken) {
    return null;
  }
  held.x = held.x || movesX;
  held.y = held.y || movesY;
  return { x: movesX, y: movesY };
}

function releaseLock() {
  if (!lock) {
    return;
  }
  held.x = held.x && !lock.x;
  held.y = held.y && !lock.y;
  lock = null;
}

function send(message) {
  dioxus.send(message);
}

// Draws the element, as of `time`.
function draw(time) {
  setSpeed(speeds.x, offset.x, time);
  setSpeed(speeds.y, offset.y, time);
  element.style.translate = `${offset.x}px ${offset.y}px`;
}

function isScrollingBox(box) {
  const style = getComputedStyle(box);
  const scrollsX = scrollingOverflows.has(style.overflowX);
  const scrollsY = scrollingOverflows.has(style.overflowY);
  return scrollsX || scrollsY;
}

function windowScroll() {
  return { x: window.scrollX, y: window.scrollY };
}

// Where the window and the boxes around the element were scrolled, as
// motion's startScrollTracking records them.
function scrollTrack() {
  const boxes = new Map();
  let current = element.parentElement;
  while (current) {
    const scrolls = isScrollingBox(current);
    if (scrolls) {
      boxes.set(current, { x: current.scrollLeft, y: current.scrollTop });
    }
    current = current.parentElement;
  }
  return { window: windowScroll(), boxes };
}

// Follows a pressed pointer, as motion's PanSession starts.
function startSession(event) {
  const isPrimary = isPrimaryPointer(event);
  if (!isPrimary) {
    return;
  }
  endSession();
  stopPlaying();
  const point = pagePointOf(event);
  const timestamp = performance.now();
  const press = { x: point.x, y: point.y, timestamp };
  session = {
    history: [press],
    lastMove: null,
    hasPendingMove: false,
    isStarted: false,
    frame: 0,
    scroll: scrollTrack(),
  };
  addEventListener("pointermove", onPointerMove, passiveCapture);
  addEventListener("pointerup", onPointerUp, passiveCapture);
  addEventListener("pointercancel", onPointerCancel, passiveCapture);
  addEventListener("scroll", onBoxScroll, { capture: true });
  addEventListener("scroll", onWindowScroll);
}

// Stops following the pointer, as motion's end.
function endSession() {
  if (!session) {
    return;
  }
  cancelAnimationFrame(session.frame);
  session = null;
  removeEventListener("pointermove", onPointerMove, passiveCapture);
  removeEventListener("pointerup", onPointerUp, passiveCapture);
  removeEventListener("pointercancel", onPointerCancel, passiveCapture);
  removeEventListener("scroll", onBoxScroll, { capture: true });
  removeEventListener("scroll", onWindowScroll);
}

function onPointerMove(event) {
  const isPrimary = isPrimaryPointer(event);
  if (!isPrimary) {
    return;
  }
  onWindowScroll();
  session.lastMove = pagePointOf(event);
  session.hasPendingMove = true;
  readFrames();
}

// Reads the pointer at every frame from now on, as motion keeps its
// update alive until the press ends.
function readFrames() {
  const isReading = session.frame !== 0;
  if (isReading) {
    return;
  }
  session.frame = requestAnimationFrame(pathFrame);
}

function pathFrame() {
  if (!session) {
    return;
  }
  const time = performance.now();
  keepPlace(time);
  updatePoint(time);
  if (!session) {
    return;
  }
  session.frame = requestAnimationFrame(pathFrame);
}

// As motion's updatePoint: the press becomes a drag past 3 pixels, then
// the element follows.
function updatePoint(time) {
  const point = session.lastMove;
  if (!point) {
    return;
  }
  session.hasPendingMove = false;
  const info = panInfoOf(point, session.history);
  const wasStarted = session.isStarted;
  const across = info.offset.x * info.offset.x;
  const down = info.offset.y * info.offset.y;
  const distance = Math.sqrt(across + down);
  const isPastThreshold = distance >= threshold;
  const isStillAPress = !wasStarted && !isPastThreshold;
  if (isStillAPress) {
    return;
  }
  session.history.push({ x: point.x, y: point.y, timestamp: time });
  session.isStarted = true;
  if (!wasStarted) {
    beginDrag(info);
  }
  follow(info, time);
}

// As motion's onStart.
function beginDrag(info) {
  const direction = options.direction;
  if (!direction) {
    return;
  }
  lock = takeLock(direction);
  if (!lock) {
    return;
  }
  isDragging = true;
  element.setAttribute(heldMark, "");
  isReordering = false;
  layoutBefore = null;
  bounds = resolveBounds();
  origin = { x: offset.x, y: offset.y };
  send({ kind: "start", info });
}

// As motion's onMove.
function follow(info, time) {
  if (!lock) {
    return;
  }
  const direction = options.direction;
  for (const axis of axes) {
    const moves = movesAlong(direction, axis);
    if (!moves) {
      continue;
    }
    const wanted = origin[axis] + info.offset[axis];
    let value = wanted;
    const axisBounds = bounds?.[axis];
    if (axisBounds) {
      value = constrain(wanted, axisBounds, options.elastic[axis]);
    }
    offset[axis] = value;
  }
  draw(time);
  send({ kind: "drag", info, x: offset.x, y: offset.y });
  if (options.reorders) {
    reorder(info);
  }
}

// Where an element stands in its list's layout, without the transforms
// drawn on it, as motion measures a layout.
function layoutPointOf(item) {
  return { x: item.offsetLeft, y: item.offsetTop };
}

function layoutSpanOf(item, axis) {
  if (axis === "x") {
    return { start: item.offsetLeft, end: item.offsetLeft + item.offsetWidth };
  }
  return { start: item.offsetTop, end: item.offsetTop + item.offsetHeight };
}

// The index of the next item in the way the dragged one moves.
function nextIndexOf(index, movesForward) {
  if (movesForward) {
    return index + 1;
  }
  return index - 1;
}

// As motion's checkReorder: the item goes one place on once its edge
// passes the middle of the next item in the way it moves.
function reorderTarget(items, index, axis, velocity) {
  const movesForward = velocity > 0;
  const target = nextIndexOf(index, movesForward);
  const next = items[target];
  if (!next) {
    return null;
  }
  const item = layoutSpanOf(items[index], axis);
  const nextSpan = layoutSpanOf(next, axis);
  const nextMiddle = (nextSpan.start + nextSpan.end) / 2;
  const moved = offset[axis];
  let passes = item.start + moved < nextMiddle;
  if (movesForward) {
    passes = item.end + moved > nextMiddle;
  }
  if (!passes) {
    return null;
  }
  return target;
}

// As motion's Reorder.Group, once per render: the element trades places
// with the sibling it is dragged past the middle of.
function reorder(info) {
  const axis = options.direction;
  const isListAxis = axis === "x" || axis === "y";
  if (!isListAxis || isReordering) {
    return;
  }
  const velocity = info.velocity[axis];
  if (!velocity) {
    return;
  }
  const list = element.parentElement;
  if (!list) {
    return;
  }
  const items = [...list.children];
  const index = items.indexOf(element);
  const target = reorderTarget(items, index, axis, velocity);
  if (target === null) {
    return;
  }
  isReordering = true;
  layoutBefore = layoutPointOf(element);
  send({ kind: "reorder", from: index, to: target });
}

// Keeps the element where it is drawn once the page shows its new place,
// as motion moves a dragged element's origin with its layout. It runs at
// the start of each frame, before the list's children slide.
function keepPlace(time) {
  if (!layoutBefore) {
    return;
  }
  const after = layoutPointOf(element);
  const movedX = after.x - layoutBefore.x;
  const movedY = after.y - layoutBefore.y;
  const hasMoved = movedX !== 0 || movedY !== 0;
  if (!hasMoved) {
    return;
  }
  layoutBefore = null;
  isReordering = false;
  if (!isDragging) {
    return;
  }
  origin = { x: origin.x - movedX, y: origin.y - movedY };
  offset.x -= movedX;
  offset.y -= movedY;
  draw(time);
}

function onPointerUp(event) {
  const isPrimary = isPrimaryPointer(event);
  if (isPrimary) {
    endPress(event, false);
  }
}

function onPointerCancel(event) {
  const isPrimary = isPrimaryPointer(event);
  if (isPrimary) {
    endPress(event, true);
  }
}

// As motion's handlePointerUp.
function endPress(event, isCancel) {
  if (!session) {
    return;
  }
  if (session.hasPendingMove) {
    const time = performance.now();
    updatePoint(time);
  }
  const ended = session;
  endSession();
  const needsResume = options.snapsToOrigin || !ended.isStarted;
  if (needsResume) {
    resume();
  }
  const lastMove = ended.lastMove;
  if (!lastMove) {
    return;
  }
  let point = pagePointOf(event);
  if (isCancel) {
    point = lastMove;
  }
  const info = panInfoOf(point, ended.history);
  finishDrag(info);
}

// As motion's stop: the release starts, and Rust hears of the end once
// the release's first frame is drawn.
function finishDrag(info) {
  const wasDragging = isDragging;
  isDragging = false;
  element.removeAttribute(heldMark);
  endSession();
  releaseLock();
  if (!wasDragging) {
    return;
  }
  requestRelease(info.velocity, info);
}

// As motion's resumeAnimation, after a press that did not become a drag.
function resume() {
  const hasBounds = bounds !== null;
  const needsRelease = options.snapsToOrigin || hasBounds;
  if (needsRelease) {
    requestRelease({ x: 0, y: 0 }, null);
  }
}

// Asks Rust for the release, dated from now. Rust hears of the drag's
// `end` once the release's first frame is drawn, as motion calls
// onDragEnd after rendering that frame.
function requestRelease(velocity, end) {
  const time = performance.now();
  const message = { kind: "release", x: offset.x, y: offset.y, velocity, bounds };
  ask(message, end, time);
}

// Asks Rust for a glide from where the element is, with its speed.
function requestGlide(token) {
  const time = performance.now();
  const speedX = velocityOf(speeds.x, time);
  const speedY = velocityOf(speeds.y, time);
  const velocity = { x: speedX, y: speedY };
  const message = { kind: "glide", token, x: offset.x, y: offset.y, velocity };
  ask(message, null, time);
}

// Sends a request that replaces the one awaited, dated from `time`.
function ask(message, end, time) {
  sendEnd();
  requestCount += 1;
  const id = requestCount;
  request = { id, time, end };
  send({ ...message, id });
}

// Tells Rust at once of the end that the awaited request still holds.
function sendEnd() {
  const end = request?.end;
  if (!end) {
    return;
  }
  request.end = null;
  send({ kind: "end", info: end });
}

function stopPlaying() {
  sendEnd();
  request = null;
  if (!playing) {
    return;
  }
  cancelAnimationFrame(playing.frame);
  playing = null;
}

// Plays the values Rust sent for the latest request, from its time.
function play(message) {
  const isAwaited = request !== null && request.id === message.id;
  if (!isAwaited) {
    return;
  }
  const start = request.time;
  const end = request.end;
  request.end = null;
  stopPlaying();
  playing = { start, x: message.x, y: message.y, frame: 0 };
  playing.frame = requestAnimationFrame(playFrame);
  if (end) {
    requestAnimationFrame(() => send({ kind: "end", info: end }));
  }
}

function playFrame() {
  if (!playing) {
    return;
  }
  const time = performance.now();
  const elapsed = Math.round(time - playing.start);
  const index = Math.max(elapsed, 0);
  let isDone = true;
  for (const axis of axes) {
    const values = playing[axis];
    if (!values) {
      continue;
    }
    const last = values.length - 1;
    const at = Math.min(index, last);
    offset[axis] = values[at];
    const hasEnded = index >= last;
    isDone = isDone && hasEnded;
  }
  draw(time);
  send({ kind: "frame", x: offset.x, y: offset.y });
  if (isDone) {
    playing = null;
    return;
  }
  playing.frame = requestAnimationFrame(playFrame);
}

// Follows the window's scroll under a still pointer, as motion's
// handleScroll(window).
function onWindowScroll() {
  if (!session) {
    return;
  }
  const scrolled = windowScroll();
  const shift = between(session.scroll.window, scrolled);
  const isStill = shift.x === 0 && shift.y === 0;
  if (isStill) {
    return;
  }
  const lastMove = session.lastMove;
  if (lastMove) {
    lastMove.x += shift.x;
    lastMove.y += shift.y;
  }
  session.scroll.window = scrolled;
  readFrames();
}

// Follows the scroll of a box around the element, as motion's
// handleScroll: where the drag started moves against it.
function onBoxScroll(event) {
  if (!session) {
    return;
  }
  const box = event.target;
  const at = session.scroll.boxes.get(box);
  if (!at) {
    return;
  }
  const scrolled = { x: box.scrollLeft, y: box.scrollTop };
  const shift = between(at, scrolled);
  const isStill = shift.x === 0 && shift.y === 0;
  if (isStill) {
    return;
  }
  const press = session.history[0];
  press.x -= shift.x;
  press.y -= shift.y;
  session.scroll.boxes.set(box, scrolled);
  readFrames();
}

function isTextInput(target) {
  const isField = textInputs.has(target.tagName);
  return isField || target.isContentEditable === true;
}

// The element's own press, as motion's drag listener: a press on a field
// inside it is left to typing.
function onPress(event) {
  const target = event.target;
  const isOn = options.direction !== null && options.listens;
  if (!isOn) {
    return;
  }
  const isInside = target !== element;
  const isTyping = isInside && isTextInput(target);
  if (isTyping) {
    return;
  }
  startSession(event);
}

// What motion renders on an element that a press drags: the touch action
// that keeps the page scrolling across the drag, no text selection and no
// native drag.
function writeDragStyles() {
  const style = element.style;
  const isOn = options.direction !== null && options.listens;
  if (!isOn) {
    style.removeProperty("touch-action");
    style.removeProperty("user-select");
    style.removeProperty("-webkit-user-select");
    style.removeProperty("-webkit-touch-callout");
    element.removeAttribute("draggable");
    return;
  }
  style.setProperty("touch-action", options.touchAction);
  style.setProperty("user-select", "none");
  style.setProperty("-webkit-user-select", "none");
  style.setProperty("-webkit-touch-callout", "none");
  element.setAttribute("draggable", "false");
}

function close() {
  isOpen = false;
  endSession();
  stopPlaying();
  releaseLock();
  element.removeEventListener("pointerdown", onPress);
}

// Rust sends the options first.
const opening = await dioxus.recv();
options = opening.options;
writeDragStyles();
element.addEventListener("pointerdown", onPress);
while (isOpen) {
  const message = await dioxus.recv();
  switch (message.kind) {
    case "options":
      options = message.options;
      writeDragStyles();
      break;
    // A press the page hands over, as motion's dragControls.start.
    case "press":
      startSession(message.press);
      break;
    case "animate":
      requestGlide(message.token);
      break;
    case "play":
      play(message);
      break;
    case "stop":
      stopPlaying();
      break;
    case "close":
      close();
      break;
  }
}
