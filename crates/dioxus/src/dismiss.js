// Escape and presses outside a popup, for Rust, which decides with
// ndekoui-core's dismiss rules, as Floating UI's useDismiss does inside
// Base UI 1.9.0. The script listens to the page while the popup is open and
// reports each event with what the page shows at that moment: whether the
// press is inside the popup or on a trigger, whether it lands on a
// scrollbar, and whether the popup lets it count. A press is reported once
// it reaches its target, where Floating UI checks it.
const popupId = "__POPUP__";
let options = await dioxus.recv();
const popup = document.getElementById(popupId);
if (!popup) {
  return;
}
const capture = { capture: true };
const passiveCapture = { capture: true, passive: true };
const scrolls = new Set(["auto", "scroll"]);
const pageElements = "html,body";
const isWebKit = CSS.supports("-webkit-backdrop-filter", "none");
const removers = [];

function listen(target, type, handler, listenerOptions) {
  target.addEventListener(type, handler, listenerOptions);
  removers.push(() => target.removeEventListener(type, handler, listenerOptions));
}

function listenOnce(target, type, handler) {
  target.addEventListener(type, handler, { once: true });
}

function elementTarget(event) {
  const target = event.target;
  if (target instanceof Element) {
    return target;
  }
  return null;
}

function isOnTrigger(target) {
  if (!target) {
    return false;
  }
  for (const id of options.triggerIds) {
    const trigger = document.getElementById(id);
    const holdsTarget = trigger !== null && trigger.contains(target);
    if (holdsTarget) {
      return true;
    }
  }
  return false;
}

// Whether the target belongs to a popup of the popup's tree.
function isInsideTree(target) {
  for (const id of options.treeIds) {
    const element = document.getElementById(id);
    const holdsTarget = element !== null && element.contains(target);
    if (holdsTarget) {
      return true;
    }
  }
  return false;
}

function isInside(target) {
  if (!target) {
    return false;
  }
  const inPopup = popup.contains(target);
  if (inPopup) {
    return true;
  }
  const onTrigger = isOnTrigger(target);
  if (onTrigger) {
    return true;
  }
  return isInsideTree(target);
}

function isPageElement(element) {
  return element.matches(pageElements);
}

// The child of <body> or <html> that holds the element.
function topLevelAncestor(element) {
  let current = element;
  for (;;) {
    const parent = current.parentElement;
    if (!parent) {
      return current;
    }
    if (isPageElement(parent)) {
      return current;
    }
    current = parent;
  }
}

// Whether the target sits in a part of the page that no modal popup
// marked, which another script added after the popup opened.
function isForeign(target) {
  if (!target) {
    return false;
  }
  const markers = document.querySelectorAll("[data-base-ui-inert]");
  if (markers.length === 0) {
    return false;
  }
  if (isPageElement(target)) {
    return false;
  }
  const holdsPopup = target.contains(popup);
  if (holdsPopup) {
    return false;
  }
  const top = topLevelAncestor(target);
  for (const marker of markers) {
    const holdsMarker = top.contains(marker);
    if (holdsMarker) {
      return false;
    }
  }
  return true;
}

function canScroll(isPage, overflow, clientSize, scrollSize) {
  const scrollsByStyle = isPage || scrolls.has(overflow);
  const hasRoom = clientSize > 0;
  const overflows = scrollSize > clientSize;
  return scrollsByStyle && hasRoom && overflows;
}

function isOnSideScrollbar(event, target, style) {
  const scrollbarWidth = target.offsetWidth - target.clientWidth;
  const isRtl = style.direction === "rtl";
  if (isRtl) {
    return event.offsetX <= scrollbarWidth;
  }
  return event.offsetX > target.clientWidth;
}

// Whether the press landed on a scrollbar of its target, as Floating UI
// reads it: touches never do.
function isOnScrollbar(event, target) {
  const isElement = target instanceof HTMLElement;
  const isMouse = event instanceof MouseEvent;
  if (!isElement || !isMouse) {
    return false;
  }
  const style = getComputedStyle(target);
  const isPage = isPageElement(target);
  const canScrollX = canScroll(isPage, style.overflowX, target.clientWidth, target.scrollWidth);
  const canScrollY = canScroll(isPage, style.overflowY, target.clientHeight, target.scrollHeight);
  const onSide = isOnSideScrollbar(event, target, style);
  const pressedVertical = canScrollY && onSide;
  const belowContent = event.offsetY > target.clientHeight;
  const pressedHorizontal = canScrollX && belowContent;
  return pressedVertical || pressedHorizontal;
}

function isTouchEvent(event) {
  const hasTouchEvents = typeof TouchEvent !== "undefined";
  return hasTouchEvents && event instanceof TouchEvent;
}

function isPointerEvent(event) {
  const hasPointerEvents = typeof PointerEvent !== "undefined";
  return hasPointerEvents && event instanceof PointerEvent;
}

// Whether a press comes from the primary button or a single finger.
function isPrimaryPress(event) {
  if (isTouchEvent(event)) {
    return isSingleTouch(event);
  }
  if ("button" in event) {
    return event.button === 0;
  }
  return true;
}

// One finger, as Base UI's dialog counts it: the last finger lifted on a
// touchend, the only finger down otherwise.
function isSingleTouch(event) {
  const isEnd = event.type === "touchend";
  if (isEnd) {
    const lifted = event.changedTouches.length === 1;
    const noneLeft = event.touches.length === 0;
    return lifted && noneLeft;
  }
  return event.touches.length === 1;
}

function backdropsOf(ids) {
  const elements = ids.map((id) => document.getElementById(id));
  return elements.filter((element) => element !== null);
}

// The popup's own answer for a press outside, as a dialog's outsidePress
// filters it: with backdrops, a press counts only on one of them or on an
// element that holds the popup.
function isAllowed(event) {
  const filter = options.filter;
  const isPrimary = isPrimaryPress(event);
  const skipsPress = filter.primaryOnly && !isPrimary;
  if (skipsPress) {
    return false;
  }
  if (!filter.backdropIds) {
    return true;
  }
  const backdrops = backdropsOf(filter.backdropIds);
  if (backdrops.length === 0) {
    return true;
  }
  const target = elementTarget(event);
  if (!target) {
    return false;
  }
  const onBackdrop = backdrops.includes(target);
  if (onBackdrop) {
    return true;
  }
  const holdsPopup = target.contains(popup);
  const isPortal = target.hasAttribute("data-base-ui-portal");
  return holdsPopup && !isPortal;
}

function eventKind(event) {
  if (event instanceof KeyboardEvent) {
    return "key";
  }
  if (event instanceof FocusEvent) {
    return "focus";
  }
  if (isPointerEvent(event)) {
    return "pointer";
  }
  if (isTouchEvent(event)) {
    return "touch";
  }
  if (event instanceof MouseEvent) {
    return "mouse";
  }
  return "other";
}

function clickCount(event) {
  if (event instanceof MouseEvent) {
    return event.detail;
  }
  return 0;
}

function pointerTypeOf(event) {
  const pointerType = event.pointerType;
  if (typeof pointerType === "string") {
    return pointerType;
  }
  return "";
}

// What the event says about how the person closed the popup.
function closeFacts(event) {
  const kind = eventKind(event);
  const detail = clickCount(event);
  const pointerType = pointerTypeOf(event);
  return { kind, detail, pointerType };
}

function pressFacts(event) {
  const target = elementTarget(event);
  const onTrigger = isOnTrigger(target);
  const foreign = isForeign(target);
  return {
    isInside: isInside(target),
    // An element another script added while a modal popup is open is left
    // alone, as a trigger is.
    isOnTrigger: onTrigger || foreign,
    isOnScrollbar: isOnScrollbar(event, target),
    detail: clickCount(event),
    pointerType: pointerTypeOf(event),
    isAllowed: isAllowed(event),
  };
}

function firstTouch(event) {
  const touch = event.touches[0];
  if (!touch) {
    return null;
  }
  return { x: touch.clientX, y: touch.clientY };
}

// Escape, seen on the popup (`stops`: the key goes no further) or on the
// page. Rust decides whether it closes; the key is held back here at once,
// as Floating UI holds it back when it closes.
function escape(event, stops) {
  const isEscape = event.key === "Escape";
  const listens = isEscape && options.escapeKey;
  if (!listens) {
    return;
  }
  dioxus.send({ m: "escape", isComposing: event.isComposing, event: closeFacts(event) });
  if (event.isComposing) {
    return;
  }
  event.preventDefault();
  if (stops) {
    event.stopPropagation();
  }
}

function pressCaptured(event) {
  const type = event.type;
  if (type === "pointerdown") {
    dioxus.send({ m: "pointerCaptured", button: event.button, pointerType: event.pointerType });
  }
  if (type === "mousedown") {
    dioxus.send({ m: "mouseCaptured" });
  }
  if (type === "click") {
    dioxus.send({ m: "clickCaptured" });
  }
  const target = event.target;
  if (!target) {
    return;
  }
  listenOnce(target, type, (reached) => {
    const facts = pressFacts(reached);
    const closing = closeFacts(reached);
    dioxus.send({ m: "check", kind: type, facts, event: closing });
  });
}

function pressEnded(event) {
  const target = elementTarget(event);
  const isCancel = event.type === "pointercancel";
  const inside = isInside(target);
  const allowed = isAllowed(event);
  dioxus.send({ m: "pressEnded", isCancel, isInside: inside, isAllowed: allowed });
}

function touchReached(type, event) {
  const point = firstTouch(event);
  const target = elementTarget(event);
  const inside = isInside(target);
  if (type === "touchstart") {
    if (point) {
      dioxus.send({ m: "touchStart", x: point.x, y: point.y, isInside: inside });
    }
    return;
  }
  const facts = pressFacts(event);
  const closing = closeFacts(event);
  if (type === "touchmove") {
    if (point) {
      dioxus.send({ m: "touchMove", x: point.x, y: point.y, isInside: inside, facts, event: closing });
    }
    return;
  }
  dioxus.send({ m: "touchEnd", isInside: inside, facts, event: closing });
}

function touchCaptured(event) {
  const type = event.type;
  if (type === "touchstart") {
    dioxus.send({ m: "touchCaptured" });
  }
  const target = event.target;
  if (!target) {
    return;
  }
  listenOnce(target, type, (reached) => touchReached(type, reached));
}

function startedInside(event) {
  dioxus.send({ m: "startedInside", button: event.button });
}

function insidePressDone(event) {
  if (event.defaultPrevented) {
    dioxus.send({ m: "insidePrevented" });
  }
}

function attach() {
  listen(popup, "keydown", (event) => escape(event, true));
  listen(document, "keydown", (event) => escape(event, false));
  listen(document, "compositionstart", () => dioxus.send({ m: "compositionStart" }));
  listen(document, "compositionend", () => dioxus.send({ m: "compositionEnd", isWebKit }));
  if (!options.outsidePress) {
    return;
  }
  for (const type of ["click", "pointerdown", "mousedown"]) {
    listen(document, type, pressCaptured, capture);
  }
  for (const type of ["pointerup", "pointercancel", "mouseup"]) {
    listen(document, type, pressEnded, capture);
  }
  for (const type of ["touchstart", "touchmove", "touchend"]) {
    listen(document, type, touchCaptured, passiveCapture);
  }
  for (const type of ["pointerdown", "mousedown"]) {
    listen(popup, type, startedInside, capture);
    listen(popup, type, insidePressDone);
  }
}

function detach() {
  const all = removers.splice(0);
  for (const remove of all) {
    remove();
  }
}

attach();
for (;;) {
  const message = await dioxus.recv();
  if (message === null) {
    detach();
    return;
  }
  const relistens = message.outsidePress !== options.outsidePress;
  options = message;
  if (relistens) {
    detach();
    attach();
  }
}
