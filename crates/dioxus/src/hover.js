// Hover intent for one popup: the page side of Base UI 1.9.0's
// useHoverReferenceInteraction and useHoverFloatingInteraction. Rust
// decides with ndekoui-core. The script hands it, in order, the pointer
// events that reach the popup's triggers and its positioner, with what the
// decision reads from the page at that moment, and does what Rust answers:
// it runs the hover's timers, follows the pointer over the page for the
// safe polygon and keeps the pointer off the rest of the page. Dioxus
// desktop and mobile run Rust outside the webview, so the page work stays
// here, next to the events.
//
// Ported from Base UI 1.9.0, MIT License, Copyright (c) 2019 Material-UI
// SAS, whose hover hooks come from Floating UI, MIT License, Copyright (c)
// 2021-present Floating UI contributors. THIRD_PARTY_NOTICES.md holds both
// notices.
const positionerAttribute = "data-ndekoui-positioner";
const positionerSelector = `[${positionerAttribute}]`;
// The block each scope carries, page-wide, as Base UI's
// `pointerEventsMutationOwnerByScopeElement`.
const owners = scopeOwners();
const owner = { release: releaseBlock };
const timers = new Map();
const armed = new Set();
const found = new Map();
const captured = [
  ["pointerenter", onPointerEnter],
  ["pointerdown", onPointerDown],
  ["mouseenter", onMouseEnter],
  ["mousemove", onMouseMove],
  ["mouseleave", onMouseLeave],
  ["mouseout", onMouseOut],
];
let selectors = null;
let triggers = new Map();
let popupMark = null;
let followed = null;
let blocked = null;
let isOpen = true;

function scopeOwners() {
  const key = "__ndekouiHoverScopes";
  let map = globalThis[key];
  if (!map) {
    map = new WeakMap();
    globalThis[key] = map;
  }
  return map;
}

function isElement(node) {
  return node instanceof Element;
}

// Base UI's getTarget: the first of the event's composed path.
function targetOf(event) {
  const path = event.composedPath();
  const first = path[0];
  if (first) {
    return first;
  }
  return event.target;
}

function contains(parent, child) {
  const hasBoth = parent && child;
  if (!hasBoth) {
    return false;
  }
  const isNode = child instanceof Node;
  if (!isNode) {
    return false;
  }
  return parent.contains(child);
}

function isStillFound(element, selector) {
  if (!element) {
    return false;
  }
  if (!element.isConnected) {
    return false;
  }
  return element.matches(selector);
}

// The element a selector names, kept while it stays in the page with it.
function find(selector) {
  const kept = found.get(selector);
  const isKept = isStillFound(kept, selector);
  if (isKept) {
    return kept;
  }
  const element = document.querySelector(selector);
  found.set(selector, element);
  return element;
}

function triggerSelector(anchor) {
  return `[data-ndekoui-anchor~="${anchor}"]`;
}

function triggerElement(id) {
  const anchor = triggers.get(id);
  if (anchor === undefined) {
    return null;
  }
  const selector = triggerSelector(anchor);
  return find(selector);
}

function positionerElement(positioner) {
  const isNone = positioner === null || positioner === undefined;
  if (isNone) {
    return null;
  }
  return find(`[${positionerAttribute}="${positioner}"]`);
}

function popupElement() {
  return positionerElement(popupMark);
}

// The trigger the node is.
function triggerAt(node) {
  if (!isElement(node)) {
    return null;
  }
  for (const [id, anchor] of triggers) {
    const selector = triggerSelector(anchor);
    if (node.matches(selector)) {
      return id;
    }
  }
  return null;
}

// The trigger the node is, or is inside, with its element.
function triggerHolding(node) {
  if (!isElement(node)) {
    return null;
  }
  for (const [id, anchor] of triggers) {
    const selector = triggerSelector(anchor);
    const element = node.closest(selector);
    if (element) {
      return { id, element };
    }
  }
  return null;
}

function triggersHolding(node) {
  const ids = [];
  if (!isElement(node)) {
    return ids;
  }
  for (const [id, anchor] of triggers) {
    const selector = triggerSelector(anchor);
    const element = node.closest(selector);
    if (element) {
      ids.push(id);
    }
  }
  return ids;
}

// Base UI's isTargetInsideEnabledTrigger.
function isInsideEnabledTrigger(node) {
  if (!isElement(node)) {
    return false;
  }
  let holder = null;
  const exact = triggerAt(node);
  if (exact !== null) {
    holder = node;
  }
  if (!holder) {
    const holding = triggerHolding(node);
    if (holding) {
      holder = holding.element;
    }
  }
  if (!holder) {
    return false;
  }
  const isDisabled = holder.hasAttribute(selectors.triggerDisabled);
  return !isDisabled;
}

function isPopup(node) {
  const hasPopup = popupMark !== null && isElement(node);
  if (!hasPopup) {
    return false;
  }
  const value = node.getAttribute(positionerAttribute);
  return value === String(popupMark);
}

// The positioners the node is inside, innermost first.
function positionersHolding(node) {
  const marks = [];
  if (!isElement(node)) {
    return marks;
  }
  let holder = node.closest(positionerSelector);
  while (holder) {
    const value = holder.getAttribute(positionerAttribute);
    marks.push(Number(value));
    const parent = holder.parentElement;
    if (!parent) {
      break;
    }
    holder = parent.closest(positionerSelector);
  }
  return marks;
}

// Base UI's handleInteractInside: a press on an interactive element inside
// an element that opens a popup of its own.
function opensAnotherPopup(node) {
  if (!isElement(node)) {
    return false;
  }
  const interactive = node.closest(selectors.interactive);
  if (!interactive) {
    return false;
  }
  const opener = node.closest(selectors.hasPopup);
  return opener !== null;
}

function rectOf(element) {
  if (!element) {
    return null;
  }
  const rect = element.getBoundingClientRect();
  return { x: rect.x, y: rect.y, width: rect.width, height: rect.height };
}

// The side of its anchor the popup was drawn on, as its `data-side` and its
// text direction name it.
function drawnSideOf(popup) {
  if (!popup) {
    return null;
  }
  const name = popup.getAttribute("data-side");
  if (name === null) {
    return null;
  }
  const style = getComputedStyle(popup);
  const rtl = style.direction === "rtl";
  return { name, rtl };
}

function triggerRects(measured) {
  const rects = [];
  for (const id of triggers.keys()) {
    const isMeasured = measured === null || measured === id;
    if (!isMeasured) {
      continue;
    }
    const element = triggerElement(id);
    const rect = rectOf(element);
    if (rect) {
      rects.push([id, rect]);
    }
  }
  return rects;
}

// A pointer event as the safe polygon reads it: `measured` names the
// trigger to measure, or null for all of them.
function pointerOf(event, measured) {
  const target = targetOf(event);
  const related = event.relatedTarget;
  const popup = popupElement();
  return {
    x: event.clientX,
    y: event.clientY,
    now: performance.now(),
    overPopup: contains(popup, target),
    ontoPopup: contains(popup, related),
    overTriggers: triggersHolding(target),
    ontoEnabledTrigger: isInsideEnabledTrigger(related),
    popup: rectOf(popup),
    side: drawnSideOf(popup),
    triggers: triggerRects(measured),
  };
}

function onPointerEnter(event) {
  const target = targetOf(event);
  const trigger = triggerAt(target);
  if (trigger === null) {
    return;
  }
  dioxus.send({ kind: "pointer", pointerType: event.pointerType });
}

function onPointerDown(event) {
  const target = targetOf(event);
  const holding = triggerHolding(target);
  if (holding) {
    dioxus.send({ kind: "pointer", pointerType: event.pointerType });
  }
  const popup = popupElement();
  const isInside = contains(popup, target);
  if (isInside) {
    const opensAnother = opensAnotherPopup(target);
    dioxus.send({ kind: "press", opensAnotherPopup: opensAnother });
  }
}

function onMouseEnter(event) {
  const target = targetOf(event);
  const trigger = triggerAt(target);
  if (trigger !== null) {
    dioxus.send({ kind: "enter", trigger });
    return;
  }
  if (isPopup(target)) {
    dioxus.send({ kind: "popupEnter" });
  }
}

function onMouseMove(event) {
  const target = targetOf(event);
  const holding = triggerHolding(target);
  if (!holding) {
    return;
  }
  const first = armed.delete(holding.id);
  dioxus.send({
    kind: "move",
    trigger: holding.id,
    movementX: event.movementX,
    movementY: event.movementY,
    first,
  });
}

function onMouseLeave(event) {
  const target = targetOf(event);
  const trigger = triggerAt(target);
  if (trigger !== null) {
    const pointer = pointerOf(event, null);
    dioxus.send({ kind: "leave", trigger, pointer });
    return;
  }
  if (!isPopup(target)) {
    return;
  }
  const pointer = pointerOf(event, null);
  const ontoPopups = positionersHolding(event.relatedTarget);
  dioxus.send({ kind: "popupLeave", pointer, ontoPopups });
}

// Base UI's guardStaleOpen: the pointer left the trigger's own subtree.
function onMouseOut(event) {
  const target = targetOf(event);
  const holding = triggerHolding(target);
  if (!holding) {
    return;
  }
  const staysInside = contains(holding.element, event.relatedTarget);
  if (staysInside) {
    return;
  }
  dioxus.send({ kind: "out" });
}

function onFollowedMove(event) {
  const measured = followed.trigger;
  const pointer = pointerOf(event, measured);
  dioxus.send({ kind: "follow", pointer });
}

function listen() {
  for (const [kind, handler] of captured) {
    document.addEventListener(kind, handler, true);
  }
}

function stopListening() {
  for (const [kind, handler] of captured) {
    document.removeEventListener(kind, handler, true);
  }
}

function setTriggers(list) {
  const next = new Map(list);
  for (const id of next.keys()) {
    const isNew = !triggers.has(id);
    if (isNew) {
      armed.add(id);
    }
  }
  for (const id of armed) {
    const isGone = !next.has(id);
    if (isGone) {
      armed.delete(id);
    }
  }
  triggers = next;
}

function armAll() {
  for (const id of triggers.keys()) {
    armed.add(id);
  }
}

function startTimer(message) {
  clearTimer(message.timer);
  const handle = setTimeout(() => {
    timers.delete(message.timer);
    dioxus.send({ kind: "timer", timer: message.timer, generation: message.generation });
  }, message.ms);
  timers.set(message.timer, handle);
}

function clearTimer(timer) {
  const handle = timers.get(timer);
  if (handle === undefined) {
    return;
  }
  clearTimeout(handle);
  timers.delete(timer);
}

function follow(trigger) {
  const wasFollowing = followed !== null;
  followed = { trigger };
  if (!wasFollowing) {
    document.addEventListener("mousemove", onFollowedMove);
  }
}

function unfollow() {
  if (followed === null) {
    return;
  }
  followed = null;
  document.removeEventListener("mousemove", onFollowedMove);
}

// The element a block covers: the one the trigger's closest ancestor
// matching the given selector is, else, for the popup's own block, the
// scope already blocked, the parent popup or the root owner around the
// trigger, else the body.
function scopeOf(message, trigger, popup) {
  if (message.scope) {
    const given = trigger.closest(message.scope);
    if (given) {
      return given;
    }
  }
  if (!message.tree) {
    return document.body;
  }
  const hasKept = blocked !== null && blocked.scope !== popup;
  if (hasKept) {
    return blocked.scope;
  }
  const parent = positionerElement(message.parent);
  const hasParent = parent && parent !== popup;
  if (hasParent) {
    return parent;
  }
  const rootOwner = trigger.closest(selectors.rootOwner);
  if (rootOwner) {
    return rootOwner;
  }
  return document.body;
}

// Base UI's applySafePolygonPointerEventsMutation.
function block(message) {
  const trigger = triggerElement(message.trigger);
  const popup = popupElement();
  const isReady = trigger && popup;
  if (!isReady) {
    return;
  }
  if (message.tree) {
    const parent = positionerElement(message.parent);
    if (parent) {
      parent.style.removeProperty("pointer-events");
    }
  }
  const scope = scopeOf(message, trigger, popup);
  const existing = owners.get(scope);
  const isOther = existing && existing !== owner;
  if (isOther) {
    existing.release();
  }
  releaseBlock();
  blocked = { scope, trigger, popup };
  owners.set(scope, owner);
  scope.style.pointerEvents = "none";
  trigger.style.pointerEvents = "auto";
  popup.style.pointerEvents = "auto";
}

// Base UI's clearSafePolygonPointerEventsMutation.
function releaseBlock() {
  if (blocked === null) {
    return;
  }
  const { scope, trigger, popup } = blocked;
  const isOwner = owners.get(scope) === owner;
  if (isOwner) {
    scope.style.removeProperty("pointer-events");
    trigger.style.removeProperty("pointer-events");
    popup.style.removeProperty("pointer-events");
    owners.delete(scope);
  }
  blocked = null;
}

function close() {
  isOpen = false;
  stopListening();
  unfollow();
  for (const timer of timers.keys()) {
    clearTimer(timer);
  }
  releaseBlock();
}

while (isOpen) {
  const message = await dioxus.recv();
  switch (message.kind) {
    case "setup":
      selectors = message.selectors;
      listen();
      break;
    case "triggers":
      setTriggers(message.triggers);
      break;
    case "popup":
      popupMark = message.mark;
      break;
    case "arm":
      armAll();
      break;
    case "timer":
      startTimer(message);
      break;
    case "clear":
      clearTimer(message.timer);
      break;
    case "follow":
      follow(message.trigger);
      break;
    case "unfollow":
      unfollow();
      break;
    case "block":
      block(message);
      break;
    case "unblock":
      releaseBlock();
      break;
    case "close":
      close();
      break;
  }
}
