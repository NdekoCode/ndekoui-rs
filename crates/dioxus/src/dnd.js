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
const clickGuardMs = 50;
let options = null;
let press = null;
let keyboard = null;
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

function parseMark(value) {
  const parts = value.split(":");
  const kind = parts[2];
  const id = parts.slice(3).join(":");
  return { kind, id };
}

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

function measure() {
  const measured = [];
  for (const element of document.querySelectorAll(markSelector)) {
    const mark = element.getAttribute(markAttribute);
    measured.push({ mark, rect: boxOf(element) });
  }
  return measured;
}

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
