const positionerAttribute = "data-ndekoui-positioner";
const typeableSelector =
  "input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";
const timers = new Map();
const captured = [
  ["focusin", onFocusIn],
  ["focusout", onFocusOut],
  ["mouseleave", onMouseLeave],
];
const modality = [
  ["keydown", onKeyDown],
  ["pointerdown", onPointerDown],
];
let disabledAttribute = null;
let triggers = new Map();
let popupMark = null;
let activeTrigger = null;
let keyboardModality = true;
let isOpen = true;

function isElement(node) {
  return node instanceof Element;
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
  return document.querySelector(selector);
}

function popupElement() {
  const isNone = popupMark === null || popupMark === undefined;
  if (isNone) {
    return null;
  }
  return document.querySelector(`[${positionerAttribute}="${popupMark}"]`);
}

function triggerHolding(node) {
  if (!isElement(node)) {
    return null;
  }
  for (const id of triggers.keys()) {
    const element = triggerElement(id);
    const holds = element !== null && element.contains(node);
    if (holds) {
      return { id, element };
    }
  }
  return null;
}

function isDisabled(element) {
  return element.hasAttribute(disabledAttribute);
}

function isInsideEnabledTrigger(node) {
  const holder = triggerHolding(node);
  if (holder === null) {
    return false;
  }
  return !isDisabled(holder.element);
}

function isMacSafari() {
  const isWebkit = CSS.supports("-webkit-backdrop-filter", "none");
  if (!isWebkit) {
    return false;
  }
  const platform = navigator.platform.toLowerCase();
  const isMacPlatform = platform.startsWith("mac");
  const isIpad = platform === "macintel" && navigator.maxTouchPoints > 1;
  return isMacPlatform && !isIpad;
}

function matchesFocusVisible(element) {
  try {
    return element.matches(":focus-visible");
  } catch {
    return true;
  }
}

function isKeyboardFocus(event) {
  const target = event.target;
  if (!isElement(target)) {
    return true;
  }
  // NOTE: Safari fails to match `:focus-visible` when the focus came from outside the page.
  const isFromOutside = !isElement(event.relatedTarget);
  const readsModality = isFromOutside && isMacSafari();
  if (!readsModality) {
    return matchesFocusVisible(target);
  }
  const isTypeable = target.matches(typeableSelector);
  return keyboardModality || isTypeable;
}

function isOutsideFocusGuard(node) {
  if (!isElement(node)) {
    return false;
  }
  const isGuard = node.hasAttribute("data-base-ui-focus-guard");
  const isOutside = node.getAttribute("data-type") === "outside";
  return isGuard && isOutside;
}

function contains(holder, node) {
  const hasBoth = holder !== null && isElement(node);
  if (!hasBoth) {
    return false;
  }
  return holder.contains(node);
}

function setTimer(id, ms, run) {
  clearTimer(id);
  const handle = setTimeout(() => {
    timers.delete(id);
    run();
  }, ms);
  timers.set(id, handle);
}

function clearTimer(id) {
  const handle = timers.get(id);
  if (handle === undefined) {
    return;
  }
  clearTimeout(handle);
  timers.delete(id);
}

function onFocusIn(event) {
  const holder = triggerHolding(event.target);
  if (holder === null) {
    return;
  }
  if (isDisabled(holder.element)) {
    return;
  }
  const isVisible = isKeyboardFocus(event);
  const fromEnabledTrigger = isInsideEnabledTrigger(event.relatedTarget);
  dioxus.send({ kind: "focus", trigger: holder.id, isVisible, fromEnabledTrigger });
}

function onFocusOut(event) {
  const holder = triggerHolding(event.target);
  if (holder === null) {
    return;
  }
  if (isDisabled(holder.element)) {
    return;
  }
  dioxus.send({ kind: "blur", trigger: holder.id });
  const related = event.relatedTarget;
  const movedToGuard = isOutsideFocusGuard(related);
  setTimer(holder.id, 0, () => settle(related, movedToGuard));
}

function settle(related, movedToGuard) {
  const reference = triggerElement(activeTrigger);
  const focused = document.activeElement;
  const isReferenceFocused = reference !== null && focused === reference;
  const leftPage = !isElement(related) && isReferenceFocused;
  const inPopup = contains(popupElement(), focused);
  const inReference = contains(reference, focused);
  const staysInside = inPopup || inReference || movedToGuard;
  let next = focused;
  if (isElement(related)) {
    next = related;
  }
  const ontoEnabledTrigger = isInsideEnabledTrigger(next);
  dioxus.send({ kind: "settled", leftPage, staysInside, ontoEnabledTrigger });
}

function onMouseLeave(event) {
  const holder = triggerHolding(event.target);
  if (holder === null) {
    return;
  }
  const isTrigger = holder.element === event.target;
  if (isTrigger) {
    dioxus.send({ kind: "pointerLeft" });
  }
}

function onWindowBlur() {
  const reference = triggerElement(activeTrigger);
  const hasFocus = reference !== null && document.activeElement === reference;
  let focusedTrigger = null;
  if (hasFocus) {
    focusedTrigger = activeTrigger;
  }
  dioxus.send({ kind: "windowBlur", focusedTrigger });
}

function onKeyDown() {
  keyboardModality = true;
}

function onPointerDown() {
  keyboardModality = false;
}

function startDelay(message) {
  setTimer(message.trigger, message.ms, () => {
    dioxus.send({ kind: "delayEnded", trigger: message.trigger, generation: message.generation });
  });
}

function listen() {
  for (const [kind, handler] of captured) {
    document.addEventListener(kind, handler, true);
  }
  window.addEventListener("blur", onWindowBlur);
  for (const [kind, handler] of modality) {
    window.addEventListener(kind, handler, true);
  }
}

function close() {
  isOpen = false;
  for (const [kind, handler] of captured) {
    document.removeEventListener(kind, handler, true);
  }
  window.removeEventListener("blur", onWindowBlur);
  for (const [kind, handler] of modality) {
    window.removeEventListener(kind, handler, true);
  }
  for (const id of timers.keys()) {
    clearTimer(id);
  }
}

function setTriggers(list) {
  const next = new Map(list);
  for (const id of timers.keys()) {
    const isGone = !next.has(id);
    if (isGone) {
      clearTimer(id);
    }
  }
  triggers = next;
}

while (isOpen) {
  const message = await dioxus.recv();
  switch (message.kind) {
    case "setup":
      disabledAttribute = message.disabledAttribute;
      listen();
      break;
    case "triggers":
      setTriggers(message.triggers);
      break;
    case "popup":
      popupMark = message.mark;
      break;
    case "active":
      activeTrigger = message.trigger;
      break;
    case "delay":
      startDelay(message);
      break;
    case "close":
      close();
      break;
  }
}
