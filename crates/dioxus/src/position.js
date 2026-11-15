// Anchored positioning for one positioner, as Base UI 1.9.0's positioner
// places it with floating-ui 1.8.0. The script reads the page as
// floating-ui's DOM platform does and watches what can move the
// positioner, as its `autoUpdate` does, since Dioxus desktop and mobile
// run Rust outside the webview. Rust runs the placement with
// ndekoui-core: the script sends it what it measures, sets the variables
// it asks for and measures again.
//
// Ported from floating-ui 1.8.0 (`@floating-ui/dom` and the DOM helpers of
// `@floating-ui/utils` 0.2.12), MIT License, Copyright (c) 2021-present
// Floating UI contributors. THIRD_PARTY_NOTICES.md holds the full notice.
const mark = "__MARK__";
// floating-ui leaves a scrollbar gutter out of the viewport up to this
// width.
const scrollbarMax = 25;
// How long floating-ui waits before it watches an anchor out of view
// again, and the threshold it watches it with.
const hiddenRetry = 1000;
const hiddenThreshold = 1e-7;
const clippingOverflow = /auto|scroll|overlay|hidden|clip/;
const willChangeWords = /transform|translate|scale|rotate|perspective|filter/;
const containWords = /paint|layout|strict|content/;
const lastTraversableNames = new Set(["html", "body", "#document"]);
const tableNames = new Set(["table", "td", "th"]);
const isWebKit = typeof CSS !== "undefined" && CSS.supports("-webkit-backdrop-filter", "none");
let anchorMark = null;
let hasArrow = false;
let stopWatching = null;
let isPlacing = false;
let isStale = false;
let isOpen = true;

function styleOf(element) {
  return getComputedStyle(element);
}

// floating-ui's getNodeName: the lower-case tag.
function nodeNameOf(node) {
  const isNode = node instanceof Node;
  if (!isNode) {
    return "#document";
  }
  const name = node.nodeName || "";
  return name.toLowerCase();
}

function isLastTraversable(node) {
  const name = nodeNameOf(node);
  return lastTraversableNames.has(name);
}

function isNotNone(value) {
  const isEmpty = !value;
  const isNone = value === "none";
  return !isEmpty && !isNone;
}

function isStatic(element) {
  return styleOf(element).position === "static";
}

// floating-ui's isOverflowElement.
function isOverflowElement(element) {
  const { overflow, overflowX, overflowY, display } = styleOf(element);
  const overflows = overflow + overflowY + overflowX;
  const clips = clippingOverflow.test(overflows);
  const isInline = display === "inline";
  const isContents = display === "contents";
  return clips && !isInline && !isContents;
}

// floating-ui's isContainingBlock: a transform, a filter, a will-change or
// a containment makes the element hold its positioned descendants.
function isContainingBlock(element) {
  const css = styleOf(element);
  const transforms = [css.transform, css.translate, css.scale, css.rotate, css.perspective];
  const transformed = transforms.some(isNotNone);
  const filtered = [css.backdropFilter, css.filter].some(isNotNone);
  const filtersCount = filtered && !isWebKit;
  const changes = willChangeWords.test(css.willChange || "");
  const contains = containWords.test(css.contain || "");
  return transformed || filtersCount || changes || contains;
}

// floating-ui's isTopLayer.
function isTopLayer(element) {
  try {
    if (element.matches(":popover-open")) {
      return true;
    }
  } catch (_error) {
    // A browser without popovers.
  }
  try {
    return element.matches(":modal");
  } catch (_error) {
    return false;
  }
}

// floating-ui's getParentNode.
function parentNodeOf(node) {
  const isHtml = nodeNameOf(node) === "html";
  if (isHtml) {
    return node;
  }
  let result = node.assignedSlot || node.parentNode;
  const isShadowRoot = node instanceof ShadowRoot;
  if (!result && isShadowRoot) {
    result = node.host;
  }
  if (!result) {
    result = document.documentElement;
  }
  if (result instanceof ShadowRoot) {
    return result.host;
  }
  return result;
}

// floating-ui's getContainingBlock.
function containingBlockOf(element) {
  let current = parentNodeOf(element);
  while (current instanceof HTMLElement && !isLastTraversable(current)) {
    if (isContainingBlock(current)) {
      return current;
    }
    if (isTopLayer(current)) {
      return null;
    }
    current = parentNodeOf(current);
  }
  return null;
}

// floating-ui's getTrueOffsetParent.
function trueOffsetParentOf(element) {
  const isHtml = element instanceof HTMLElement;
  if (!isHtml) {
    return null;
  }
  const isFixed = styleOf(element).position === "fixed";
  if (isFixed) {
    return null;
  }
  const raw = element.offsetParent;
  const isRoot = raw === document.documentElement;
  if (isRoot) {
    return document.body;
  }
  return raw;
}

// A table cell or table without a position, which an offset parent skips.
function isStaticTable(element) {
  const name = nodeNameOf(element);
  const isTable = tableNames.has(name);
  return isTable && isStatic(element);
}

// floating-ui's getOffsetParent, for an HTML element: the window or an
// element.
function offsetParentOf(element) {
  if (isTopLayer(element)) {
    return window;
  }
  let parent = trueOffsetParentOf(element);
  while (parent && isStaticTable(parent)) {
    parent = trueOffsetParentOf(parent);
  }
  if (parent) {
    const isLast = isLastTraversable(parent);
    const isStaticParent = isStatic(parent);
    const isContaining = isContainingBlock(parent);
    const isWindow = isLast && isStaticParent && !isContaining;
    if (isWindow) {
      return window;
    }
    return parent;
  }
  return containingBlockOf(element) || window;
}

// floating-ui's getCssDimensions: the computed size, or the offset size
// when the two disagree, as with a transformed element.
function cssDimensionsOf(element) {
  const css = styleOf(element);
  let width = parseFloat(css.width) || 0;
  let height = parseFloat(css.height) || 0;
  const hasOffset = element instanceof HTMLElement;
  if (!hasOffset) {
    return { width, height, fallsBack: false };
  }
  const widthDiffers = Math.round(width) !== element.offsetWidth;
  const heightDiffers = Math.round(height) !== element.offsetHeight;
  const fallsBack = widthDiffers || heightDiffers;
  if (fallsBack) {
    width = element.offsetWidth;
    height = element.offsetHeight;
  }
  return { width, height, fallsBack };
}

// floating-ui's getDimensions.
function dimensionsOf(element) {
  const { width, height } = cssDimensionsOf(element);
  return { width, height };
}

// A scale of 0, NaN or infinity counts as none.
function settledScale(scale) {
  const isUnusable = !scale || !Number.isFinite(scale);
  if (isUnusable) {
    return 1;
  }
  return scale;
}

// floating-ui's getScale: how much a transform scales the element.
function scaleOf(element) {
  const isHtml = element instanceof HTMLElement;
  if (!isHtml) {
    return { x: 1, y: 1 };
  }
  const rect = element.getBoundingClientRect();
  const { width, height, fallsBack } = cssDimensionsOf(element);
  let drawnWidth = rect.width;
  let drawnHeight = rect.height;
  if (fallsBack) {
    drawnWidth = Math.round(drawnWidth);
    drawnHeight = Math.round(drawnHeight);
  }
  const x = settledScale(drawnWidth / width);
  const y = settledScale(drawnHeight / height);
  return { x, y };
}

// floating-ui's getBoundingClientRect with the scale of `scaled` taken
// out, for an element of the top window.
function clientRectOf(element, scaled) {
  const rect = element.getBoundingClientRect();
  let scale = { x: 1, y: 1 };
  if (scaled) {
    scale = scaleOf(scaled);
  }
  return {
    x: rect.left / scale.x,
    y: rect.top / scale.y,
    width: rect.width / scale.x,
    height: rect.height / scale.y,
  };
}

// floating-ui's getNodeScroll.
function scrollOf(target) {
  if (target === window) {
    return { left: window.scrollX, top: window.scrollY };
  }
  return { left: target.scrollLeft, top: target.scrollTop };
}

// floating-ui's getWindowScrollBarX: where the page starts across, which a
// scrollbar on the left moves.
function windowScrollBarX(htmlLeft) {
  const html = document.documentElement;
  let left = htmlLeft;
  if (left === undefined) {
    left = html.getBoundingClientRect().left;
  }
  return left + html.scrollLeft;
}

// floating-ui's getHTMLOffset.
function htmlOffsetOf(scroll) {
  const htmlRect = document.documentElement.getBoundingClientRect();
  const bar = windowScrollBarX(htmlRect.left);
  const x = htmlRect.left + scroll.left - bar;
  const y = htmlRect.top + scroll.top;
  return { x, y };
}

// Whether the offset parent's scroll counts: the body's only when the root
// scrolls on its own.
function countsScroll(parent) {
  const isBody = nodeNameOf(parent) === "body";
  const rootScrolls = isOverflowElement(document.documentElement);
  return !isBody || rootScrolls;
}

// floating-ui's getRectRelativeToOffsetParent, for an absolute positioner.
function rectRelativeTo(element, parent) {
  const parentIsElement = parent !== window;
  let scaled = null;
  if (parentIsElement) {
    scaled = parent;
  }
  const rect = clientRectOf(element, scaled);
  let scroll = { left: 0, top: 0 };
  if (countsScroll(parent)) {
    scroll = scrollOf(parent);
  }
  const offsets = { x: 0, y: 0 };
  let htmlOffset = { x: 0, y: 0 };
  if (parentIsElement) {
    const parentRect = clientRectOf(parent, parent);
    offsets.x = parentRect.x + parent.clientLeft;
    offsets.y = parentRect.y + parent.clientTop;
  } else {
    offsets.x = windowScrollBarX();
    htmlOffset = htmlOffsetOf(scroll);
  }
  const x = rect.x + scroll.left - offsets.x - htmlOffset.x;
  const y = rect.y + scroll.top - offsets.y - htmlOffset.y;
  return { x, y, width: rect.width, height: rect.height };
}

// floating-ui's convertOffsetParentRelativeRectToViewportRelativeRect as a
// frame, for an absolute positioner.
function frameOf(parent) {
  const isRoot = parent === document.documentElement;
  if (isRoot) {
    return { originX: 0, originY: 0, scaleX: 1, scaleY: 1 };
  }
  let scroll = { left: 0, top: 0 };
  if (countsScroll(parent)) {
    scroll = scrollOf(parent);
  }
  let scale = { x: 1, y: 1 };
  const offsets = { x: 0, y: 0 };
  let htmlOffset = { x: 0, y: 0 };
  if (parent === window) {
    htmlOffset = htmlOffsetOf(scroll);
  } else {
    const rect = parent.getBoundingClientRect();
    scale = scaleOf(parent);
    offsets.x = rect.x + parent.clientLeft;
    offsets.y = rect.y + parent.clientTop;
  }
  const originX = -scroll.left * scale.x + offsets.x + htmlOffset.x;
  const originY = -scroll.top * scale.y + offsets.y + htmlOffset.y;
  return { originX, originY, scaleX: scale.x, scaleY: scale.y };
}

// floating-ui's getNearestOverflowAncestor.
function nearestOverflowAncestorOf(node) {
  const parent = parentNodeOf(node);
  if (isLastTraversable(parent)) {
    return document.body;
  }
  const isHtml = parent instanceof HTMLElement;
  if (isHtml && isOverflowElement(parent)) {
    return parent;
  }
  return nearestOverflowAncestorOf(parent);
}

// floating-ui's getOverflowAncestors, in the top window: the scrolling
// elements around `node`, then the window and its visual viewport.
function overflowAncestorsOf(node) {
  const list = [];
  let current = node;
  while (true) {
    const scrollable = nearestOverflowAncestorOf(current);
    const isBody = scrollable === document.body;
    if (!isBody) {
      list.push(scrollable);
      current = scrollable;
      continue;
    }
    list.push(window);
    if (window.visualViewport) {
      list.push(window.visualViewport);
    }
    if (isOverflowElement(scrollable)) {
      list.push(scrollable);
    }
    return list;
  }
}

// floating-ui's getClippingElementAncestors.
function clippingAncestorsOf(element) {
  const ancestors = overflowAncestorsOf(element);
  let result = ancestors.filter((found) => found instanceof Element && nodeNameOf(found) !== "body");
  let lastKept = null;
  const isFixed = styleOf(element).position === "fixed";
  let current = element;
  if (isFixed) {
    current = parentNodeOf(element);
  }
  while (current instanceof Element && !isLastTraversable(current)) {
    const css = styleOf(current);
    const isContaining = isContainingBlock(current);
    let lastPosition = "";
    if (lastKept) {
      lastPosition = lastKept.position;
    } else if (isFixed) {
      lastPosition = "fixed";
    }
    const followsFixed = lastPosition === "fixed";
    const escapesStatic = lastPosition === "absolute" && css.position === "static";
    const drops = !isContaining && (followsFixed || escapesStatic);
    if (drops) {
      const dropped = current;
      result = result.filter((found) => found !== dropped);
    } else {
      lastKept = css;
    }
    current = parentNodeOf(current);
  }
  return result;
}

// floating-ui's getInnerBoundingClientRect.
function innerRectOf(element) {
  const rect = clientRectOf(element, element);
  const top = rect.y + element.clientTop;
  const left = rect.x + element.clientLeft;
  const scale = scaleOf(element);
  return {
    x: left * scale.x,
    y: top * scale.y,
    width: element.clientWidth * scale.x,
    height: element.clientHeight * scale.y,
  };
}

// The width a stable scrollbar gutter takes from the root.
function scrollbarGutter() {
  const html = document.documentElement;
  const body = document.body;
  const bodyStyle = styleOf(body);
  let marginInline = 0;
  if (document.compatMode === "CSS1Compat") {
    const margins = parseFloat(bodyStyle.marginLeft) + parseFloat(bodyStyle.marginRight);
    marginInline = margins || 0;
  }
  const reserved = Math.abs(html.clientWidth - body.clientWidth - marginInline);
  const hasBothEdges = styleOf(html).scrollbarGutter === "stable both-edges";
  if (hasBothEdges) {
    return reserved / 2;
  }
  return reserved;
}

// floating-ui's getViewportRect, for an absolute positioner.
function viewportRect() {
  const html = document.documentElement;
  const viewport = window.visualViewport;
  let width = html.clientWidth;
  let height = html.clientHeight;
  let x = 0;
  let y = 0;
  if (viewport) {
    width = viewport.width;
    height = viewport.height;
    if (!isWebKit) {
      x = viewport.offsetLeft;
      y = viewport.offsetTop;
    }
  }
  const hasNoLeftBar = windowScrollBarX() <= 0;
  if (hasNoLeftBar) {
    const gutter = scrollbarGutter();
    if (gutter <= scrollbarMax) {
      width -= gutter;
    }
  }
  return { x, y, width, height };
}

// floating-ui's getClippingRect with the clipping ancestors and the
// viewport: the room `element` shows in.
function clippingRectOf(element) {
  let ancestors = [];
  if (!isTopLayer(element)) {
    ancestors = clippingAncestorsOf(element);
  }
  const rects = ancestors.map(innerRectOf);
  rects.push(viewportRect());
  const first = rects[0];
  let top = first.y;
  let right = first.x + first.width;
  let bottom = first.y + first.height;
  let left = first.x;
  for (const rect of rects.slice(1)) {
    top = Math.max(rect.y, top);
    right = Math.min(rect.x + rect.width, right);
    bottom = Math.min(rect.y + rect.height, bottom);
    left = Math.max(rect.x, left);
  }
  return { x: left, y: top, width: right - left, height: bottom - top };
}

// The size Base UI's adaptive origin counts from.
function containerOf(parent) {
  if (parent === window) {
    const html = document.documentElement;
    return { width: html.clientWidth, height: html.clientHeight };
  }
  return dimensionsOf(parent);
}

function hasTransition(element) {
  const duration = styleOf(element).transitionDuration;
  const isNone = duration === "0s";
  const isEmpty = duration === "";
  return !isNone && !isEmpty;
}

function arrowMeasuresOf(arrow) {
  const rect = arrow.getBoundingClientRect();
  return {
    size: dimensionsOf(arrow),
    client: { width: arrow.clientWidth, height: arrow.clientHeight },
    drawn: { width: rect.width, height: rect.height },
  };
}

// Everything a placement reads from the page.
function measure(anchor, positioner, arrow) {
  const parent = offsetParentOf(positioner);
  let arrowMeasures = null;
  if (arrow) {
    arrowMeasures = arrowMeasuresOf(arrow);
  }
  return {
    anchor: rectRelativeTo(anchor, parent),
    positioner: dimensionsOf(positioner),
    positionerClient: { width: positioner.clientWidth, height: positioner.clientHeight },
    arrow: arrowMeasures,
    frame: frameOf(parent),
    boundary: clippingRectOf(positioner),
    anchorBoundary: clippingRectOf(anchor),
    container: containerOf(parent),
    hasTransition: hasTransition(positioner),
    rtl: styleOf(positioner).direction === "rtl",
    devicePixelRatio: window.devicePixelRatio,
  };
}

function rectsAreEqual(a, b) {
  const sameX = a.x === b.x;
  const sameY = a.y === b.y;
  const sameWidth = a.width === b.width;
  const sameHeight = a.height === b.height;
  return sameX && sameY && sameWidth && sameHeight;
}

// floating-ui's observeMove: an intersection observer whose root margin
// hugs the anchor, so any move of the anchor changes how much of it shows.
function observeMove(element, onMove) {
  let observer = null;
  let timeout;
  const root = document.documentElement;
  function cleanup() {
    clearTimeout(timeout);
    if (observer) {
      observer.disconnect();
    }
    observer = null;
  }
  function refresh(skip = false, threshold = 1) {
    cleanup();
    const rectForRootMargin = element.getBoundingClientRect();
    const { left, top, width, height } = rectForRootMargin;
    if (!skip) {
      onMove();
    }
    const hasSize = width && height;
    if (!hasSize) {
      return;
    }
    const insetTop = Math.floor(top);
    const insetRight = Math.floor(root.clientWidth - (left + width));
    const insetBottom = Math.floor(root.clientHeight - (top + height));
    const insetLeft = Math.floor(left);
    const rootMargin = `${-insetTop}px ${-insetRight}px ${-insetBottom}px ${-insetLeft}px`;
    const clamped = Math.max(0, Math.min(1, threshold));
    const options = { rootMargin, threshold: clamped || 1 };
    let isFirstUpdate = true;
    function handleObserve(entries) {
      const ratio = entries[0].intersectionRatio;
      const now = element.getBoundingClientRect();
      if (!rectsAreEqual(rectForRootMargin, now)) {
        refresh();
        return;
      }
      if (ratio !== threshold) {
        if (!isFirstUpdate) {
          refresh();
          return;
        }
        if (!ratio) {
          timeout = setTimeout(() => refresh(false, hiddenThreshold), hiddenRetry);
        } else {
          refresh(false, ratio);
        }
      }
      isFirstUpdate = false;
    }
    try {
      observer = new IntersectionObserver(handleObserve, { ...options, root: root.ownerDocument });
    } catch (_error) {
      observer = new IntersectionObserver(handleObserve, options);
    }
    observer.observe(element);
  }
  const handleResize = () => refresh(true);
  window.addEventListener("resize", handleResize);
  refresh(true);
  return () => {
    window.removeEventListener("resize", handleResize);
    cleanup();
  };
}

// floating-ui's autoUpdate with Base UI's options: places the positioner
// again when a scrolling ancestor scrolls or resizes, when the anchor or
// the positioner changes size, and when the anchor moves.
function autoUpdate(anchor, positioner, onChange) {
  const ancestors = [...overflowAncestorsOf(anchor), ...overflowAncestorsOf(positioner)];
  for (const ancestor of ancestors) {
    ancestor.addEventListener("scroll", onChange);
    ancestor.addEventListener("resize", onChange);
  }
  const stopMoveWatch = observeMove(anchor, onChange);
  let reobserveFrame = -1;
  let resizeObserver = new ResizeObserver(([firstEntry]) => {
    const isAnchor = firstEntry && firstEntry.target === anchor;
    if (isAnchor && resizeObserver) {
      // The positioner's own change of size waits a frame, so a placement
      // that resizes it does not count again.
      resizeObserver.unobserve(positioner);
      cancelAnimationFrame(reobserveFrame);
      reobserveFrame = requestAnimationFrame(() => resizeObserver?.observe(positioner));
    }
    onChange();
  });
  resizeObserver.observe(anchor);
  resizeObserver.observe(positioner);
  onChange();
  return () => {
    for (const ancestor of ancestors) {
      ancestor.removeEventListener("scroll", onChange);
      ancestor.removeEventListener("resize", onChange);
    }
    stopMoveWatch();
    cancelAnimationFrame(reobserveFrame);
    resizeObserver.disconnect();
    resizeObserver = null;
  };
}

function elementsOf() {
  const positioner = document.querySelector(`[data-ndekoui-positioner="${mark}"]`);
  let anchor = null;
  if (anchorMark !== null) {
    anchor = document.querySelector(`[data-ndekoui-anchor~="${anchorMark}"]`);
  }
  let arrow = null;
  if (hasArrow) {
    arrow = document.querySelector(`[data-ndekoui-arrow="${mark}"]`);
  }
  return { positioner, anchor, arrow };
}

// Starts a placement, or marks the one Rust runs as stale.
function update() {
  if (isPlacing) {
    isStale = true;
    return;
  }
  const { positioner, anchor, arrow } = elementsOf();
  const isReady = positioner && anchor;
  if (!isReady) {
    return;
  }
  isPlacing = true;
  const measures = measure(anchor, positioner, arrow);
  dioxus.send({ kind: "start", measures });
}

// Sets the variables the positioner does not carry yet, and measures
// again when one changed.
function setVars(vars) {
  const { positioner, anchor, arrow } = elementsOf();
  const isReady = positioner && anchor;
  if (!isReady) {
    dioxus.send({ kind: "resume", measures: null });
    return;
  }
  let hasChanged = false;
  for (const [name, value] of vars) {
    const current = positioner.style.getPropertyValue(name);
    if (current === value) {
      continue;
    }
    positioner.style.setProperty(name, value);
    hasChanged = true;
  }
  let measures = null;
  if (hasChanged) {
    measures = measure(anchor, positioner, arrow);
  }
  dioxus.send({ kind: "resume", measures });
}

function finish() {
  isPlacing = false;
  if (isStale) {
    isStale = false;
    update();
  }
}

function stop() {
  if (stopWatching) {
    stopWatching();
  }
  stopWatching = null;
}

function watch(message) {
  anchorMark = message.anchor;
  hasArrow = message.arrow;
  stop();
  const { positioner, anchor } = elementsOf();
  const isReady = positioner && anchor;
  if (!isReady) {
    return;
  }
  stopWatching = autoUpdate(anchor, positioner, update);
}

while (isOpen) {
  const message = await dioxus.recv();
  switch (message.kind) {
    case "watch":
      watch(message);
      break;
    case "update":
      update();
      break;
    case "vars":
      setVars(message.vars);
      break;
    case "done":
      finish();
      break;
    case "close":
      isOpen = false;
      stop();
      break;
  }
}
