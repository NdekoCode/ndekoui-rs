// The region of a sonner Toaster on the page, for the Dioxus parts. Dioxus
// desktop and mobile run Rust outside the webview, so the script adds the
// stacks' stylesheet, sends the keys the page hears, the presses on a list,
// whether the page has a selection, the system's scheme and the page's
// direction, and gives the focus back to where it was before it entered a
// list, as sonner 2.0.8 does. The region carries its `data-ndekoui-toaster`
// mark once it has mounted.
const markId = await dioxus.recv();
const stylesheet = await dioxus.recv();
const region = document.querySelector(`[data-ndekoui-toaster="${markId}"]`);
if (!region) {
  return;
}

// sonner adds its stylesheet once, at the end of the page's head.
if (!window.__ndekouiToasterStyle) {
  window.__ndekouiToasterStyle = true;
  const style = document.createElement("style");
  style.appendChild(document.createTextNode(stylesheet));
  document.head.appendChild(style);
}

// The list a node is in, if it is one of the region's.
const listOf = (node) => {
  if (!(node instanceof Element)) {
    return null;
  }
  const list = node.closest("[data-sonner-toaster]");
  if (!list || list.parentElement !== region) {
    return null;
  }
  return list;
};

// sonner keeps one reference for all its lists: the last one drawn.
const lastList = () => {
  const lists = region.querySelectorAll(":scope > [data-sonner-toaster]");
  return lists[lists.length - 1] ?? null;
};

// A press on a toast that cannot be dismissed does not count.
const isOnUndismissible = (event) => {
  const target = event.target;
  return target instanceof HTMLElement && target.dataset.dismissible === "false";
};

const onKeyDown = (event) => {
  const list = lastList();
  const active = document.activeElement;
  const isInList = list !== null && (active === list || list.contains(active));
  dioxus.send({
    kind: "key",
    code: event.code,
    alt: event.altKey,
    ctrl: event.ctrlKey,
    meta: event.metaKey,
    shift: event.shiftKey,
    inList: isInList,
  });
};

let isFocusWithin = false;
let lastFocused = null;

const restoreFocus = () => {
  if (lastFocused) {
    lastFocused.focus({ preventScroll: true });
    lastFocused = null;
  }
};

const onFocusIn = (event) => {
  if (!listOf(event.target) || isOnUndismissible(event)) {
    return;
  }
  if (!isFocusWithin) {
    isFocusWithin = true;
    lastFocused = event.relatedTarget;
  }
};

const onFocusOut = (event) => {
  const list = listOf(event.target);
  if (!list) {
    return;
  }
  if (isFocusWithin && !list.contains(event.relatedTarget)) {
    isFocusWithin = false;
    restoreFocus();
  }
};

const onPointerDown = (event) => {
  if (!listOf(event.target) || isOnUndismissible(event)) {
    return;
  }
  dioxus.send({ kind: "interacting", value: true });
};

const onPointerUp = (event) => {
  if (!listOf(event.target)) {
    return;
  }
  dioxus.send({ kind: "interacting", value: false });
};

let hasSelection = false;
const onSelectionChange = () => {
  const text = window.getSelection()?.toString() ?? "";
  const isSelected = text.length > 0;
  if (isSelected === hasSelection) {
    return;
  }
  hasSelection = isSelected;
  dioxus.send({ kind: "selection", value: isSelected });
};

const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");
const sendScheme = () => {
  dioxus.send({ kind: "scheme", value: darkQuery.matches });
};

const documentDirection = () => {
  const root = document.documentElement;
  const given = root.getAttribute("dir");
  if (given === "auto" || !given) {
    return window.getComputedStyle(root).direction;
  }
  return given;
};

document.addEventListener("keydown", onKeyDown);
document.addEventListener("selectionchange", onSelectionChange);
darkQuery.addEventListener("change", sendScheme);
region.addEventListener("focusin", onFocusIn);
region.addEventListener("focusout", onFocusOut);
region.addEventListener("pointerdown", onPointerDown);
region.addEventListener("pointerup", onPointerUp);
sendScheme();
dioxus.send({ kind: "direction", value: documentDirection() });

for (;;) {
  const message = await dioxus.recv();
  if (message.kind === "focusList") {
    lastList()?.focus();
  } else if (message.kind === "restoreFocus") {
    // A list that goes away gives the focus back, if it took it.
    if (lastFocused) {
      restoreFocus();
      isFocusWithin = false;
    }
  } else {
    break;
  }
}

document.removeEventListener("keydown", onKeyDown);
document.removeEventListener("selectionchange", onSelectionChange);
darkQuery.removeEventListener("change", sendScheme);
region.removeEventListener("focusin", onFocusIn);
region.removeEventListener("focusout", onFocusOut);
region.removeEventListener("pointerdown", onPointerDown);
region.removeEventListener("pointerup", onPointerUp);
