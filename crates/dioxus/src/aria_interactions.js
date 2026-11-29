// React Aria's interactions, the page side: the page's input modality and
// the events of the parts that press or hover. Rust decides with
// ndekoui-core. The script hands it, in the page's order, the events that
// change the modality, the events of each marked part and the release
// events on the page while a part is held, with what Rust reads from the
// page at that moment. What must happen during the event (stopping it,
// keeping its default) follows usePress's fixed rules here. Dioxus desktop
// and mobile run Rust outside the webview, so the page work stays here,
// next to the events.
//
// Ported from react-aria 3.53.1 (useFocusVisible, usePress, useHover,
// useFocusWithin, and useDateSegment's input events),
// Apache License 2.0, Copyright 2019 Adobe.
const markAttribute = "data-ndekoui-aria";
const styleId = "react-aria-pressable-style";
const pressableStyle =
  "@layer {\n  [data-react-aria-pressable] {\n    touch-action: pan-x pan-y pinch-zoom;\n  }\n}";
const emulatedMouseMs = 500;
const clickWaitMs = 80;
const isMac = navigator.platform.toLowerCase().startsWith("mac");
const isAndroid = navigator.userAgent.toLowerCase().includes("android");

// The parts the page knows: mark -> { element, press, hover, disabled,
// preventFocus, listeners }.
const parts = new Map();
// Presses under way: mark -> "pointer" or "key".
const held = new Map();
// Clicks heard while a press waits for one: mark -> boolean.
const clickWaits = new Map();
// Previous user-select of the parts whose press holds the text: mark -> value.
const selections = new Map();
// Parts the pointer hovers: mark -> element.
const hovered = new Map();
let ignoresEmulatedMouse = false;
// A press that keeps the focus where it was is moving it
// (`ignoreFocusEvent`): the modality ignores focus events meanwhile.
let ignoresFocus = false;
// The kept focus of each part whose press holds it: mark -> release.
const keptFocus = new Map();
// The text of each text part when a composition started: mark -> text.
const compositions = new Map();
const focusableSelector =
  'input:not([disabled]):not([type=hidden]), select:not([disabled]), textarea:not([disabled]), button:not([disabled]), a[href], area[href], summary, iframe, object, embed, audio[controls], video[controls], [contenteditable]:not([contenteditable^="false"]), [tabindex]';

const send = (message) => dioxus.send(message);

const isPressKey = (event) => {
  const isEnter = event.key === "Enter";
  const isSpaceKey = event.key === " " || event.key === "Spacebar";
  const isSpaceCode = event.code === "Space";
  return isEnter || isSpaceKey || isSpaceCode;
};

const preventsKeyDefault = (event) => {
  const isMacEnter = isMac && event.key === "Enter";
  return !isMacEnter;
};

const isVirtualPointer = (event) => {
  const hasNoSize = event.width === 0 && event.height === 0;
  const isSizeless = hasNoSize && !isAndroid;
  const isOnePixel = event.width === 1 && event.height === 1;
  const pressesNothing = event.pressure === 0 && event.detail === 0;
  const isMouse = event.pointerType === "mouse";
  const isTalkBack = isOnePixel && pressesNothing && isMouse;
  return isSizeless || isTalkBack;
};

const isVirtualClick = (event) => {
  const isFirefoxReader = event.mozInputSource === 0 && event.isTrusted;
  if (isFirefoxReader) {
    return true;
  }
  const pointerType = event.pointerType ?? "";
  const hasPointerType = pointerType !== "";
  if (isAndroid && hasPointerType) {
    return event.buttons === 1;
  }
  return event.detail === 0 && !hasPointerType;
};

const holds = (element, event) => {
  const target = event.target;
  const isNode = target instanceof Node;
  return isNode && element.contains(target);
};

// A part that takes text keeps its pointer presses from the parts around
// it, as a date segment stops them in React (useDateSegment).
const startsInTextPart = (part, target) => {
  const isElement = target instanceof Element;
  if (!isElement) {
    return false;
  }
  for (const other of parts.values()) {
    const isOtherTextPart = other !== part && other.textInput && other.element !== null;
    if (!isOtherTextPart) {
      continue;
    }
    const holdsTarget = other.element.contains(target);
    const isInsidePart = part.element.contains(other.element);
    if (holdsTarget && isInsidePart) {
      return true;
    }
  }
  return false;
};

// Collapses the selection to the start of a text part, or Chrome fires no
// input events in it.
const collapseSelection = (element) => {
  const selection = window.getSelection();
  if (selection) {
    selection.collapse(element);
  }
};

// Puts back the text a composition changed, in the part's own text node,
// so Dioxus keeps updating it.
const restoreText = (element, text) => {
  const first = element.firstChild;
  if (!first) {
    return;
  }
  first.nodeValue = text;
  while (first.nextSibling) {
    first.nextSibling.remove();
  }
};

// Keeps the selection collapsed in the focused text part.
const onSelectionChange = () => {
  const selection = window.getSelection();
  const anchor = selection ? selection.anchorNode : null;
  if (!anchor) {
    return;
  }
  for (const part of parts.values()) {
    const isTextPart = part.textInput && part.element !== null;
    if (!isTextPart) {
      continue;
    }
    const holdsAnchor = part.element.contains(anchor);
    const isFocused = document.activeElement === part.element;
    if (holdsAnchor && isFocused) {
      selection.collapse(part.element);
    }
  }
};

// The modality: useFocusVisible's page listeners.
const onModalityKey = (event) => {
  const active = document.activeElement;
  const isInput = active instanceof HTMLInputElement;
  const isTextArea = active instanceof HTMLTextAreaElement;
  const isEditable = active instanceof HTMLElement && active.isContentEditable;
  const editsText = isTextArea || isEditable;
  let inputType = null;
  if (isInput) {
    inputType = active.type;
  }
  send({
    kind: "key",
    key: event.key,
    meta: event.metaKey,
    alt: event.altKey,
    ctrl: event.ctrlKey,
    isMac,
    inputType,
    editsText,
  });
};

const onModalityPointer = (event) => {
  send({ kind: "pointer", down: event.type === "pointerdown" });
};

const onModalityClick = (event) => {
  if (isVirtualClick(event)) {
    send({ kind: "virtualClick" });
  }
};

const onModalityFocus = (event) => {
  if (ignoresFocus) {
    return;
  }
  if (event.target === window) {
    send({ kind: "windowFocus" });
    return;
  }
  const isDocument = event.target === document;
  if (isDocument || !event.isTrusted) {
    return;
  }
  send({ kind: "focus" });
};

const onWindowBlur = () => {
  if (ignoresFocus) {
    return;
  }
  send({ kind: "windowBlur" });
};

const isWithin = (element, node) => {
  const isNode = node instanceof Node;
  return isNode && element.contains(node);
};

// `preventFocus`: while a press on `target` moves the focus to the
// nearest focusable element around it, the focus events of the move are
// stopped and the element that had the focus takes it back, until the
// next frame. Returns how to stop, or null when the focus is already there.
const keepFocus = (target) => {
  let focusable = null;
  if (target instanceof Element) {
    focusable = target.closest(focusableSelector);
  }
  const active = document.activeElement;
  const isAlreadyThere = active === null || active === focusable;
  if (isAlreadyThere) {
    return null;
  }
  ignoresFocus = true;
  let isRefocusing = false;
  const listeners = [];
  const release = () => {
    cancelAnimationFrame(frame);
    for (const [type, listener] of listeners) {
      window.removeEventListener(type, listener, true);
    }
    ignoresFocus = false;
    isRefocusing = false;
  };
  const refocus = () => {
    isRefocusing = true;
    send({ kind: "focusCall" });
    active.focus({ preventScroll: true });
    release();
  };
  const onLeave = (event) => {
    const isFromActive = isWithin(active, event.target);
    const isIgnored = !isFromActive && !isRefocusing;
    if (isIgnored) {
      return;
    }
    event.stopImmediatePropagation();
    const refocuses = event.type === "focusout" && focusable === null && !isRefocusing;
    if (refocuses) {
      refocus();
    }
  };
  const onEnter = (event) => {
    const isToTarget = focusable !== null && isWithin(focusable, event.target);
    const isIgnored = !isToTarget && !isRefocusing;
    if (isIgnored) {
      return;
    }
    event.stopImmediatePropagation();
    const refocuses = event.type === "focusin" && !isRefocusing;
    if (refocuses) {
      refocus();
    }
  };
  listeners.push(["blur", onLeave], ["focusout", onLeave], ["focusin", onEnter], ["focus", onEnter]);
  for (const [type, listener] of listeners) {
    window.addEventListener(type, listener, true);
  }
  const frame = requestAnimationFrame(release);
  return release;
};

const releaseFocus = (mark) => {
  const release = keptFocus.get(mark);
  keptFocus.delete(mark);
  if (release) {
    release();
  }
};

const onTouchRelease = (event) => {
  if (event.pointerType !== "touch") {
    return;
  }
  ignoresEmulatedMouse = true;
  setTimeout(() => {
    ignoresEmulatedMouse = false;
  }, emulatedMouseMs);
};

// Release events on the page while a part is held.
const onPagePointerUp = (event) => {
  for (const [mark, how] of held) {
    if (how !== "pointer") {
      continue;
    }
    const part = parts.get(mark);
    const over = part ? holds(part.element, event) : false;
    held.delete(mark);
    if (event.pointerType !== "touch" && event.pointerType !== "virtual") {
      clickWaits.set(mark, false);
    }
    send({ kind: "pagePointerUp", mark, pointerId: event.pointerId, button: event.button, over });
  }
};

const onPagePointerCancel = () => {
  for (const [mark, how] of held) {
    if (how !== "pointer") {
      continue;
    }
    held.delete(mark);
    send({ kind: "cancel", mark });
  }
};

const onPageKeyUp = (event) => {
  if (!isPressKey(event)) {
    return;
  }
  for (const [mark, how] of held) {
    if (how !== "key") {
      continue;
    }
    const part = parts.get(mark);
    const onPart = part ? holds(part.element, event) : false;
    if (preventsKeyDefault(event)) {
      event.preventDefault();
    }
    held.delete(mark);
    send({ kind: "pageKeyUp", mark, repeat: event.repeat, onPart });
  }
};

const onPageClick = () => {
  for (const mark of clickWaits.keys()) {
    clickWaits.set(mark, true);
  }
};

const onPagePointerOver = (event) => {
  for (const [mark, element] of hovered) {
    if (holds(element, event)) {
      continue;
    }
    hovered.delete(mark);
    send({ kind: "hoverLeave", mark, pointerType: event.pointerType ?? "" });
  }
};

// The text of a pressed part is not selected while the press lasts.
const holdText = (mark, element) => {
  if (selections.has(mark)) {
    return;
  }
  selections.set(mark, element.style.getPropertyValue("user-select"));
  element.style.setProperty("user-select", "none");
};

const releaseText = (mark) => {
  const previous = selections.get(mark);
  selections.delete(mark);
  const part = parts.get(mark);
  if (previous === undefined || !part) {
    return;
  }
  const style = part.element.style;
  if (style.getPropertyValue("user-select") === "none") {
    style.setProperty("user-select", previous);
  }
  if (part.element.getAttribute("style") === "") {
    part.element.removeAttribute("style");
  }
};

// The listeners of one part, as usePress and useHover give them.
const partListeners = (mark, part) => [
  [
    "pointerdown",
    (event) => {
      if (!part.press || event.button !== 0) {
        return;
      }
      if (startsInTextPart(part, event.target)) {
        return;
      }
      event.stopPropagation();
      const target = event.target;
      if (target instanceof Element && target.hasPointerCapture(event.pointerId)) {
        target.releasePointerCapture(event.pointerId);
      }
      if (!part.disabled) {
        held.set(mark, "pointer");
        holdText(mark, part.element);
      }
      send({
        kind: "pressDown",
        mark,
        button: event.button,
        pointerId: event.pointerId,
        pointerType: event.pointerType,
        isVirtual: isVirtualPointer(event),
      });
    },
  ],
  [
    "mousedown",
    (event) => {
      if (!part.press || event.button !== 0) {
        return;
      }
      if (startsInTextPart(part, event.target)) {
        return;
      }
      if (part.preventFocus) {
        releaseFocus(mark);
        const release = keepFocus(event.target);
        if (release) {
          keptFocus.set(mark, release);
        }
      }
      event.stopPropagation();
    },
  ],
  [
    "pointerup",
    (event) => {
      if (!part.press) {
        return;
      }
      send({ kind: "pressUp", mark, button: event.button, pointerType: event.pointerType });
    },
  ],
  [
    "pointerenter",
    (event) => {
      if (part.press) {
        send({ kind: "pressEnter", mark, pointerId: event.pointerId });
      }
      if (!part.hover) {
        return;
      }
      const isEmulated = ignoresEmulatedMouse && event.pointerType === "mouse";
      if (isEmulated) {
        return;
      }
      hovered.set(mark, part.element);
      send({ kind: "hoverEnter", mark, pointerType: event.pointerType });
    },
  ],
  [
    "pointerleave",
    (event) => {
      if (part.press) {
        send({ kind: "pressLeave", mark, pointerId: event.pointerId });
      }
      if (!part.hover) {
        return;
      }
      hovered.delete(mark);
      send({ kind: "hoverLeave", mark, pointerType: event.pointerType });
    },
  ],
  [
    "click",
    (event) => {
      if (!part.press || !holds(part.element, event)) {
        return;
      }
      if (part.disabled) {
        event.preventDefault();
      }
      event.stopPropagation();
      send({ kind: "pressClick", mark, button: event.button, isVirtual: isVirtualClick(event) });
    },
  ],
  [
    "keydown",
    (event) => {
      const isOwn = holds(part.element, event);
      if (!part.press || !isOwn || !isPressKey(event)) {
        return;
      }
      if (preventsKeyDefault(event)) {
        event.preventDefault();
      }
      event.stopPropagation();
      const startsHold = !event.repeat && !part.disabled;
      if (startsHold) {
        held.set(mark, "key");
      }
      send({ kind: "pressKeyDown", mark, repeat: event.repeat });
    },
  ],
  [
    "dragstart",
    () => {
      if (part.press) {
        send({ kind: "cancel", mark });
      }
    },
  ],
  [
    "beforeinput",
    (event) => {
      if (!part.textInput) {
        return;
      }
      event.preventDefault();
      if (event.inputType === "insertCompositionText") {
        compositions.set(mark, part.element.textContent);
      }
      send({
        kind: "textInput",
        mark,
        inputType: event.inputType,
        data: event.data,
        composed: false,
      });
    },
  ],
  [
    "input",
    (event) => {
      const isComposition = event.inputType === "insertCompositionText";
      if (!part.textInput || !isComposition) {
        return;
      }
      restoreText(part.element, compositions.get(mark) ?? "");
      send({
        kind: "textInput",
        mark,
        inputType: event.inputType,
        data: event.data,
        composed: true,
      });
    },
  ],
  [
    "focus",
    () => {
      if (part.textInput) {
        collapseSelection(part.element);
      }
    },
  ],
  [
    "focusin",
    () => {
      if (!part.focusWithin || part.isFocusWithin) {
        return;
      }
      part.isFocusWithin = true;
      send({ kind: "focusWithin", mark, within: true });
    },
  ],
  [
    "focusout",
    (event) => {
      const related = event.relatedTarget;
      const staysInside = related instanceof Node && part.element.contains(related);
      if (!part.focusWithin || !part.isFocusWithin || staysInside) {
        return;
      }
      part.isFocusWithin = false;
      send({ kind: "focusWithin", mark, within: false });
    },
  ],
];

const attach = (mark, part, attempt) => {
  const element = document.querySelector(`[${markAttribute}="${mark}"]`);
  if (!element) {
    const retries = attempt < 10;
    if (retries) {
      requestAnimationFrame(() => attach(mark, part, attempt + 1));
    }
    return;
  }
  if (parts.get(mark) !== part) {
    return;
  }
  part.element = element;
  part.listeners = partListeners(mark, part);
  for (const [type, listener] of part.listeners) {
    element.addEventListener(type, listener);
  }
};

const detach = (mark) => {
  const part = parts.get(mark);
  if (!part) {
    return;
  }
  releaseText(mark);
  compositions.delete(mark);
  parts.delete(mark);
  held.delete(mark);
  hovered.delete(mark);
  clickWaits.delete(mark);
  if (!part.element) {
    return;
  }
  for (const [type, listener] of part.listeners) {
    part.element.removeEventListener(type, listener);
  }
};

const waitForClick = (mark) => {
  setTimeout(() => {
    const clicked = clickWaits.get(mark) ?? false;
    clickWaits.delete(mark);
    send({ kind: "clickWaitEnd", mark, clicked });
  }, clickWaitMs);
};

const isScrollable = (element) => {
  const style = getComputedStyle(element);
  const joined = style.overflow + style.overflowX + style.overflowY;
  const scrollsAuto = joined.includes("auto");
  const scrollsAlways = joined.includes("scroll");
  return scrollsAuto || scrollsAlways;
};

const scrollParent = (element) => {
  for (let node = element.parentElement; node; node = node.parentElement) {
    if (isScrollable(node)) {
      return node;
    }
  }
  return document.scrollingElement ?? document.documentElement;
};

// `scrollIntoViewport`: the part comes into view, and its scrolling
// container too when the part alone cannot. A page whose scrolling is
// locked does not move.
const scrollIntoViewport = (target) => {
  if (!target.isConnected) {
    return;
  }
  const root = document.scrollingElement ?? document.documentElement;
  const isLocked = getComputedStyle(root).overflow === "hidden";
  if (isLocked) {
    return;
  }
  const before = target.getBoundingClientRect();
  target.scrollIntoView({ block: "nearest" });
  const after = target.getBoundingClientRect();
  const movedLeft = Math.abs(before.left - after.left) > 1;
  const movedTop = Math.abs(before.top - after.top) > 1;
  if (!movedLeft && !movedTop) {
    return;
  }
  scrollParent(target)?.scrollIntoView({ block: "center", inline: "center" });
  target.scrollIntoView({ block: "nearest" });
};

// `focusWithoutScrolling`: the call counts as an event before the focus.
// With `scroll`, the focused part then comes into view.
const focusPart = (mark, scroll) => {
  const part = parts.get(mark);
  const element = part?.element ?? document.querySelector(`[${markAttribute}="${mark}"]`);
  if (!element) {
    return;
  }
  send({ kind: "focusCall" });
  element.focus({ preventScroll: true });
  const isActive = document.activeElement === element;
  if (scroll && isActive) {
    scrollIntoViewport(element);
  }
};

const clickPart = (mark) => {
  const part = parts.get(mark);
  if (!part?.element) {
    return;
  }
  focusPart(mark, false);
  part.element.click();
};

const addPressableStyle = () => {
  if (document.getElementById(styleId) || !document.head) {
    return;
  }
  const style = document.createElement("style");
  style.id = styleId;
  style.textContent = pressableStyle;
  document.head.prepend(style);
};

const pageListeners = [
  [document, "keydown", onModalityKey, true],
  [document, "keyup", onModalityKey, true],
  [document, "click", onModalityClick, true],
  [window, "focus", onModalityFocus, true],
  [window, "blur", onWindowBlur, false],
  [document, "pointerdown", onModalityPointer, true],
  [document, "pointermove", onModalityPointer, true],
  [document, "pointerup", onModalityPointer, true],
  [document, "pointerup", onTouchRelease, false],
  [document, "pointerup", onPagePointerUp, false],
  [document, "pointercancel", onPagePointerCancel, false],
  [document, "keyup", onPageKeyUp, true],
  [document, "click", onPageClick, true],
  [document, "pointerover", onPagePointerOver, true],
  [document, "selectionchange", onSelectionChange, false],
];
for (const [target, type, listener, capture] of pageListeners) {
  target.addEventListener(type, listener, capture);
}
addPressableStyle();
send({ kind: "platform", isMac });

for (;;) {
  const message = await dioxus.recv();
  switch (message.kind) {
    case "watch": {
      detach(message.mark);
      const part = {
        element: null,
        listeners: [],
        press: message.press,
        hover: message.hover,
        disabled: message.disabled,
        preventFocus: message.preventFocus,
        textInput: message.textInput,
        focusWithin: message.focusWithin,
        isFocusWithin: false,
      };
      parts.set(message.mark, part);
      attach(message.mark, part, 0);
      break;
    }
    case "options": {
      const part = parts.get(message.mark);
      if (part) {
        part.disabled = message.disabled;
        part.preventFocus = message.preventFocus;
      }
      break;
    }
    case "unwatch":
      detach(message.mark);
      break;
    case "awaitClick":
      waitForClick(message.mark);
      break;
    case "click":
      clickPart(message.mark);
      break;
    case "finish":
      releaseFocus(message.mark);
      releaseText(message.mark);
      held.delete(message.mark);
      break;
    case "focus":
      focusPart(message.mark, message.scroll);
      break;
    default:
      break;
  }
}
