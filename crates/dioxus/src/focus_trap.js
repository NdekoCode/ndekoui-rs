const popupId = "__POPUP__";
const first = await dioxus.recv();
let options = first.options;
const popup = document.getElementById(popupId);
if (!popup) {
  return;
}
const focusedBefore = document.activeElement;
const prefersPrevious = options.openedFromCode;
const guardAttribute = "data-base-ui-focus-guard";
const marker = "data-base-ui-inert";
const zeroTabIndexTags = new Set(["AUDIO", "VIDEO", "DETAILS"]);
const previouslyFocusedLimit = 20;
globalThis.ndekouiFocusMarks ??= { hidden: new WeakMap(), marked: new WeakMap(), hiddenByPage: new WeakSet(), locks: 0 };
globalThis.ndekouiFocusShared ??= { previouslyFocused: [], queued: null };
const marks = globalThis.ndekouiFocusMarks;
const shared = globalThis.ndekouiFocusShared;
const requests = new Map();
let nextRequest = 0;
let unmark = null;
let lastTabbable = null;
const outsideType = "outside";
const portalSelector = "[data-base-ui-portal]";
const clickTriggerSelector = "[data-base-ui-click-trigger]";
const tabIndexCopy = "data-tabindex";
let preventsReturn = false;
let isPointerDown = false;
let pointerTimer = null;
let pointerDownOutside = false;
let insideTree = false;
let blurTimer = null;
const cleanups = [];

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

function hideOthers() {
  const ownPortal = popup.closest("[data-base-ui-portal]");
  let nestedPortals = [];
  if (ownPortal) {
    nestedPortals = [...ownPortal.querySelectorAll("[data-base-ui-portal]")];
  }
  const guards = guardsOf(popup);
  const liveRegions = [...document.body.querySelectorAll("[aria-live]")];
  const keptForHiding = [popup, ...nestedPortals, ...guards, ...liveRegions];
  const inside = insideElements();
  keptForHiding.push(...inside);
  const neighbours = focusableNeighbours();
  keptForHiding.push(...neighbours);
  const keptForMarking = [popup, ...nestedPortals];
  let hidden = [];
  if (options.modal) {
    hidden = others(keptForHiding);
  }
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


function isReachable(element) {
  const tabIndex = tabIndexOf(element);
  const isInOrder = tabIndex >= 0;
  if (!isInOrder) {
    return false;
  }
  return isFocusable(element);
}

function hasReachable(container) {
  const candidates = candidatesOf(container);
  return candidates.some(isReachable);
}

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

function elementsOfIds(ids) {
  const found = [];
  for (const id of ids) {
    const element = document.getElementById(id);
    if (element) {
      found.push(element);
    }
  }
  return found;
}

function holdsNode(elements, node) {
  for (const element of elements) {
    const holds = element.contains(node);
    if (holds) {
      return true;
    }
  }
  return false;
}

function insideElements() {
  return elementsOfIds(options.insideIds);
}

function isInsideElements(node) {
  const inside = insideElements();
  return holdsNode(inside, node);
}

function isInsideTree(node) {
  const tree = elementsOfIds(options.treeIds);
  return holdsNode(tree, node);
}

function focusableNeighbours() {
  const previous = elementOfId(options.previousFocusableId);
  const next = elementOfId(options.nextFocusableId);
  const neighbours = [previous, next];
  return neighbours.filter((element) => element !== null);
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

function guardFocused(isBefore, event) {
  if (!options.modal) {
    nonModalGuardFocused(isBefore, event);
    return;
  }
  withPopupTabbable((tabbable) => {
    let target = tabbable[0];
    if (isBefore) {
      target = tabbable[tabbable.length - 1];
    }
    enqueueFocus(target, false);
  });
}

let popupTabbable = null;
let tabbableObserver = null;
let refreshQueued = false;

function refreshPopupTabbable() {
  refreshQueued = false;
  askTabbable(candidatesOf(popup), (tabbable) => {
    popupTabbable = tabbable;
  });
}

function queueTabbableRefresh() {
  if (refreshQueued) {
    return;
  }
  refreshQueued = true;
  queueMicrotask(refreshPopupTabbable);
}

function withPopupTabbable(then) {
  const known = popupTabbable;
  const isKnown = known !== null;
  const isFresh = isKnown && known.every(isInPage);
  if (isFresh) {
    then(known);
    return;
  }
  askTabbable(candidatesOf(popup), (tabbable) => {
    popupTabbable = tabbable;
    then(tabbable);
  });
}

function followPopupTabbable() {
  const watched = {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["tabindex", "disabled", "hidden", "inert", "contenteditable", "type"],
  };
  tabbableObserver = new MutationObserver(queueTabbableRefresh);
  tabbableObserver.observe(popup, watched);
  cleanups.push(() => tabbableObserver.disconnect());
  refreshPopupTabbable();
}

function listenToGuards() {
  const before = popup.previousElementSibling;
  const after = popup.nextElementSibling;
  if (isGuard(before)) {
    before.addEventListener("focusin", (event) => guardFocused(true, event));
  }
  if (isGuard(after)) {
    after.addEventListener("focusin", (event) => guardFocused(false, event));
  }
}

function nonModalGuardFocused(isBefore, event) {
  const node = portalNode();
  if (!node) {
    return;
  }
  const fromOutside = isOutsideEvent(event, node);
  const trigger = connectedTrigger();
  if (isBefore) {
    preventsReturn = false;
    if (fromOutside) {
      tabbableBesideFocus(true, trigger, focusElement);
      return;
    }
    const guards = outsideGuards();
    const previous = elementOfId(options.previousFocusableId);
    focusElement(previous ?? guards.before);
    return;
  }
  if (options.closeOnFocusOut) {
    preventsReturn = true;
  }
  if (fromOutside) {
    tabbableBesideFocus(false, trigger, focusElement);
    return;
  }
  const guards = outsideGuards();
  const next = elementOfId(options.nextFocusableId);
  focusElement(next ?? guards.after);
}

function outsideGuardFocused(event) {
  if (options.modal) {
    return;
  }
  const guards = outsideGuards();
  const target = event.target;
  const isBefore = target === guards.before;
  const isAfter = target === guards.after;
  const isOutsideGuard = isBefore || isAfter;
  if (!isOutsideGuard) {
    return;
  }
  const node = portalNode();
  if (!node) {
    return;
  }
  const fromOutside = isOutsideEvent(event, node);
  if (fromOutside) {
    const inside = insideGuard(isBefore);
    focusElement(inside);
    return;
  }
  const trigger = connectedTrigger();
  if (isBefore) {
    tabbableBesideFocus(false, trigger, focusElement, node);
    return;
  }
  tabbableBesideFocus(true, trigger, focusElement, node);
  if (options.closeOnFocusOut) {
    dioxus.send({ m: "focusOut" });
  }
}

function portalNode() {
  return popup.closest(portalSelector);
}

function outsideGuards() {
  const none = { before: null, after: null };
  const node = portalNode();
  if (!node) {
    return none;
  }
  const ownerSelector = `[aria-owns="${CSS.escape(node.id)}"]`;
  const owner = document.querySelector(ownerSelector);
  if (!owner) {
    return none;
  }
  const before = owner.previousElementSibling;
  const after = owner.nextElementSibling;
  return { before: outsideGuardOrNull(before), after: outsideGuardOrNull(after) };
}

function outsideGuardOrNull(element) {
  const isGuardElement = isGuard(element);
  if (!isGuardElement) {
    return null;
  }
  const isOutside = element.dataset.type === outsideType;
  if (!isOutside) {
    return null;
  }
  return element;
}

function insideGuard(isBefore) {
  let sibling = popup.nextElementSibling;
  if (isBefore) {
    sibling = popup.previousElementSibling;
  }
  const isGuardElement = isGuard(sibling);
  if (!isGuardElement) {
    return null;
  }
  return sibling;
}

function isOutsideEvent(event, container) {
  const related = event.relatedTarget;
  if (related === null) {
    return true;
  }
  return !container.contains(related);
}

function focusElement(element) {
  if (!element) {
    return;
  }
  element.focus();
}

function tabbableBesideFocus(forward, reference, then, skipped = null) {
  let candidates = candidatesOf(document.body);
  if (skipped) {
    candidates = candidates.filter((element) => !skipped.contains(element));
  }
  askTabbable(candidates, (tabbable) => {
    const position = tabbable.indexOf(document.activeElement);
    const isInList = position >= 0;
    let next = tabbable.length - 1;
    if (forward) {
      next = 0;
    }
    if (isInList && forward) {
      next = position + 1;
    }
    if (isInList && !forward) {
      next = position - 1;
    }
    const found = tabbable[next];
    then(found ?? reference);
  });
}

function focusCrossedPortal(event) {
  const node = portalNode();
  if (!node) {
    return;
  }
  const hasRelated = event.relatedTarget !== null;
  if (!hasRelated) {
    return;
  }
  const crossesNode = isOutsideEvent(event, node);
  if (!crossesNode) {
    return;
  }
  const isFocusIn = event.type === "focusin";
  if (isFocusIn) {
    enableFocusInside(node);
    return;
  }
  disableFocusInside(node);
}

function disableFocusInside(node) {
  askTabbable(candidatesOf(node), (tabbable) => {
    for (const element of tabbable) {
      const kept = element.getAttribute("tabindex") ?? "";
      element.setAttribute(tabIndexCopy, kept);
      element.setAttribute("tabindex", "-1");
    }
  });
}

function enableFocusInside(node) {
  const kept = node.querySelectorAll(`[${tabIndexCopy}]`);
  for (const element of kept) {
    const value = element.getAttribute(tabIndexCopy);
    element.removeAttribute(tabIndexCopy);
    if (value === "") {
      element.removeAttribute("tabindex");
      continue;
    }
    element.setAttribute("tabindex", value);
  }
}

function pressStarted() {
  isPointerDown = true;
  clearTimeout(pointerTimer);
  pointerTimer = setTimeout(() => {
    isPointerDown = false;
  }, 0);
}

function holdsPress(target) {
  if (!(target instanceof Node)) {
    return false;
  }
  const inPopup = popup.contains(target);
  const trigger = connectedTrigger();
  const onTrigger = trigger !== null && trigger.contains(target);
  const node = portalNode();
  const inPortal = node !== null && node.contains(target);
  const isNear = inPopup || onTrigger || inPortal;
  if (isNear) {
    return true;
  }
  return isInsideElements(target);
}

function pointerPressed(event) {
  const target = event.target;
  const isInside = holdsPress(target);
  pointerDownOutside = !isInside;
  if (!(target instanceof Element)) {
    return;
  }
  const clickTrigger = target.closest(clickTriggerSelector);
  if (clickTrigger) {
    pressStarted();
  }
}

function pressEnded() {
  pointerDownOutside = false;
}

function markInsideTree() {
  if (pointerDownOutside) {
    return;
  }
  insideTree = true;
  clearTimeout(blurTimer);
  blurTimer = setTimeout(() => {
    insideTree = false;
  }, 0);
}

function isRelated(related) {
  if (related === null) {
    return false;
  }
  const trigger = connectedTrigger();
  const onTrigger = trigger !== null && trigger.contains(related);
  const inPopup = popup.contains(related);
  const holdsPopup = related.contains(popup);
  const node = portalNode();
  const inPortal = node !== null && node.contains(related);
  const isNear = onTrigger || inPopup || holdsPopup || inPortal;
  if (isNear) {
    return true;
  }
  const isInside = isInsideElements(related);
  if (isInside) {
    return true;
  }
  const isGuardElement = isRelatedGuard(related);
  if (isGuardElement) {
    return true;
  }
  return isInsideTree(related);
}

function isRelatedGuard(related) {
  const isGuardElement = isGuard(related);
  if (!isGuardElement) {
    return false;
  }
  const outside = outsideGuards();
  const guards = [insideGuard(true), insideGuard(false), outside.before, outside.after];
  const neighbours = focusableNeighbours();
  guards.push(...neighbours);
  return guards.includes(related);
}

function listenTo(target, kind, handler, capture) {
  target.addEventListener(kind, handler, capture);
  cleanups.push(() => target.removeEventListener(kind, handler, capture));
}

function holdTab(event) {
  if (!options.modal) {
    return;
  }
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

function focusLeft(event, fromTrigger) {
  const target = event.target;
  const related = event.relatedTarget;
  const wentNowhere = related === null;
  const wasInPopup = popup.contains(target);
  const remembers = options.modal && wentNowhere && wasInPopup;
  if (remembers) {
    rememberFocused(target);
  }
  queueMicrotask(() => afterFocusLeft(related, target, fromTrigger));
}

function afterFocusLeft(related, target, fromTrigger) {
  const isRelatedTarget = isRelated(related);
  if (!fromTrigger) {
    const stops = restoreFocus(target);
    if (stops) {
      return;
    }
  }
  if (insideTree) {
    insideTree = false;
    return;
  }
  if (options.modal) {
    return;
  }
  if (related === null) {
    return;
  }
  if (isRelatedTarget) {
    return;
  }
  if (isPointerDown) {
    return;
  }
  const wentBack = related === previouslyFocused();
  if (wentBack) {
    return;
  }
  preventsReturn = true;
  dioxus.send({ m: "focusOut" });
}

function restoreFocus(target) {
  const restore = options.restoreFocus;
  if (restore === "off") {
    return false;
  }
  const isVisible = isElementVisible(target);
  if (isVisible) {
    return false;
  }
  const active = document.activeElement;
  const isOnBody = active === null || active === document.body;
  if (!isOnBody) {
    return false;
  }
  popup.focus();
  if (restore === "popup") {
    requestAnimationFrame(() => popup.focus());
    return true;
  }
  askTabbable(candidatesOf(popup), (tabbable) => {
    const isStillTabbable = tabbable.includes(lastTabbable);
    let target = tabbable[tabbable.length - 1] ?? popup;
    if (isStillTabbable) {
      target = lastTabbable;
    }
    target.focus();
  });
  return false;
}

function connectedTrigger() {
  const id = options.triggerId;
  if (id === null) {
    return null;
  }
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

function returnElement() {
  const trigger = connectedTrigger();
  const previous = previousElement();
  let chosen = trigger ?? previous;
  if (prefersPrevious) {
    chosen = previous ?? trigger;
  }
  return chosen ?? previouslyFocused();
}

function holdsFocus(active) {
  const inPopup = popup.contains(active);
  if (inPopup) {
    return true;
  }
  const isInside = isInsideElements(active);
  if (isInside) {
    return true;
  }
  return isInsideTree(active);
}

function returnFocus(element, keyboard) {
  const active = document.activeElement;
  const isOnBody = active === null || active === document.body;
  const isInsidePopup = active !== null && holdsFocus(active);
  queueMicrotask(() => {
    const elements = [element, ...candidatesOf(element)];
    askTabbable(elements, (tabbable) => {
      let target = element;
      if (tabbable.length > 0) {
        target = tabbable[0];
      }
      const isOnTarget = active === target;
      const stayedClose = isOnTarget || isOnBody || isInsidePopup;
      if (!stayedClose) {
        return;
      }
      const options = { preventScroll: true };
      if (keyboard) {
        options.focusVisible = true;
      }
      target.focus(options);
    });
  });
}

rememberFocused(focusedBefore);
listenToGuards();
if (options.modal) {
  followPopupTabbable();
}
listenTo(document, "keydown", holdTab, false);
listenTo(document, "pointerdown", pointerPressed, true);
listenTo(document, "pointerup", pressEnded, true);
listenTo(document, "pointercancel", pressEnded, true);
listenTo(document, "focusin", outsideGuardFocused, true);
if (options.closeOnFocusOut) {
  listenTo(popup, "focusin", focusEntered, false);
  listenTo(popup, "focusout", (event) => focusLeft(event, false), false);
  const trigger = connectedTrigger();
  if (trigger) {
    listenTo(trigger, "focusout", (event) => focusLeft(event, true), false);
    listenTo(trigger, "pointerdown", pressStarted, false);
  }
  const node = portalNode();
  if (node) {
    listenTo(popup, "focusout", markInsideTree, true);
  }
}
if (!options.modal) {
  const node = portalNode();
  if (node) {
    listenTo(node, "focusin", focusCrossedPortal, true);
    listenTo(node, "focusout", focusCrossedPortal, true);
    enableFocusInside(node);
  }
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
  if (message.t === "skipReturn") {
    preventsReturn = true;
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
  setOpen(false);
  for (const cleanup of cleanups) {
    cleanup();
  }
  clearTimeout(pointerTimer);
  clearTimeout(blurTimer);
  const prevents = preventsReturn;
  preventsReturn = false;
  if (!options.returnFocus) {
    return;
  }
  if (prevents) {
    return;
  }
  const element = returnElement();
  if (!element) {
    return;
  }
  isClosing = true;
  returnFocus(element, message.keyboard);
}
