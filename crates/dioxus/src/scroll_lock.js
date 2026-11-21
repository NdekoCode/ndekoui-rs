// Base UI 1.9.0's ScrollLocker, run on the page for Rust, which counts the
// popups that hold the lock with ndekoui-core. The script locks the page as
// it starts and frees it when it receives anything. With scrollbars that
// float over the page, it hides the overflow of the element that scrolls
// the page. With scrollbars that take room, it keeps their gutter, so the
// page does not shift. A page whose scroll another script already locked
// is left alone until that lock goes.
const html = document.documentElement;
const body = document.body;
const lockedAttribute = "data-base-ui-scroll-locked";
const htmlProperties = ["scrollbar-gutter", "overflow-y", "overflow-x"];
const bodyProperties = ["position", "height", "width", "box-sizing", "overflow-y", "overflow-x", "scroll-behavior"];
let restore = null;

function computed(element, property) {
  const style = getComputedStyle(element);
  return style.getPropertyValue(property);
}

function inline(element, property) {
  return element.style.getPropertyValue(property);
}

function pixels(element, property) {
  const value = computed(element, property);
  const number = parseFloat(value);
  if (Number.isNaN(number)) {
    return 0;
  }
  return number;
}

function save(element, properties) {
  const saved = properties.map((property) => [property, inline(element, property)]);
  return () => {
    for (const [property, value] of saved) {
      element.style.setProperty(property, value);
    }
  };
}

function isLockedOverflow(overflow) {
  const isHidden = overflow.includes("hidden");
  const isClip = overflow.includes("clip");
  return isHidden || isClip;
}

function isOverflowElement(element) {
  const overflow = computed(element, "overflow");
  const overflowY = computed(element, "overflow-y");
  const overflowX = computed(element, "overflow-x");
  const display = computed(element, "display");
  const values = overflow + overflowY + overflowX;
  const overflows = /auto|scroll|overlay|hidden|clip/.test(values);
  const showsOverflow = display !== "inline" && display !== "contents";
  return overflows && showsOverflow;
}

// The element that scrolls the page: <html> when it sets an overflow,
// <body> otherwise.
function viewportScroller() {
  const htmlOverflows = isOverflowElement(html);
  if (htmlOverflows) {
    return html;
  }
  return body;
}

function isPageLocked() {
  const scroller = viewportScroller();
  const overflow = computed(scroller, "overflow-y");
  return isLockedOverflow(overflow);
}

function isIos() {
  const platform = navigator.platform;
  const isMobileDevice = platform.startsWith("iP");
  const isMac = platform === "MacIntel";
  const hasTouch = navigator.maxTouchPoints > 1;
  const isIpadAsMac = isMac && hasTouch;
  return isMobileDevice || isIpadAsMac;
}

function hasInsetScrollbars() {
  const room = window.innerWidth - html.clientWidth;
  return room > 0;
}

function hasConstantScroll(property) {
  const htmlScrolls = computed(html, property) === "scroll";
  const bodyScrolls = computed(body, property) === "scroll";
  return htmlScrolls || bodyScrolls;
}

// The `scrollbar-gutter` the lock gives <html>, as ndekoui-core's
// `locked_gutter` writes it.
function lockedGutter(pageGutter) {
  const keepsBothEdges = pageGutter.includes("both-edges");
  if (keepsBothEdges) {
    return "stable both-edges";
  }
  return "stable";
}

// The length the lock gives the body along one axis, as ndekoui-core's
// `locked_length` writes it.
function lockedLength(full, margins, scrollbar) {
  const taken = margins + scrollbar;
  if (taken === 0) {
    return full;
  }
  return `calc(${full} - ${taken}px)`;
}

// Whether `scrollbar-gutter: stable` keeps the page's width when its
// overflow goes from `scroll` to `hidden`.
function supportsStableGutter(scroller) {
  const supported = CSS.supports("scrollbar-gutter", "stable");
  if (!supported) {
    return false;
  }
  const scrollerOverflow = inline(scroller, "overflow-y");
  const htmlGutter = inline(html, "scrollbar-gutter");
  html.style.setProperty("scrollbar-gutter", "stable");
  scroller.style.setProperty("overflow-y", "scroll");
  const before = scroller.offsetWidth;
  scroller.style.setProperty("overflow-y", "hidden");
  const after = scroller.offsetWidth;
  scroller.style.setProperty("overflow-y", scrollerOverflow);
  html.style.setProperty("scrollbar-gutter", htmlGutter);
  return before === after;
}

// Keeps the scrollbar's gutter and sizes the body to the viewport, as Base
// UI's preventScrollInsetScrollbars does. It answers what puts the page
// back.
function lockInsetScroll() {
  const pageGutter = computed(html, "scrollbar-gutter");
  const gutter = lockedGutter(pageGutter);
  const scrollTop = html.scrollTop;
  const scrollLeft = html.scrollLeft;
  const putBackHtml = save(html, htmlProperties);
  const htmlScrollBehavior = inline(html, "scroll-behavior");
  const putBackBody = save(body, bodyProperties);
  const isScrollableY = html.scrollHeight > html.clientHeight;
  const isScrollableX = html.scrollWidth > html.clientWidth;
  const scrollsY = hasConstantScroll("overflow-y");
  const scrollsX = hasConstantScroll("overflow-x");
  const scrollbarWidth = Math.max(0, window.innerWidth - body.clientWidth);
  const scrollbarHeight = Math.max(0, window.innerHeight - body.clientHeight);
  const marginY = pixels(body, "margin-top") + pixels(body, "margin-bottom");
  const marginX = pixels(body, "margin-left") + pixels(body, "margin-right");
  const scroller = viewportScroller();
  const gutterOnly = supportsStableGutter(scroller);
  // Writes only from here: the reads above stay free of layout changes.
  if (gutterOnly) {
    html.style.setProperty("scrollbar-gutter", gutter);
    scroller.style.setProperty("overflow-y", "hidden");
    scroller.style.setProperty("overflow-x", "hidden");
    return () => {
      putBackHtml();
      putBackBody();
    };
  }
  html.style.setProperty("scrollbar-gutter", gutter);
  html.style.setProperty("overflow-y", "hidden");
  html.style.setProperty("overflow-x", "hidden");
  const keepsScrollY = isScrollableY || scrollsY;
  if (keepsScrollY) {
    html.style.setProperty("overflow-y", "scroll");
  }
  const keepsScrollX = isScrollableX || scrollsX;
  if (keepsScrollX) {
    html.style.setProperty("overflow-x", "scroll");
  }
  const height = lockedLength("100dvh", marginY, scrollbarHeight);
  const width = lockedLength("100vw", marginX, scrollbarWidth);
  body.style.setProperty("position", "relative");
  body.style.setProperty("height", height);
  body.style.setProperty("width", width);
  body.style.setProperty("box-sizing", "border-box");
  body.style.setProperty("overflow-y", "hidden");
  body.style.setProperty("overflow-x", "hidden");
  body.style.setProperty("scroll-behavior", "unset");
  body.scrollTop = scrollTop;
  body.scrollLeft = scrollLeft;
  html.setAttribute(lockedAttribute, "");
  html.style.setProperty("scroll-behavior", "unset");
  return () => {
    putBackHtml();
    putBackBody();
    html.scrollTop = scrollTop;
    html.scrollLeft = scrollLeft;
    html.removeAttribute(lockedAttribute);
    html.style.setProperty("scroll-behavior", htmlScrollBehavior);
  };
}

function visualViewportScale() {
  const viewport = window.visualViewport;
  if (!viewport) {
    return 1;
  }
  return viewport.scale;
}

function lockInset() {
  const isWebKit = CSS.supports("-webkit-backdrop-filter", "none");
  const scale = visualViewportScale();
  const isZoomed = scale !== 1;
  const skips = isWebKit && isZoomed;
  if (skips) {
    return () => {};
  }
  let putBack = lockInsetScroll();
  let frame = null;
  const relock = () => {
    putBack();
    if (frame !== null) {
      cancelAnimationFrame(frame);
    }
    frame = requestAnimationFrame(() => {
      frame = null;
      putBack = lockInsetScroll();
    });
  };
  window.addEventListener("resize", relock);
  return () => {
    window.removeEventListener("resize", relock);
    if (frame !== null) {
      cancelAnimationFrame(frame);
    }
    putBack();
  };
}

// Waits until another lock lets the page go, then locks it.
function waitForOtherLock() {
  const observer = new MutationObserver(() => {
    const stillLocked = isPageLocked();
    if (stillLocked) {
      return;
    }
    observer.disconnect();
    restore = takeLock();
  });
  observer.observe(html, { attributes: true });
  observer.observe(body, { attributes: true });
  return () => observer.disconnect();
}

// Locks the page, as Base UI's ScrollLocker.lock chooses how, and answers
// what puts it back.
function takeLock() {
  const htmlOverflow = computed(html, "overflow-y");
  const siteLocksHtml = isLockedOverflow(htmlOverflow);
  if (siteLocksHtml) {
    return () => {};
  }
  const isLocked = isPageLocked();
  if (isLocked) {
    return waitForOtherLock();
  }
  const onIos = isIos();
  const scrollbarsTakeRoom = hasInsetScrollbars();
  const hasOverlayScrollbars = onIos || !scrollbarsTakeRoom;
  if (hasOverlayScrollbars) {
    const scroller = viewportScroller();
    const putBack = save(scroller, ["overflow-y", "overflow-x"]);
    scroller.style.setProperty("overflow-y", "hidden");
    scroller.style.setProperty("overflow-x", "hidden");
    return putBack;
  }
  return lockInset();
}

restore = takeLock();
await dioxus.recv();
restore();
