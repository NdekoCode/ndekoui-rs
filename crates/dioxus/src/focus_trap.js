// Base UI 1.9.0's focus trap for a modal popup, run on the page for Rust,
// as its FloatingFocusManager keeps the focus. While the popup is open, the
// rest of the page is hidden from assistive technology and marked inert,
// and the guards around the popup send the Tab key back to its other end.
// As it opens, its first tabbable element takes the focus; once it has left
// the page, the focus goes back to the trigger. The script reads each
// candidate element from the page; Rust says which ones the Tab key
// reaches, with ndekoui-core's tabbable rules.
const popupId = "__POPUP__";
const first = await dioxus.recv();
let options = first.options;
const popup = document.getElementById(popupId);
if (!popup) {
  return;
}
// The popup opened from the code gives the focus back to the element
// focused before it rather than to the trigger.
const focusedBefore = document.activeElement;
const prefersPrevious = options.openedFromCode;
const guardAttribute = "data-base-ui-focus-guard";
const marker = "data-base-ui-inert";
const zeroTabIndexTags = new Set(["AUDIO", "VIDEO", "DETAILS"]);
const previouslyFocusedLimit = 20;
// How many open popups hide each element, as Floating UI's markOthers
// counts them, so the last one to close shows it again. Every popup's
// script shares them.
globalThis.ndekouiFocusMarks ??= { hidden: new WeakMap(), marked: new WeakMap(), hiddenByPage: new WeakSet(), locks: 0 };
// The elements focused before popups opened, as Base UI's
// addPreviouslyFocusedElement keeps them, and the focus queued for the next
// frame, shared by every popup as Base UI's enqueueFocus.
globalThis.ndekouiFocusShared ??= { previouslyFocused: [], queued: null };
const marks = globalThis.ndekouiFocusMarks;
const shared = globalThis.ndekouiFocusShared;
const requests = new Map();
let nextRequest = 0;
let unmark = null;
let lastTabbable = null;

// Focuses `element` in the next frame, in place of any focus queued
// before, when `shouldFocus` still agrees then.
function enqueueFocus(element, preventScroll, shouldFocus) {
  if (shared.queued !== null) {
    cancelAnimationFrame(shared.queued);
    shared.queued = null;
  }
  if (!element) {
    return;
  }
  shared.queued = requestAnimationFrame(() => {
    shared.queued = null;
    const allowed = shouldFocus === undefined || shouldFocus();
    if (allowed) {
      element.focus({ preventScroll });
    }
  });
}

function isInPage(element) {
  return element.isConnected;
}

function rememberFocused(element) {
  const kept = shared.previouslyFocused.filter(isInPage);
  shared.previouslyFocused = kept;
  if (!element) {
    return;
  }
  if (element.tagName === "BODY") {
    return;
  }
  kept.push(element);
  const overflow = Math.max(0, kept.length - previouslyFocusedLimit);
  kept.splice(0, overflow);
}

function previouslyFocused() {
  const kept = shared.previouslyFocused.filter(isInPage);
  shared.previouslyFocused = kept;
  const last = kept[kept.length - 1];
  return last ?? null;
}

// The tab index the tabbable library reads: 0 for a <details>, an <audio>
// or a <video> without one, and for an editable element.
function tabIndexOf(element) {
  const tabIndex = element.tabIndex;
  if (tabIndex >= 0) {
    return tabIndex;
  }
  if (element.hasAttribute("tabindex")) {
    return tabIndex;
  }
  const readsZero = zeroTabIndexTags.has(element.tagName);
  const countsAsZero = readsZero || element.isContentEditable;
  if (countsAsZero) {
    return 0;
  }
  return tabIndex;
}

function closedDetailsHides(element) {
  const isDirectSummary = element.matches("details>summary:first-of-type");
  if (!isDirectSummary) {
    return element.matches("details:not([open]) *");
  }
  const details = element.parentElement;
  if (!details) {
    return false;
  }
  return details.matches("details:not([open]) *");
}

function isHidden(element) {
  const visibility = getComputedStyle(element).visibility;
  if (visibility === "hidden") {
    return true;
  }
  const inClosedDetails = closedDetailsHides(element);
  if (inClosedDetails) {
    return true;
  }
  const rectangles = element.getClientRects();
  return rectangles.length === 0;
}

function isDetailsWithSummary(element) {
  if (element.tagName !== "DETAILS") {
    return false;
  }
  const summary = element.querySelector(":scope > summary");
  return summary !== null;
}

function isDisabledByFieldset(element) {
  const fieldset = element.closest("fieldset[disabled]");
  if (!fieldset) {
    return false;
  }
  const legend = fieldset.querySelector("legend:first-of-type");
  if (!legend) {
    return true;
  }
  return !legend.contains(element);
}

// Whether the element can take the focus: enabled, shown, outside an inert
// subtree and a closed <details>.
function isFocusable(element) {
  if (element.disabled) {
    return false;
  }
  if (element.matches("[inert], [inert] *")) {
    return false;
  }
  if (element.matches("input[type=hidden]")) {
    return false;
  }
  if (isHidden(element)) {
    return false;
  }
  if (isDetailsWithSummary(element)) {
    return false;
  }
  return !isDisabledByFieldset(element);
}

// The radio group of a named radio button, with its form.
function radioGroup(element) {
  const isInput = element instanceof HTMLInputElement;
  if (!isInput) {
    return null;
  }
  const isNamedRadio = element.type === "radio" && element.name !== "";
  if (!isNamedRadio) {
    return null;
  }
  let formId = "";
  if (element.form) {
    formId = element.form.id;
  }
  return `${formId}\u0000${element.name}`;
}

function candidateOf(element) {
  const isInput = element instanceof HTMLInputElement;
  const isChecked = isInput && element.checked;
  return {
    tabIndex: tabIndexOf(element),
    isFocusable: isFocusable(element),
    radioGroup: radioGroup(element),
    isChecked,
  };
}

// Asks Rust which of `elements` the Tab key reaches, then runs `then` with
// those elements, in order.
function askTabbable(elements, then) {
  const request = nextRequest;
  nextRequest += 1;
  requests.set(request, { elements, then });
  const candidates = elements.map(candidateOf);
  dioxus.send({ m: "tabbable", request, candidates });
}

function candidatesOf(container) {
  const found = container.querySelectorAll(options.candidates);
  return [...found];
}

// Hides everything outside the popup and the portals inside its own, as
// Base UI's two markOthers calls: aria-hidden on all but the popup and its
// guards, the data-base-ui-inert marker on all but the popup.
function hideOthers() {
  const ownPortal = popup.closest("[data-base-ui-portal]");
  let nestedPortals = [];
  if (ownPortal) {
    nestedPortals = [...ownPortal.querySelectorAll("[data-base-ui-portal]")];
  }
  const guards = guardsOf(popup);
  const liveRegions = [...document.body.querySelectorAll("[aria-live]")];
  const keptForHiding = [popup, ...nestedPortals, ...guards, ...liveRegions];
  const keptForMarking = [popup, ...nestedPortals];
  const hidden = others(keptForHiding);
  const marked = others(keptForMarking);
  for (const element of hidden) {
    const count = increment(marks.hidden, element);
    const attribute = element.getAttribute("aria-hidden");
    const isHiddenAlready = attribute !== null && attribute !== "false";
    const wasHiddenByPage = count === 1 && isHiddenAlready;
    if (wasHiddenByPage) {
      marks.hiddenByPage.add(element);
    }
    if (!isHiddenAlready) {
      element.setAttribute("aria-hidden", "true");
    }
  }
  for (const element of marked) {
    const count = increment(marks.marked, element);
    if (count === 1) {
      element.setAttribute(marker, "");
    }
  }
  marks.locks += 1;
  return () => show(hidden, marked);
}

// Takes this popup's marks off, showing what no other popup hides.
function show(hidden, marked) {
  for (const element of hidden) {
    const count = decrement(marks.hidden, element);
    if (count > 0) {
      continue;
    }
    const wasHiddenByPage = marks.hiddenByPage.has(element);
    if (!wasHiddenByPage) {
      element.removeAttribute("aria-hidden");
    }
    marks.hiddenByPage.delete(element);
  }
  for (const element of marked) {
    const count = decrement(marks.marked, element);
    if (count === 0) {
      element.removeAttribute(marker);
    }
  }
  marks.locks = Math.max(0, marks.locks - 1);
  if (marks.locks === 0) {
    globalThis.ndekouiFocusMarks = { hidden: new WeakMap(), marked: new WeakMap(), hiddenByPage: new WeakSet(), locks: 0 };
  }
}

function isGuard(element) {
  if (!element) {
    return false;
  }
  return element.hasAttribute(guardAttribute);
}

function guardsOf(element) {
  const siblings = [element.previousElementSibling, element.nextElementSibling];
  return siblings.filter(isGuard);
}

function increment(map, element) {
  const current = map.get(element) ?? 0;
  const next = current + 1;
  map.set(element, next);
  return next;
}

function decrement(map, element) {
  const current = map.get(element) ?? 0;
  const next = Math.max(0, current - 1);
  map.set(element, next);
  return next;
}

// The elements of <body> beside the branches that lead to `kept`, as
// Floating UI's markOthers walks them.
function others(kept) {
  const onPath = new Set();
  for (const element of kept) {
    let current = element;
    while (current) {
      onPath.add(current);
      current = current.parentElement;
    }
  }
  const found = [];
  walk(document.body, kept, onPath, found);
  return found;
}

function walk(parent, kept, onPath, found) {
  if (kept.includes(parent)) {
    return;
  }
  for (const child of parent.children) {
    if (child.tagName === "SCRIPT") {
      continue;
    }
    if (onPath.has(child)) {
      walk(child, kept, onPath, found);
      continue;
    }
    found.push(child);
  }
}


// Whether the Tab key reaches the element: in the Tab order and able to
// take the focus.
function isReachable(element) {
  const tabIndex = tabIndexOf(element);
  const isInOrder = tabIndex >= 0;
  if (!isInOrder) {
    return false;
  }
  return isFocusable(element);
}

// Whether the Tab key reaches anything in `container`. A radio group
// always lets it reach one of its buttons, so any reachable candidate
// counts, as ndekoui-core's tabbable rules agree.
function hasReachable(container) {
  const candidates = candidatesOf(container);
  return candidates.some(isReachable);
}

// Whether the element is in the page and shown, as Base UI's
// isElementVisible reads it.
function isElementVisible(element) {
  if (!element) {
    return false;
  }
  if (!element.isConnected) {
    return false;
  }
  const style = getComputedStyle(element);
  const isHiddenVisibility = style.visibility === "hidden";
  const isCollapsed = style.visibility === "collapse";
  const isInvisible = isHiddenVisibility || isCollapsed;
  if (isInvisible) {
    return false;
  }
  const canCheck = typeof element.checkVisibility === "function";
  if (canCheck) {
    return element.checkVisibility();
  }
  const hasNoBox = style.display === "none";
  const hasNoOwnBox = style.display === "contents";
  return !hasNoBox && !hasNoOwnBox;
}

let isOpen = false;

// Hides the page while the popup is open, and moves the focus into it
// each time it opens.
function setOpen(open) {
  const opens = open && !isOpen;
  const closes = !open && isOpen;
  isOpen = open;
  if (opens) {
    const before = document.activeElement;
    unmark = hideOthers();
    focusInitial(before);
    return;
  }
  if (closes) {
    unmark();
    unmark = null;
  }
}

function elementOfId(id) {
  if (id === null) {
    return null;
  }
  const element = document.getElementById(id);
  const isHtml = element instanceof HTMLElement;
  if (!isHtml) {
    return null;
  }
  return element;
}

// The element the focus goes to as the popup opens, from the choice Rust
// sent: the popup, a chosen element, or the first tabbable element.
function chooseInitial(choice, then) {
  if (choice === "popup") {
    then(popup);
    return;
  }
  const chosen = elementOfId(options.initialFocusId);
  const isElementChoice = choice === "element";
  const hasChosen = chosen !== null;
  const takesChosen = isElementChoice && hasChosen;
  if (takesChosen) {
    then(chosen);
    return;
  }
  askTabbable(candidatesOf(popup), (tabbable) => {
    const firstTabbable = tabbable[0];
    then(firstTabbable ?? popup);
  });
}

// Moves the focus into the popup as it opens, a microtask later, as Base
// UI's initialFocus effect does. Focus the person moved inside the popup
// meanwhile stays where it is.
function focusInitial(before) {
  queueMicrotask(() => {
    const choice = options.initialFocus;
    if (choice === "unchanged") {
      return;
    }
    const hadFocusInsideBefore = popup.contains(before);
    if (hadFocusInsideBefore) {
      return;
    }
    chooseInitial(choice, (element) => {
      const hadFocusInside = popup.contains(document.activeElement);
      const isPopup = element === popup;
      const shouldFocus = () => {
        if (!isOpen) {
          return false;
        }
        if (hadFocusInside) {
          return true;
        }
        const active = document.activeElement;
        const isOnTarget = active === element;
        const isInPopup = popup.contains(active);
        const movedInside = !isOnTarget && isInPopup;
        return !movedInside;
      };
      enqueueFocus(element, isPopup, shouldFocus);
    });
  });
}

// A guard took the focus: the Tab key goes on at the popup's other end.
function guardFocused(isBefore) {
  askTabbable(candidatesOf(popup), (tabbable) => {
    let target = tabbable[0];
    if (isBefore) {
      target = tabbable[tabbable.length - 1];
    }
    enqueueFocus(target, false);
  });
}

function listenToGuards() {
  const before = popup.previousElementSibling;
  const after = popup.nextElementSibling;
  if (isGuard(before)) {
    before.addEventListener("focusin", () => guardFocused(true));
  }
  if (isGuard(after)) {
    after.addEventListener("focusin", () => guardFocused(false));
  }
}

// Keeps the Tab key in a popup where it reaches nothing, as Base UI's
// modal focus manager does.
function holdTab(event) {
  if (event.key !== "Tab") {
    return;
  }
  const hasFocusInside = popup.contains(document.activeElement);
  if (!hasFocusInside) {
    return;
  }
  const reachesSomething = hasReachable(popup);
  if (reachesSomething) {
    return;
  }
  event.preventDefault();
  event.stopPropagation();
}

// Remembers the popup's tabbable element focused last.
function focusEntered(event) {
  const target = event.target;
  const isCandidate = target.matches(options.candidates);
  if (!isCandidate) {
    return;
  }
  const reached = isReachable(target);
  if (reached) {
    lastTabbable = target;
  }
}

// The focus left an element of the popup, read a microtask later as Base
// UI's handleFocusOutside does.
function focusLeft(event) {
  const target = event.target;
  const wentNowhere = event.relatedTarget === null;
  const wasInPopup = popup.contains(target);
  const remembers = wentNowhere && wasInPopup;
  if (remembers) {
    rememberFocused(target);
  }
  queueMicrotask(() => restoreFocus(target));
}

// The focused element left the page and the focus fell to <body>: the
// popup takes it, or its tabbable element focused last, as Base UI's
// restoreFocus says.
function restoreFocus(target) {
  const restore = options.restoreFocus;
  if (restore === "off") {
    return;
  }
  const isVisible = isElementVisible(target);
  if (isVisible) {
    return;
  }
  const active = document.activeElement;
  const isOnBody = active === null || active === document.body;
  if (!isOnBody) {
    return;
  }
  popup.focus();
  if (restore === "popup") {
    // A press may remove the focused element as the browser moves the
    // focus to it: focusing again a frame later wins.
    requestAnimationFrame(() => popup.focus());
    return;
  }
  askTabbable(candidatesOf(popup), (tabbable) => {
    const isStillTabbable = tabbable.includes(lastTabbable);
    let target = tabbable[tabbable.length - 1] ?? popup;
    if (isStillTabbable) {
      target = lastTabbable;
    }
    target.focus();
  });
}

function connectedTrigger() {
  const id = options.triggerId;
  if (id === null) {
    return null;
  }
  // getElementById finds only elements in the page.
  return document.getElementById(id);
}

function previousElement() {
  if (focusedBefore === null) {
    return null;
  }
  const isBody = focusedBefore.tagName === "BODY";
  if (isBody) {
    return null;
  }
  if (!focusedBefore.isConnected) {
    return null;
  }
  return focusedBefore;
}

// The trigger when it is still in the page, or the element focused before
// the popup opened, the other way round for a popup opened from the code,
// or else the element focused last before a popup opened.
function returnElement() {
  const trigger = connectedTrigger();
  const previous = previousElement();
  let chosen = trigger ?? previous;
  if (prefersPrevious) {
    chosen = previous ?? trigger;
  }
  return chosen ?? previouslyFocused();
}

// Gives the focus back once the popup has left the page, as Base UI's
// FloatingFocusManager does on unmount: to the element's first tabbable
// element, a microtask later. Focus that moved out of the popup to another
// element stays there.
function returnFocus(element, keyboard) {
  const active = document.activeElement;
  const isOnBody = active === null || active === document.body;
  const isInsidePopup = active !== null && popup.contains(active);
  queueMicrotask(() => {
    const elements = [element, ...candidatesOf(element)];
    askTabbable(elements, (tabbable) => {
      let target = element;
      if (tabbable.length > 0) {
        target = tabbable[0];
      }
      const isOnTarget = active === target;
      const stayedClose = isOnTarget || isOnBody || isInsidePopup;
      if (stayedClose) {
        target.focus({ preventScroll: true, focusVisible: keyboard });
      }
    });
  });
}

rememberFocused(focusedBefore);
listenToGuards();
document.addEventListener("keydown", holdTab);
if (options.closeOnFocusOut) {
  popup.addEventListener("focusin", focusEntered);
  popup.addEventListener("focusout", focusLeft);
}
setOpen(first.open);
let isClosing = false;
for (;;) {
  const message = await dioxus.recv();
  if (message.t === "options") {
    options = message.options;
    setOpen(message.open);
    continue;
  }
  if (message.t === "tabbable") {
    const request = requests.get(message.request);
    requests.delete(message.request);
    if (request) {
      const tabbable = message.positions.map((position) => request.elements[position]);
      request.then(tabbable);
    }
    const isDone = isClosing && requests.size === 0;
    if (isDone) {
      return;
    }
    continue;
  }
  // The popup has left the page.
  setOpen(false);
  document.removeEventListener("keydown", holdTab);
  popup.removeEventListener("focusin", focusEntered);
  popup.removeEventListener("focusout", focusLeft);
  if (!options.returnFocus) {
    return;
  }
  const element = returnElement();
  if (!element) {
    return;
  }
  isClosing = true;
  returnFocus(element, message.keyboard);
}
