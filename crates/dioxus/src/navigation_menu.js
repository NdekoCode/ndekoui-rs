// The page work of one navigation menu, as Base UI 1.9.0's parts do it:
// each content moves into the popup's viewport, the popup holds the size of
// the content it leaves for a frame and then takes the next one's so a CSS
// transition morphs it, the four focus guards walk the Tab key between the
// active trigger and the popup, and Rust hears when the focus leaves the
// menu or the window resizes. Rust tells it when the popup leaves the page.
// Slots: __ROOT__ (the root's mark), __POPUP__, __VIEWPORT__ and
// __POSITIONER__ (element ids).
const ROOT = '[data-ndekoui-navigation-menu="__ROOT__"]';
const CONTENT = '[data-ndekoui-navigation-content="__ROOT__"]';
const POPUP_ID = '__POPUP__';
const VIEWPORT_ID = '__VIEWPORT__';
const POSITIONER_ID = '__POSITIONER__';
const TRIGGER = '[data-base-ui-navigation-menu-trigger]';
const CANDIDATES =
  'a[href],button,input,select,textarea,summary,details,iframe,object,embed,[tabindex],[contenteditable]:not([contenteditable="false"]),audio[controls],video[controls]';

let popup = null;
let positioner = null;
let previousSize = { width: 0, height: 0 };
let activeContent = null;
let sizeRun = 0;
let resetRun = 0;
let positionerListeners = null;

const sizeObserver = new ResizeObserver(() => {
  if (popup) {
    previousSize = { width: popup.offsetWidth, height: popup.offsetHeight };
  }
});

function rootElement() {
  return document.querySelector(ROOT);
}

// floating-ui's getCssDimensions.
function cssDimensions(element) {
  const css = getComputedStyle(element);
  let width = parseFloat(css.width) || 0;
  let height = parseFloat(css.height) || 0;
  const offsetWidth = element.offsetWidth;
  const offsetHeight = element.offsetHeight;
  if (Math.round(width) !== offsetWidth || Math.round(height) !== offsetHeight) {
    width = offsetWidth;
    height = offsetHeight;
  }
  return { width, height };
}

function setPopupSize(width, height) {
  popup.style.setProperty('--popup-width', width);
  popup.style.setProperty('--popup-height', height);
}

function setPositionerSize(width, height) {
  positioner.style.setProperty('--positioner-width', width);
  positioner.style.setProperty('--positioner-height', height);
}

function clearFixedSizes() {
  popup.style.removeProperty('--popup-width');
  popup.style.removeProperty('--popup-height');
  positioner.style.removeProperty('--positioner-width');
  positioner.style.removeProperty('--positioner-height');
}

function finiteAnimations(element) {
  if (typeof element.getAnimations !== 'function') {
    return [];
  }
  return element.getAnimations().filter((animation) => {
    const timing = animation.effect?.getTiming?.();
    if (!timing) {
      return true;
    }
    const duration = Number(timing.duration) || 0;
    const iterations = timing.iterations ?? 1;
    return Number.isFinite(duration * iterations);
  });
}

// Base UI's scheduleAutoSizeReset: the popup's size goes back to `auto`
// once its animations end.
function scheduleAutoSizeReset(element) {
  resetRun += 1;
  const number = resetRun;
  requestAnimationFrame(() => {
    const finished = finiteAnimations(element).map((animation) => animation.finished.catch(() => {}));
    Promise.all(finished).then(() => {
      if (number === resetRun && element === popup) {
        setPopupSize('auto', 'auto');
      }
    });
  });
}

// Base UI's handleValueChange.
function handleValueChange(currentWidth, currentHeight) {
  resetRun += 1;
  clearFixedSizes();
  const measured = cssDimensions(popup);
  const measuredWidth = measured.width || previousSize.width;
  const measuredHeight = measured.height || previousSize.height;
  if (currentWidth === 0 || currentHeight === 0) {
    currentWidth = measuredWidth;
    currentHeight = measuredHeight;
  }
  setPopupSize(`${currentWidth}px`, `${currentHeight}px`);
  setPositionerSize(`${measuredWidth}px`, `${measuredHeight}px`);
  sizeRun += 1;
  const number = sizeRun;
  const element = popup;
  requestAnimationFrame(() => {
    if (number !== sizeRun || element !== popup || !popup.hasAttribute('data-open')) {
      return;
    }
    setPopupSize(`${measuredWidth}px`, `${measuredHeight}px`);
    scheduleAutoSizeReset(popup);
  });
}

// Base UI's syncCurrentSize.
function syncCurrentSize() {
  sizeRun += 1;
  resetRun += 1;
  clearFixedSizes();
  const { width, height } = cssDimensions(popup);
  if (width === 0 || height === 0) {
    return;
  }
  previousSize = { width, height };
  setPopupSize('auto', 'auto');
  setPositionerSize(`${width}px`, `${height}px`);
}

// The size the popup shows now: its fixed size while it morphs, else the
// size it was last drawn at.
function currentSize() {
  const width = popup.style.getPropertyValue('--popup-width');
  const isFixed = width !== '' && width !== 'auto';
  if (isFixed) {
    return cssDimensions(popup);
  }
  return previousSize;
}

// Base UI's getPositionerFixedSize, held as the popup closes.
function holdClosingSize() {
  const width = parseFloat(positioner.style.getPropertyValue('--positioner-width')) || 0;
  const height = parseFloat(positioner.style.getPropertyValue('--positioner-height')) || 0;
  if (width <= 0 || height <= 0) {
    return;
  }
  setPopupSize(`${width}px`, `${height}px`);
  setPositionerSize(`${width}px`, `${height}px`);
}

function isOutsideEvent(event, container) {
  const related = event.relatedTarget;
  return !related || !container.contains(related);
}

// The positioner's elements leave the Tab order while the focus is
// outside it, as Base UI's positioner does for its portal.
function watchPositioner(element) {
  if (positionerListeners) {
    positionerListeners();
    positionerListeners = null;
  }
  if (!element) {
    return;
  }
  const onFocus = (event) => {
    if (!isOutsideEvent(event, element)) {
      return;
    }
    if (event.type === 'focusin') {
      enableFocusInside(element);
    } else {
      disableFocusInside(element);
    }
  };
  element.addEventListener('focusin', onFocus, true);
  element.addEventListener('focusout', onFocus, true);
  positionerListeners = () => {
    element.removeEventListener('focusin', onFocus, true);
    element.removeEventListener('focusout', onFocus, true);
  };
}

function isTabbable(element) {
  if (element.tabIndex < 0 || element.disabled) {
    return false;
  }
  if (element.closest('[inert]')) {
    return false;
  }
  return element.getClientRects().length > 0;
}

function tabbables(container) {
  return [...container.querySelectorAll(CANDIDATES)].filter(isTabbable);
}

function disableFocusInside(container) {
  for (const element of tabbables(container)) {
    element.setAttribute('data-tabindex', element.getAttribute('tabindex') ?? '');
    element.setAttribute('tabindex', '-1');
  }
}

function enableFocusInside(container) {
  for (const element of container.querySelectorAll('[data-tabindex]')) {
    const kept = element.getAttribute('data-tabindex');
    element.removeAttribute('data-tabindex');
    if (kept) {
      element.setAttribute('tabindex', kept);
    } else {
      element.removeAttribute('tabindex');
    }
  }
}

// Base UI's getNextTabbable and getPreviousTabbable.
function tabbableBeside(step, reference) {
  const list = tabbables(document.body);
  if (list.length > 0) {
    const position = list.indexOf(document.activeElement);
    let next = null;
    if (position === -1) {
      next = step > 0 ? list[0] : list[list.length - 1];
    } else {
      next = list[position + step] ?? null;
    }
    if (next) {
      return next;
    }
  }
  return reference;
}

function focus(element) {
  element?.focus();
}

// The four guards: two after the active trigger, two around the viewport.
function guards() {
  const root = rootElement();
  const trigger = root?.querySelector(`${TRIGGER}[aria-expanded="true"]`);
  const beforeOutside = trigger?.nextElementSibling ?? null;
  const owner = beforeOutside?.nextElementSibling ?? null;
  const afterOutside = owner?.nextElementSibling ?? null;
  const viewport = document.getElementById(VIEWPORT_ID);
  const beforeInside = viewport?.previousElementSibling ?? null;
  const afterInside = viewport?.nextElementSibling ?? null;
  return { root, trigger, beforeOutside, afterOutside, beforeInside, afterInside };
}

function onGuardFocus(event) {
  const target = event.target;
  if (!(target instanceof Element) || !target.hasAttribute('data-base-ui-focus-guard')) {
    return;
  }
  const found = guards();
  const reference = positioner;
  const fromOutside = reference ? isOutsideEvent(event, reference) : false;
  if (target === found.beforeOutside) {
    if (fromOutside) {
      focus(found.beforeInside);
    } else {
      focus(tabbableBeside(-1, found.trigger));
    }
    return;
  }
  if (target === found.afterOutside) {
    if (fromOutside) {
      focus(found.afterInside ?? found.trigger);
      return;
    }
    const next = tabbableBeside(1, found.trigger);
    focus(next);
    if (!found.root?.contains(next)) {
      dioxus.send({ kind: 'close' });
    }
    return;
  }
  if (target === found.beforeInside && reference) {
    if (fromOutside) {
      focus(tabbableBeside(1, reference));
    } else {
      focus(found.beforeOutside);
    }
    return;
  }
  if (target === found.afterInside && reference) {
    if (fromOutside) {
      focus(tabbableBeside(-1, reference));
    } else {
      focus(found.afterOutside);
    }
  }
}

// Base UI's isOutsideMenuEvent, for the blur of a trigger or a link.
function onFocusOut(event) {
  const target = event.target;
  if (!(target instanceof Element) || !popup || !positioner) {
    return;
  }
  const root = rootElement();
  const isTrigger = root?.contains(target) && target.matches(TRIGGER);
  const isLink = target.matches('a') && (root?.contains(target) || popup.contains(target));
  if (!isTrigger && !isLink) {
    return;
  }
  const related = event.relatedTarget;
  const stays =
    popup.contains(target) || (related && (popup.contains(related) || root?.contains(related)));
  if (!stays) {
    dioxus.send({ kind: 'close' });
  }
}

// Moves each content into the viewport, then sizes the popup when the
// active content changes.
function follow(mutations) {
  const nextPopup = document.getElementById(POPUP_ID);
  if (nextPopup !== popup) {
    if (popup) {
      sizeObserver.unobserve(popup);
    }
    popup = nextPopup;
    previousSize = { width: 0, height: 0 };
    activeContent = null;
    if (popup) {
      sizeObserver.observe(popup);
    }
  }
  const nextPositioner = document.getElementById(POSITIONER_ID);
  if (nextPositioner !== positioner) {
    positioner = nextPositioner;
    watchPositioner(positioner);
  }
  const before = popup && positioner ? currentSize() : null;
  const viewport = document.getElementById(VIEWPORT_ID);
  if (viewport) {
    for (const content of document.querySelectorAll(CONTENT)) {
      if (content.parentElement !== viewport) {
        viewport.appendChild(content);
      }
    }
  }
  if (!popup || !positioner || !viewport) {
    return;
  }
  const isOpen = popup.hasAttribute('data-open');
  if (!isOpen) {
    if (mutations.some((mutation) => mutation.target === popup && mutation.attributeName === 'data-open')) {
      sizeRun += 1;
      resetRun += 1;
      holdClosingSize();
    }
    return;
  }
  const active = viewport.querySelector(`:scope > ${CONTENT}[data-open]`);
  if (active && active !== activeContent) {
    const isFirst = activeContent === null;
    activeContent = active;
    const size = isFirst ? cssDimensions(popup) : before;
    handleValueChange(size.width, size.height);
    return;
  }
  const entered = mutations.some(
    (mutation) =>
      mutation.target === popup &&
      mutation.attributeName === 'data-starting-style' &&
      mutation.oldValue !== null &&
      !popup.hasAttribute('data-starting-style'),
  );
  if (entered) {
    const size = cssDimensions(popup);
    handleValueChange(size.width, size.height);
  }
}

const observer = new MutationObserver(follow);
observer.observe(document.body, {
  childList: true,
  subtree: true,
  attributes: true,
  attributeOldValue: true,
  attributeFilter: ['data-open', 'data-starting-style', 'id', 'data-ndekoui-navigation-content'],
});
follow([]);

const onResize = () => {
  if (popup && positioner && popup.hasAttribute('data-open')) {
    requestAnimationFrame(syncCurrentSize);
  }
  dioxus.send({ kind: 'resize' });
};
window.addEventListener('resize', onResize);
document.addEventListener('focusin', onGuardFocus);
document.addEventListener('focusout', onFocusOut, true);

// Rust's messages: the popup left the page, and the focus goes back to the
// trigger `trigger` when it was in the popup or fell to the page's body.
while (true) {
  const message = await dioxus.recv();
  if (message?.kind === 'stop') {
    break;
  }
  if (message?.kind === 'unmount') {
    const active = document.activeElement;
    const lost = !active || active === document.body;
    const inside = popup ? popup.contains(active) : false;
    const trigger = message.trigger ? document.getElementById(message.trigger) : null;
    if (message.returns && (lost || inside) && trigger) {
      trigger.focus({ preventScroll: true });
    }
  }
}
observer.disconnect();
sizeObserver.disconnect();
watchPositioner(null);
window.removeEventListener('resize', onResize);
document.removeEventListener('focusin', onGuardFocus);
document.removeEventListener('focusout', onFocusOut, true);
