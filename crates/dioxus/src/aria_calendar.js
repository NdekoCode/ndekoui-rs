// React Aria Components' Calendar, the page side of one calendar: the
// grid's focus, with a blur held to a microtask since React drops the
// blurs of nodes a render removes, the range committed when the focus
// leaves the calendar, the end of a range drag anywhere on the page, and
// touches held while a range is dragged. Rust decides; Dioxus desktop and
// mobile run it outside the webview, so the page work stays here.
//
// Ported from react-aria 3.53.1 (useCalendarGrid, useRangeCalendar),
// Apache License 2.0, Copyright 2019 Adobe.
const buttonSelector = 'button, [role="button"]';
const { mark, isRange } = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-aria="${mark}"]`);
let dragging = false;
let heldBlur = null;
let isVirtualClick = false;

const isInGrid = (node) => {
  const isElement = node instanceof Element;
  if (!isElement) {
    return false;
  }
  const grid = node.closest('[role="grid"]');
  return grid !== null && root.contains(grid);
};

const settleBlur = () => {
  const element = heldBlur;
  heldBlur = null;
  const isOnPage = element?.isConnected ?? false;
  if (isOnPage) {
    dioxus.send({ kind: "gridBlur" });
  }
};

const onFocusIn = (event) => {
  if (!isInGrid(event.target)) {
    return;
  }
  settleBlur();
  dioxus.send({ kind: "gridFocus" });
};

const onFocusOut = (event) => {
  const target = event.target;
  if (isInGrid(target)) {
    heldBlur = target;
    queueMicrotask(settleBlur);
  }
  if (!isRange) {
    return;
  }
  const related = event.relatedTarget;
  const isNode = related instanceof Node;
  const staysInside = isNode && root.contains(related);
  if (staysInside) {
    return;
  }
  queueMicrotask(() => {
    if (target.isConnected) {
      dioxus.send({ kind: "commit" });
    }
  });
};

const onPointerDown = (event) => {
  const hasNoWidth = event.width === 0;
  const hasNoHeight = event.height === 0;
  isVirtualClick = hasNoWidth && hasNoHeight;
};

const onPointerUp = (event) => {
  if (isVirtualClick) {
    isVirtualClick = false;
    return;
  }
  const active = document.activeElement;
  const hasFocus = active !== null && root.contains(active);
  const target = event.target;
  const isElement = target instanceof Element;
  const isInside = isElement && root.contains(target);
  const isOnButton = isElement && target.closest(buttonSelector) !== null;
  const stays = isInside && isOnButton;
  dioxus.send({ kind: "dragEnd", hasFocus, stays });
};

const onTouchMove = (event) => {
  if (dragging) {
    event.preventDefault();
  }
};

const listeners = [];
const listen = (target, type, listener, options) => {
  target.addEventListener(type, listener, options);
  listeners.push([target, type, listener, options]);
};

if (root) {
  listen(root, "focusin", onFocusIn, false);
  listen(root, "focusout", onFocusOut, false);
  if (isRange) {
    listen(window, "pointerdown", onPointerDown, false);
    listen(window, "pointerup", onPointerUp, false);
    listen(root, "touchmove", onTouchMove, { capture: true, passive: false });
  }
  for (;;) {
    const message = await dioxus.recv();
    if (message.kind === "stop") {
      break;
    }
    dragging = message.dragging;
  }
  for (const [target, type, listener, options] of listeners) {
    target.removeEventListener(type, listener, options);
  }
}
