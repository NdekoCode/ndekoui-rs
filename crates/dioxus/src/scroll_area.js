// The scroll area of Base UI 1.9.0 on the page, for the Dioxus parts. Dioxus
// desktop and mobile run Rust outside the webview, so the script measures the
// parts, places the thumbs on every scroll, follows the pointer and sends Rust
// the state the parts draw: hover, scrolling, sizes, hidden scrollbars and
// overflowed edges. The layout repeats `ndekoui_core::scroll_area`, which the
// Leptos parts apply. The root carries its `data-ndekoui-scroll-area` mark
// once it has mounted.
const rootId = "__ROOT_ID__";
const scrollTimeout = __SCROLL_TIMEOUT__;
const scrollEnd = __SCROLL_END__;
const minThumbSize = __MIN_THUMB_SIZE__;
const overflowVars = __OVERFLOW_VARS__;
const firstThresholds = __THRESHOLDS__;
const root = document.querySelector(`[data-ndekoui-scroll-area="${rootId}"]`);
if (!root) {
  return;
}
const viewportSelector = `[data-id="${rootId}-viewport"]`;
const scrollbarSelector = `[data-id="${rootId}-scrollbar"]`;
const thumbSelector = "[data-orientation]";
const cornerSelector = ':scope > [aria-hidden="true"]:not([data-id])';
const vertical = "vertical";
const touch = "touch";
const edgeTolerance = 1;
const nonPassive = { passive: false };

let thresholds = thresholdsOf(firstThresholds);
const state = {
  hovering: false,
  scrollingX: false,
  scrollingY: false,
  measured: false,
  cornerWidth: 0,
  cornerHeight: 0,
  thumbWidth: 0,
  thumbHeight: 0,
  hiddenX: true,
  hiddenY: true,
  hiddenCorner: true,
  xStart: false,
  xEnd: false,
  yStart: false,
  yEnd: false,
};
let hasChanges = false;
let isOpen = true;
let touchModality = false;
let isProgrammatic = true;
let lastMeasured = null;
let lastScroll = { x: 0, y: 0 };
let observedViewport = null;
let hasReported = false;
const drag = {
  pointer: null,
  orientation: vertical,
  startX: 0,
  startY: 0,
  startLeft: 0,
  startTop: 0,
  savedSnap: null,
};
const timers = { x: 0, y: 0, scrollEnd: 0, animations: 0 };
const bound = new WeakSet();
const listeners = [];

function thresholdsOf(values) {
  const [xStart, xEnd, yStart, yEnd] = values;
  return { xStart, xEnd, yStart, yEnd };
}

// Keeps the changes, sent together by `flush`.
function update(changes) {
  for (const key of Object.keys(changes)) {
    const next = changes[key];
    const isSame = state[key] === next;
    if (isSame) {
      continue;
    }
    state[key] = next;
    hasChanges = true;
  }
}

function flush() {
  const canSend = hasChanges && isOpen;
  if (!canSend) {
    return;
  }
  hasChanges = false;
  dioxus.send({ ...state });
}

function listen(element, type, listener, options) {
  element.addEventListener(type, listener, options);
  listeners.push({ element, type, listener, options });
}

function parts() {
  const viewport = root.querySelector(viewportSelector);
  const scrollbars = root.querySelectorAll(scrollbarSelector);
  let scrollbarX = null;
  let scrollbarY = null;
  for (const scrollbar of scrollbars) {
    const isVertical = scrollbar.getAttribute("data-orientation") === vertical;
    if (isVertical) {
      scrollbarY ??= scrollbar;
      continue;
    }
    scrollbarX ??= scrollbar;
  }
  const thumbX = scrollbarX?.querySelector(thumbSelector) ?? null;
  const thumbY = scrollbarY?.querySelector(thumbSelector) ?? null;
  const corner = root.querySelector(cornerSelector);
  return { viewport, scrollbarX, scrollbarY, thumbX, thumbY, corner };
}

function thumbOf(orientation) {
  const found = parts();
  const isVertical = orientation === vertical;
  if (isVertical) {
    return found.thumbY;
  }
  return found.thumbX;
}

function scrollbarOf(orientation) {
  const found = parts();
  const isVertical = orientation === vertical;
  if (isVertical) {
    return found.scrollbarY;
  }
  return found.scrollbarX;
}

// The padding or the margins at both ends of an axis, as Base UI reads
// them: across, a margin counts its start twice.
function spacing(element, property, axis) {
  if (!element) {
    return 0;
  }
  const styles = getComputedStyle(element);
  const isAcross = axis === "x";
  let side = "Block";
  if (isAcross) {
    side = "Inline";
  }
  const start = parseFloat(styles[`${property}${side}Start`]);
  const isMargin = property === "margin";
  const doublesStart = isAcross && isMargin;
  if (doublesStart) {
    return start * 2;
  }
  const end = parseFloat(styles[`${property}${side}End`]);
  return start + end;
}

// A scroll position, snapped to an edge within a pixel of it.
function snapToEdge(value, max) {
  if (max <= 0) {
    return 0;
  }
  const clamped = Math.max(0, Math.min(value, max));
  const toEnd = max - clamped;
  const nearStart = clamped <= edgeTolerance;
  const nearEnd = toEnd <= edgeTolerance;
  const nearBoth = nearStart && nearEnd;
  if (nearBoth) {
    const startIsCloser = clamped <= toEnd;
    if (startIsCloser) {
      return 0;
    }
    return max;
  }
  if (nearStart) {
    return 0;
  }
  if (nearEnd) {
    return max;
  }
  return clamped;
}

// The thumb's offset along its track; past an edge it shrinks against it.
function thumbOffset(thumb, sizeVar, fromStart, track) {
  const clamped = Math.max(0, Math.min(fromStart, track.maxScroll));
  const overscroll = fromStart - clamped;
  const stretched = track.content + Math.abs(overscroll);
  const shrunk = (track.size * track.content) / stretched;
  const nextSize = Math.max(minThumbSize, shrunk);
  let sizeValue = "";
  if (overscroll) {
    sizeValue = `${nextSize}px`;
  }
  thumb.style.setProperty(sizeVar, sizeValue);
  let offset = 0;
  if (track.maxScroll) {
    const share = clamped / track.maxScroll;
    offset = share * track.maxOffset;
  }
  const isPastEnd = overscroll > 0;
  if (isPastEnd) {
    const push = track.size - nextSize;
    offset += push;
  }
  return offset;
}

function lengthOf(element, ideal, cornerRoom) {
  if (!element) {
    return ideal;
  }
  return Math.min(element.offsetWidth - cornerRoom, ideal);
}

function heightOf(element, ideal, cornerRoom) {
  if (!element) {
    return ideal;
  }
  return Math.min(element.offsetHeight - cornerRoom, ideal);
}

// Measures the viewport and the scrollbars, sizes and places the thumbs,
// writes the overflow properties and updates the state.
function compute() {
  if (!isOpen) {
    return;
  }
  const found = parts();
  const { viewport, scrollbarX, scrollbarY, thumbX, thumbY, corner } = found;
  if (!viewport) {
    return;
  }
  bind(found);
  const contentHeight = viewport.scrollHeight;
  const contentWidth = viewport.scrollWidth;
  const clientHeight = viewport.clientHeight;
  const clientWidth = viewport.clientWidth;
  const scrollTop = viewport.scrollTop;
  const scrollLeft = viewport.scrollLeft;
  const isFirst = lastMeasured === null;
  lastMeasured = { clientHeight, contentHeight, clientWidth, contentWidth };
  if (isFirst) {
    update({ measured: true });
  }
  const isEmpty = contentHeight === 0 || contentWidth === 0;
  if (isEmpty) {
    flush();
    return;
  }
  const hiddenY = clientHeight >= contentHeight;
  const hiddenX = clientWidth >= contentWidth;
  const hiddenCorner = hiddenY || hiddenX;
  const ratioX = clientWidth / contentWidth;
  const ratioY = clientHeight / contentHeight;
  const maxLeft = Math.max(0, contentWidth - clientWidth);
  const maxTop = Math.max(0, contentHeight - clientHeight);
  let leftFromStart = 0;
  let leftFromEnd = 0;
  if (!hiddenX) {
    leftFromStart = snapToEdge(scrollLeft, maxLeft);
    leftFromEnd = maxLeft - leftFromStart;
  }
  let topFromStart = 0;
  let topFromEnd = 0;
  if (!hiddenY) {
    topFromStart = snapToEdge(scrollTop, maxTop);
    topFromEnd = maxTop - topFromStart;
  }
  let shownWidth = 0;
  if (!hiddenX) {
    shownWidth = clientWidth;
  }
  let shownHeight = 0;
  if (!hiddenY) {
    shownHeight = clientHeight;
  }
  let cornerWidth = 0;
  let cornerHeight = 0;
  const hasBoth = !hiddenX && !hiddenY;
  if (hasBoth) {
    cornerWidth = scrollbarY?.offsetWidth || 0;
    cornerHeight = scrollbarX?.offsetHeight || 0;
  }
  // The tracks leave room for the corner until it has a size.
  const isCornerUnsized = state.cornerWidth === 0 && state.cornerHeight === 0;
  let cornerRoomX = 0;
  let cornerRoomY = 0;
  if (isCornerUnsized) {
    cornerRoomX = cornerWidth;
    cornerRoomY = cornerHeight;
  }
  const paddingX = spacing(scrollbarX, "padding", "x");
  const paddingY = spacing(scrollbarY, "padding", "y");
  const marginX = spacing(thumbX, "margin", "x");
  const marginY = spacing(thumbY, "margin", "y");
  const idealWidth = shownWidth - paddingX - marginX;
  const idealHeight = shownHeight - paddingY - marginY;
  const maxWidth = lengthOf(scrollbarX, idealWidth, cornerRoomX);
  const maxHeight = heightOf(scrollbarY, idealHeight, cornerRoomY);
  const thumbWidth = Math.max(minThumbSize, maxWidth * ratioX);
  const thumbHeight = Math.max(minThumbSize, maxHeight * ratioY);
  update({ thumbWidth, thumbHeight });
  const placesY = scrollbarY && thumbY;
  if (placesY) {
    const maxOffset = scrollbarY.offsetHeight - thumbHeight - paddingY - marginY;
    const track = { maxScroll: maxTop, content: contentHeight, size: thumbHeight, maxOffset };
    const offset = thumbOffset(thumbY, "--scroll-area-thumb-height", scrollTop, track);
    thumbY.style.transform = `translate3d(0,${offset}px,0)`;
  }
  const placesX = scrollbarX && thumbX;
  if (placesX) {
    const maxOffset = scrollbarX.offsetWidth - thumbWidth - paddingX - marginX;
    const track = { maxScroll: maxLeft, content: contentWidth, size: thumbWidth, maxOffset };
    const offset = thumbOffset(thumbX, "--scroll-area-thumb-width", scrollLeft, track);
    thumbX.style.transform = `translate3d(${offset}px,0,0)`;
  }
  const overflow = [leftFromStart, leftFromEnd, topFromStart, topFromEnd];
  overflowVars.forEach((name, index) => {
    viewport.style.setProperty(name, `${overflow[index]}px`);
  });
  if (corner) {
    update({ cornerWidth, cornerHeight });
  }
  update({ hiddenX, hiddenY, hiddenCorner });
  update({
    xStart: !hiddenX && leftFromStart > thresholds.xStart,
    xEnd: !hiddenX && leftFromEnd > thresholds.xEnd,
    yStart: !hiddenY && topFromStart > thresholds.yStart,
    yEnd: !hiddenY && topFromEnd > thresholds.yEnd,
  });
  flush();
}

function scrollingKey(axis) {
  const isAcross = axis === "x";
  if (isAcross) {
    return "scrollingX";
  }
  return "scrollingY";
}

// The axis scrolls for a while after its last move.
function startScrolling(axis) {
  const key = scrollingKey(axis);
  update({ [key]: true });
  clearTimeout(timers[axis]);
  timers[axis] = setTimeout(() => {
    update({ [key]: false });
    flush();
  }, scrollTimeout);
}

function handleScroll(left, top) {
  const movedX = left - lastScroll.x !== 0;
  const movedY = top - lastScroll.y !== 0;
  lastScroll = { x: left, y: top };
  if (movedY) {
    startScrolling("y");
  }
  if (movedX) {
    startScrolling("x");
  }
}

function onViewportScroll(event) {
  const viewport = event.currentTarget;
  compute();
  // A scroll in touch modality is the user's, since WebKit sends no event
  // for a touch that catches a momentum scroll.
  const isUser = touchModality || !isProgrammatic;
  if (isUser) {
    handleScroll(viewport.scrollLeft, viewport.scrollTop);
  }
  // Scrolls stay the user's until they come to rest.
  clearTimeout(timers.scrollEnd);
  timers.scrollEnd = setTimeout(() => {
    isProgrammatic = true;
  }, scrollEnd);
  flush();
}

function onUserInteraction() {
  isProgrammatic = false;
}

function trackModality(event) {
  touchModality = event.pointerType === touch;
}

function onRootPointer(event) {
  trackModality(event);
  const isTouch = event.pointerType === touch;
  if (isTouch) {
    return;
  }
  const isInside = root.contains(event.target);
  update({ hovering: isInside });
  flush();
}

function onRootLeave() {
  update({ hovering: false });
  flush();
}

// Turns the viewport's snapping off for a drag, keeping what it was.
function disableSnap() {
  const viewport = parts().viewport;
  const canSave = viewport && drag.savedSnap === null;
  if (!canSave) {
    return;
  }
  drag.savedSnap = viewport.style.scrollSnapType;
  viewport.style.scrollSnapType = "none";
}

// A press on a thumb, or the end of a press on its track: the thumb
// captures the pointer and drags.
function onPress(event) {
  if (event.button !== 0) {
    return;
  }
  const hasDrag = drag.pointer !== null;
  if (hasDrag) {
    const activeThumb = thumbOf(drag.orientation);
    const holds = activeThumb?.hasPointerCapture(drag.pointer);
    if (holds) {
      return;
    }
  }
  drag.pointer = event.pointerId;
  drag.startY = event.clientY;
  drag.startX = event.clientX;
  drag.orientation = event.currentTarget.getAttribute("data-orientation");
  const viewport = parts().viewport;
  if (viewport) {
    drag.startTop = viewport.scrollTop;
    drag.startLeft = viewport.scrollLeft;
    disableSnap();
  }
  const thumb = thumbOf(drag.orientation);
  thumb?.setPointerCapture(event.pointerId);
}

function onRelease(event) {
  const isHolder = event.pointerId === drag.pointer;
  if (!isHolder) {
    return;
  }
  drag.pointer = null;
  const isVertical = drag.orientation === vertical;
  let axis = "x";
  if (isVertical) {
    axis = "y";
  }
  const key = scrollingKey(axis);
  update({ [key]: false });
  flush();
  const hasSaved = drag.savedSnap !== null;
  if (hasSaved) {
    const viewport = parts().viewport;
    if (viewport) {
      viewport.style.scrollSnapType = drag.savedSnap;
    }
    drag.savedSnap = null;
  }
  const thumb = thumbOf(drag.orientation);
  const holds = thumb?.hasPointerCapture(event.pointerId);
  if (holds) {
    thumb.releasePointerCapture(event.pointerId);
  }
}

// What a drag or a press on a track measures along its axis.
function trackOf(viewport, scrollbar, thumb, isVertical) {
  let axis = "x";
  if (isVertical) {
    axis = "y";
  }
  const padding = spacing(scrollbar, "padding", axis);
  const margin = spacing(thumb, "margin", axis);
  if (isVertical) {
    return {
      padding,
      margin,
      thumbSize: thumb.offsetHeight,
      trackSize: scrollbar.offsetHeight,
      contentSize: viewport.scrollHeight,
      viewportSize: viewport.clientHeight,
    };
  }
  return {
    padding,
    margin,
    thumbSize: thumb.offsetWidth,
    trackSize: scrollbar.offsetWidth,
    contentSize: viewport.scrollWidth,
    viewportSize: viewport.clientWidth,
  };
}

function onMove(event) {
  const isHolder = event.pointerId === drag.pointer;
  if (!isHolder) {
    return;
  }
  // A move without the primary button means the release went missing.
  const holdsPrimary = event.buttons % 2 !== 0;
  if (!holdsPrimary) {
    onRelease(event);
    return;
  }
  const viewport = parts().viewport;
  if (!viewport) {
    return;
  }
  const isVertical = drag.orientation === vertical;
  const thumb = thumbOf(drag.orientation);
  const scrollbar = scrollbarOf(drag.orientation);
  const hasTrack = thumb && scrollbar;
  if (!hasTrack) {
    return;
  }
  const track = trackOf(viewport, scrollbar, thumb, isVertical);
  const maxOffset = track.trackSize - track.thumbSize - track.padding - track.margin;
  let delta = event.clientX - drag.startX;
  let startScroll = drag.startLeft;
  if (isVertical) {
    delta = event.clientY - drag.startY;
    startScroll = drag.startTop;
  }
  let ratio = 0;
  if (maxOffset > 0) {
    ratio = delta / maxOffset;
  }
  const range = track.contentSize - track.viewportSize;
  const next = startScroll + ratio * range;
  if (isVertical) {
    viewport.scrollTop = next;
  } else {
    viewport.scrollLeft = next;
  }
  event.preventDefault();
  let axis = "x";
  if (isVertical) {
    axis = "y";
  }
  startScrolling(axis);
  flush();
}

// A press on a track jumps the viewport so the thumb centres under the
// pointer, then drags from there.
function onTrackPress(event) {
  if (event.button !== 0) {
    return;
  }
  const scrollbar = event.currentTarget;
  const orientation = scrollbar.getAttribute("data-orientation");
  const isVertical = orientation === vertical;
  const thumb = thumbOf(orientation);
  const isOnThumb = thumb?.contains(event.target);
  if (isOnThumb) {
    return;
  }
  const viewport = parts().viewport;
  if (!viewport) {
    return;
  }
  if (!thumb) {
    return;
  }
  const track = trackOf(viewport, scrollbar, thumb, isVertical);
  const rect = scrollbar.getBoundingClientRect();
  let pointer = event.clientX - rect.left;
  if (isVertical) {
    pointer = event.clientY - rect.top;
  }
  const press = pointer - track.thumbSize / 2 - track.padding + track.margin / 2;
  const maxOffset = track.trackSize - track.thumbSize - track.padding - track.margin;
  if (maxOffset <= 0) {
    return;
  }
  const ratio = press / maxOffset;
  const range = track.contentSize - track.viewportSize;
  disableSnap();
  if (isVertical) {
    viewport.scrollTop = ratio * range;
  } else {
    viewport.scrollLeft = ratio * range;
  }
  handleScroll(viewport.scrollLeft, viewport.scrollTop);
  flush();
  onPress(event);
}

// A wheel over a scrollbar scrolls the viewport along its axis, and leaves
// the page to scroll once the viewport reaches an edge.
function onScrollbarWheel(event) {
  const viewport = parts().viewport;
  const zooms = event.ctrlKey;
  const canScroll = viewport && !zooms;
  if (!canScroll) {
    return;
  }
  const scrollbar = event.currentTarget;
  const isVertical = scrollbar.getAttribute("data-orientation") === vertical;
  let delta = event.deltaX;
  let range = viewport.scrollWidth - viewport.clientWidth;
  let scroll = viewport.scrollLeft;
  if (isVertical) {
    delta = event.deltaY;
    range = viewport.scrollHeight - viewport.clientHeight;
    scroll = viewport.scrollTop;
  }
  if (delta === 0) {
    return;
  }
  const atStart = scroll <= 0 && delta < 0;
  const atEnd = scroll >= range && delta > 0;
  const atEdge = atStart || atEnd;
  if (atEdge) {
    return;
  }
  event.preventDefault();
  const next = Math.min(range, Math.max(0, scroll + delta));
  if (isVertical) {
    viewport.scrollTop = next;
  } else {
    viewport.scrollLeft = next;
  }
  handleScroll(viewport.scrollLeft, viewport.scrollTop);
  flush();
}

function preventFocus(event) {
  event.preventDefault();
}

// Follows the parts drawn now: each new one gets its listeners once.
function bind(found) {
  const { viewport, scrollbarX, scrollbarY, thumbX, thumbY } = found;
  const isNewViewport = viewport && !bound.has(viewport);
  if (isNewViewport) {
    bound.add(viewport);
    listen(viewport, "scroll", onViewportScroll);
    listen(viewport, "wheel", onUserInteraction);
    listen(viewport, "pointermove", onUserInteraction);
    listen(viewport, "pointerenter", onUserInteraction);
    listen(viewport, "keydown", onUserInteraction);
    observe(viewport);
  }
  for (const scrollbar of [scrollbarX, scrollbarY]) {
    const isNew = scrollbar && !bound.has(scrollbar);
    if (!isNew) {
      continue;
    }
    bound.add(scrollbar);
    listen(scrollbar, "pointerdown", onTrackPress);
    // Native scrollbars never take the focus when pressed.
    listen(scrollbar, "mousedown", preventFocus);
    listen(scrollbar, "pointerup", onRelease);
    listen(scrollbar, "pointercancel", onRelease);
    listen(scrollbar, "wheel", onScrollbarWheel, nonPassive);
  }
  for (const thumb of [thumbX, thumbY]) {
    const isNew = thumb && !bound.has(thumb);
    if (!isNew) {
      continue;
    }
    bound.add(thumb);
    listen(thumb, "pointerdown", onPress);
    listen(thumb, "pointermove", onMove);
    listen(thumb, "pointerup", onRelease);
    listen(thumb, "pointercancel", onRelease);
  }
}

// A first report with the sizes the mount measured changes nothing.
function hasSameSizes(viewport) {
  if (!lastMeasured) {
    return false;
  }
  const sameHeight = lastMeasured.clientHeight === viewport.clientHeight;
  const sameContentHeight = lastMeasured.contentHeight === viewport.scrollHeight;
  const sameWidth = lastMeasured.clientWidth === viewport.clientWidth;
  const sameContentWidth = lastMeasured.contentWidth === viewport.scrollWidth;
  const sameDown = sameHeight && sameContentHeight;
  const sameAcross = sameWidth && sameContentWidth;
  return sameDown && sameAcross;
}

const resizeObserver = new ResizeObserver(() => {
  const viewport = observedViewport;
  const isFirst = !hasReported;
  hasReported = true;
  const changesNothing = isFirst && hasSameSizes(viewport);
  if (changesNothing) {
    return;
  }
  compute();
});

function observe(viewport) {
  resizeObserver.disconnect();
  observedViewport = viewport;
  hasReported = false;
  resizeObserver.observe(viewport);
}

// Measures again once the animations in the viewport settle, since a
// transform can move the content without a resize.
function waitForAnimations() {
  const viewport = parts().viewport;
  if (!viewport) {
    return;
  }
  const animations = viewport.getAnimations({ subtree: true }).filter((animation) => {
    const timing = animation.effect?.getTiming();
    const runsForever = timing?.duration === Infinity;
    const repeatsForever = timing?.iterations === Infinity;
    return !runsForever && !repeatsForever;
  });
  if (animations.length === 0) {
    return;
  }
  const finished = animations.map((animation) => animation.finished);
  Promise.allSettled(finished)
    .then(compute)
    .catch(() => {});
}

// The overflow properties do not inherit, once a page, except in WebKit,
// where `inherit` then fails.
function registerOverflowVars() {
  const isRegistered = globalThis.ndekouiScrollAreaVars === true;
  const canRegister = typeof CSS !== "undefined" && "registerProperty" in CSS;
  const isWebKit = typeof CSS !== "undefined" && CSS.supports?.("-webkit-backdrop-filter:none");
  const skips = isRegistered || isWebKit || !canRegister;
  if (skips) {
    return;
  }
  globalThis.ndekouiScrollAreaVars = true;
  for (const name of overflowVars) {
    try {
      CSS.registerProperty({ name, syntax: "<length>", inherits: false, initialValue: "0px" });
    } catch {
      // Registered already.
    }
  }
}

function close() {
  isOpen = false;
  resizeObserver.disconnect();
  for (const timer of Object.values(timers)) {
    clearTimeout(timer);
  }
  for (const entry of listeners) {
    entry.element.removeEventListener(entry.type, entry.listener, entry.options);
  }
}

listen(root, "pointerenter", onRootPointer);
listen(root, "pointermove", onRootPointer);
listen(root, "pointerdown", trackModality);
listen(root, "pointerleave", onRootLeave);
registerOverflowVars();
const firstViewport = parts().viewport;
// `pointerenter` does not fire for a pointer already over the viewport.
const isHovered = firstViewport?.matches(":hover");
if (isHovered) {
  update({ hovering: true });
}
queueMicrotask(compute);
timers.animations = setTimeout(waitForAnimations, 0);

while (isOpen) {
  const message = await dioxus.recv();
  const kind = message?.kind;
  if (kind === "close") {
    close();
    break;
  }
  if (kind === "thresholds") {
    thresholds = thresholdsOf(message.values);
  }
  queueMicrotask(compute);
}
