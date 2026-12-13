// The sensors of one drag and drop context, as @dnd-kit/core 6.3.1's
// MouseSensor, TouchSensor and KeyboardSensor follow a press. The script
// listens to presses on the context's handles, turns a press into a drag
// once its activation is met (a distance for a mouse, a held delay for a
// finger), and measures the context's marked elements, since Dioxus
// desktop and mobile run Rust outside the webview. Rust finds the
// droppable the drag is over with ndekoui-core and draws the items. A
// measured box leaves out the element's own transform, as dnd-kit's
// getTransformAgnosticClientRect.
const context = "__CONTEXT__";
const markAttribute = "data-ndekoui-dnd";
const handleAttribute = "data-ndekoui-dnd-handle";
const markSelector = `[${markAttribute}^="${context}:"]`;
const handleSelector = `[${handleAttribute}^="${context}:"]`;
const focusableSelector =
  "a,frame,iframe,input:not([type=hidden]):not(:disabled),select:not(:disabled),textarea:not(:disabled),button:not(:disabled),*[tabindex]";
const startCodes = ["Space", "Enter"];
const endCodes = ["Space", "Enter", "Tab"];
const cancelCode = "Escape";
const arrowCodes = ["ArrowDown", "ArrowRight", "ArrowUp", "ArrowLeft"];
const secondaryButton = 2;
// How long the click that follows a drag stays swallowed.
const clickGuardMs = 50;
let options = null;
// A pointer press: the id it drags, where it went down, its activation,
// whether it became a drag, and its delay's timer.
let press = null;
// A keyboard drag: the id it drags.
let keyboard = null;
// The element a keyboard drag started on, for the focus once it ends.
let pressedTarget = null;
let listeners = [];
let moveFrame = null;
let lastPoint = null;
let dimmed = null;
let isOpen = true;

function preventDefault(event) {
  event.preventDefault();
}

function stopPropagation(event) {
  event.stopPropagation();
}

function listen(target, type, handler, settings) {
  target.addEventListener(type, handler, settings);
  listeners.push([target, type, handler, settings]);
}

function releaseListeners() {
  for (const [target, type, handler, settings] of listeners) {
    target.removeEventListener(type, handler, settings);
  }
  listeners = [];
}

// The id and kind a mark names: context:instance:kind:id.
function parseMark(value) {
  const parts = value.split(":");
  const kind = parts[2];
  const id = parts.slice(3).join(":");
  return { kind, id };
}

// The translation of the element's own transform, as dnd-kit's
// parseTransform reads matrix() and matrix3d().
function translationOf(element) {
  const transform = getComputedStyle(element).transform;
  const isMatrix3d = transform.startsWith("matrix3d(");
  const isMatrix = transform.startsWith("matrix(");
  if (!isMatrix3d && !isMatrix) {
    return { x: 0, y: 0 };
  }
  const inner = transform.slice(transform.indexOf("(") + 1, -1);
  const values = inner.split(",").map(Number);
  if (isMatrix3d) {
    return { x: values[12], y: values[13] };
  }
  return { x: values[4], y: values[5] };
}

function boxOf(element) {
  const rect = element.getBoundingClientRect();
  const shift = translationOf(element);
  return {
    left: rect.left - shift.x,
    top: rect.top - shift.y,
    width: rect.width,
    height: rect.height,
  };
}

// Every marked element of the context with its box, in the page's order.
function measure() {
  const measured = [];
  for (const element of document.querySelectorAll(markSelector)) {
    const mark = element.getAttribute(markAttribute);
    measured.push({ mark, rect: boxOf(element) });
  }
  return measured;
}

// The element dragged as `id`: the last of that id, as dnd-kit keeps the
// last node a draggable registered.
function dragNode(id) {
  let found = null;
  for (const element of document.querySelectorAll(markSelector)) {
    const mark = parseMark(element.getAttribute(markAttribute));
    const isDraggable = mark.kind !== "drop";
    if (isDraggable && mark.id === id) {
      found = element;
    }
  }
  return found;
}

// The id whose handle the event's target is in, unless a press or a drag
// is under way, or another handler took the event.
function pressedId(event) {
  if (event.defaultPrevented) {
    return null;
  }
  if (press !== null || keyboard !== null) {
    return null;
  }
  const target = event.target;
  if (!(target instanceof Element)) {
    return null;
  }
  const handle = target.closest(handleSelector);
  if (!handle) {
    return null;
  }
  const value = handle.getAttribute(handleAttribute);
  return value.slice(value.indexOf(":") + 1);
}

function clearSelection() {
  const selection = window.getSelection();
  if (selection) {
    selection.removeAllRanges();
  }
}

function touchPoint(event) {
  const touch = event.touches[0] ?? event.changedTouches[0];
  return { x: touch.clientX, y: touch.clientY };
}

function hasExceededDistance(delta, measurement) {
  return Math.sqrt(delta.x ** 2 + delta.y ** 2) > measurement;
}

// Tells Rust a drag started, with the dragged element's box. Nothing
// starts when that element is gone.
function start(id, pointer) {
  const node = dragNode(id);
  if (!node) {
    return false;
  }
  dioxus.send({ kind: "start", id, rect: boxOf(node), pointer, measured: measure() });
  return true;
}

function guardClicks() {
  document.addEventListener("click", stopPropagation, { capture: true });
}

function releaseClickGuardLater() {
  setTimeout(() => {
    document.removeEventListener("click", stopPropagation, { capture: true });
  }, clickGuardMs);
}

// Turns the press into a drag, as dnd-kit's handleStart.
function activate() {
  if (press === null || press.isActive) {
    return;
  }
  press.isActive = true;
  guardClicks();
  clearSelection();
  listen(document, "selectionchange", clearSelection);
  const hasStarted = start(press.id, press.initial);
  if (!hasStarted) {
    finish(null);
  }
}

function sendMove() {
  moveFrame = null;
  if (press === null || lastPoint === null) {
    return;
  }
  dioxus.send({ kind: "move", x: lastPoint.x, y: lastPoint.y, measured: measure() });
}

function flushMove() {
  if (moveFrame === null) {
    return;
  }
  cancelAnimationFrame(moveFrame);
  sendMove();
}

function pointerMoved(event, point) {
  if (press === null) {
    return;
  }
  if (!press.isActive) {
    const delta = { x: press.initial.x - point.x, y: press.initial.y - point.y };
    const activation = press.activation;
    if (activation.kind === "distance" && hasExceededDistance(delta, activation.distance)) {
      activate();
    }
    if (activation.kind === "delay" && hasExceededDistance(delta, activation.tolerance)) {
      finish("cancel");
    }
    return;
  }
  if (event.cancelable) {
    event.preventDefault();
  }
  lastPoint = point;
  if (moveFrame === null) {
    moveFrame = requestAnimationFrame(sendMove);
  }
}

function onMouseMove(event) {
  pointerMoved(event, { x: event.clientX, y: event.clientY });
}

function onTouchMove(event) {
  pointerMoved(event, touchPoint(event));
}

function onEnd() {
  finish("end");
}

function onCancel() {
  finish("cancel");
}

function onEscape(event) {
  if (event.code === cancelCode) {
    finish("cancel");
  }
}

// Ends the press or drag and tells Rust, once it was a drag.
function finish(kind) {
  const wasPointerDrag = press !== null && press.isActive;
  const wasDrag = wasPointerDrag || keyboard !== null;
  if (wasPointerDrag) {
    flushMove();
    releaseClickGuardLater();
  }
  if (press !== null && press.timer !== null) {
    clearTimeout(press.timer);
  }
  releaseListeners();
  press = null;
  keyboard = null;
  lastPoint = null;
  if (wasDrag && kind !== null) {
    dioxus.send({ kind });
  }
}

function beginPress(id, initial, activation, isTouch) {
  press = { id, initial, activation, isActive: false, timer: null };
  if (isTouch) {
    listen(window, "touchmove", onTouchMove, { passive: false });
    listen(window, "touchend", onEnd);
    listen(window, "touchcancel", onCancel);
  } else {
    listen(document, "mousemove", onMouseMove);
    listen(document, "mouseup", onEnd);
  }
  listen(window, "resize", onCancel);
  listen(window, "dragstart", preventDefault);
  listen(document, "visibilitychange", onCancel);
  listen(window, "contextmenu", preventDefault);
  listen(document, "keydown", onEscape);
  if (activation.kind === "immediate") {
    activate();
    return;
  }
  if (activation.kind === "delay") {
    press.timer = setTimeout(activate, activation.delay);
  }
}

function onMouseDown(event) {
  if (event.button === secondaryButton) {
    return;
  }
  const id = pressedId(event);
  if (id === null) {
    return;
  }
  beginPress(id, { x: event.clientX, y: event.clientY }, options.mouse, false);
}

function onTouchStart(event) {
  if (event.touches.length > 1) {
    return;
  }
  const id = pressedId(event);
  if (id === null) {
    return;
  }
  beginPress(id, touchPoint(event), options.touch, true);
}

// A key during a keyboard drag: ends it, cancels it, or goes to Rust,
// whose coordinate getter moves it.
function onDragKey(event) {
  const code = event.code;
  if (endCodes.includes(code)) {
    event.preventDefault();
    finish("end");
    return;
  }
  if (code === cancelCode) {
    event.preventDefault();
    finish("cancel");
    return;
  }
  if (arrowCodes.includes(code)) {
    event.preventDefault();
  }
  dioxus.send({ kind: "key", code, measured: measure() });
}

function listenToKeys() {
  if (keyboard === null) {
    return;
  }
  listen(document, "keydown", onDragKey);
  listen(window, "resize", onCancel);
  listen(document, "visibilitychange", onCancel);
}

// Space or Enter on a handle starts a keyboard drag. Its keys are
// listened to from the next turn, so this press does not drop it at once.
function onKeyDown(event) {
  if (!options.keyboard) {
    return;
  }
  if (!startCodes.includes(event.code)) {
    return;
  }
  const id = pressedId(event);
  if (id === null) {
    return;
  }
  event.preventDefault();
  const hasStarted = start(id, null);
  if (!hasStarted) {
    return;
  }
  keyboard = { id };
  pressedTarget = event.target;
  setTimeout(listenToKeys);
}

// Runs once the page has drawn what Rust changed.
function afterRender(task) {
  requestAnimationFrame(() => requestAnimationFrame(task));
}

function land(id) {
  const node = dragNode(id);
  let rect = null;
  if (node) {
    rect = boxOf(node);
  }
  dioxus.send({ kind: "landed", id, rect });
}

// Sets the dropped item's opacity for the glide, as
// defaultDropAnimationSideEffects.
function dim(id, opacity) {
  const node = dragNode(id);
  if (!node) {
    return;
  }
  const before = node.style.getPropertyValue("opacity");
  node.style.setProperty("opacity", opacity);
  dimmed = { node, before };
}

function undim() {
  if (dimmed === null) {
    return;
  }
  dimmed.node.style.setProperty("opacity", dimmed.before);
  dimmed = null;
}

// Gives the focus back after a keyboard drag, as dnd-kit's RestoreFocus.
function restoreFocus(id) {
  const target = pressedTarget;
  pressedTarget = null;
  if (target !== null && document.activeElement === target) {
    return;
  }
  const node = dragNode(id);
  if (!node) {
    return;
  }
  let focusable = node.querySelector(focusableSelector);
  if (node.matches(focusableSelector)) {
    focusable = node;
  }
  if (focusable) {
    focusable.focus();
  }
}

// An item its list moved starts from where it was drawn and glides to its
// new place, as useDerivedTransform.
function flip(message) {
  const element = document.querySelector(`[${markAttribute}="${message.mark}"]`);
  if (!element) {
    return;
  }
  const now = boxOf(element);
  const x = message.before.left - now.left;
  const y = message.before.top - now.top;
  if (x === 0 && y === 0) {
    return;
  }
  // One keyframe at the start: the item glides from there to where its
  // style puts it.
  const from = { transform: `translate3d(${Math.round(x)}px, ${Math.round(y)}px, 0)`, offset: 0 };
  element.animate([from], { duration: message.duration, easing: message.easing });
}

function close() {
  isOpen = false;
  finish(null);
  undim();
  document.removeEventListener("mousedown", onMouseDown);
  document.removeEventListener("touchstart", onTouchStart, { passive: true });
  document.removeEventListener("keydown", onKeyDown);
}

// Rust sends the options first.
const opening = await dioxus.recv();
options = opening.options;
document.addEventListener("mousedown", onMouseDown);
document.addEventListener("touchstart", onTouchStart, { passive: true });
document.addEventListener("keydown", onKeyDown);
while (isOpen) {
  const message = await dioxus.recv();
  switch (message.kind) {
    case "options":
      options = message.options;
      break;
    case "measure":
      afterRender(() => dioxus.send({ kind: "measured", measured: measure() }));
      break;
    case "settle":
      afterRender(() => land(message.id));
      break;
    case "dim":
      dim(message.id, message.opacity);
      break;
    case "undim":
      undim();
      break;
    case "focus":
      afterRender(() => restoreFocus(message.id));
      break;
    case "flip":
      flip(message);
      break;
    case "close":
      close();
      break;
  }
}
