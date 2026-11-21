// A list that keeps its newest content in view, as use-stick-to-bottom
// 1.1.6 holds ndekoui's chat container to its bottom. The script follows
// the list in the page, since Dioxus desktop and mobile run Rust outside the
// webview: it reads the element that scrolls, its scroll and wheel events
// and its content's height, plays each scroll to the bottom one animation
// frame at a time, and sends Rust what the list shows. It repeats
// `stick_to_bottom.rs` of ndekoui-core, which ports `dist/useStickToBottom.js`
// of use-stick-to-bottom 1.1.6 (MIT License, Copyright (c) 2024 - present
// StackBlitz).
const mark = "__MARK__";
const scroll = document.querySelector(`[data-ndekoui-stick="${mark}"]`);
const content = document.querySelector(`[data-ndekoui-stick-content="${mark}"]`);
if (!scroll || !content) {
  return;
}
// How far above its bottom, in pixels, the list still counts as at it.
const nearBottomOffset = 70;
// How long a spring that follows the growing content keeps following it.
const retainDuration = 350;
// The spring takes one step of its speed per frame at 60 frames a second.
const frameDuration = 1000 / 60;
// How long after a scroll event the list settles it.
const settleDelay = 1;
const instant = "instant";
const scrollingOverflows = new Set(["scroll", "auto"]);
const passive = { passive: true };

// Whether a mouse button is down on the page, followed once for the page.
if (!globalThis.ndekouiMouse) {
  const followed = { isDown: false };
  globalThis.ndekouiMouse = followed;
  document.addEventListener("mousedown", () => {
    followed.isDown = true;
  });
  document.addEventListener("mouseup", () => {
    followed.isDown = false;
  });
  document.addEventListener("click", () => {
    followed.isDown = false;
  });
}
const mouse = globalThis.ndekouiMouse;

// One value per spring, so two scrolls with the same spring are the same
// scroll, as use-stick-to-bottom's mergeAnimations caches them.
const springs = new Map();
let options = null;
let isOpen = true;
let previousHeight;
let lastShown = "";
const shown = { isAtBottom: true, isNearBottom: false, escapedFromLock: false };
const state = {
  isAtBottom: true,
  escapedFromLock: false,
  resizeDifference: 0,
  accumulated: 0,
  velocity: 0,
  lastScrollTop: undefined,
  ignoreScrollToTop: undefined,
  animation: undefined,
  lastTick: undefined,
};

// The behaviour Rust sent: "instant", or the one value of its spring.
function behaviourOf(sent) {
  if (sent === instant) {
    return instant;
  }
  const key = JSON.stringify(sent);
  const known = springs.get(key);
  if (known) {
    return known;
  }
  const spring = Object.freeze({ ...sent });
  springs.set(key, spring);
  return spring;
}

function optionsOf(message) {
  const initial = behaviourOf(message.initial);
  const resize = behaviourOf(message.resize);
  return { initial, resize };
}

// Tells Rust what the list shows, when it changed.
function show() {
  const atBottom = shown.isAtBottom || shown.isNearBottom;
  const message = {
    atBottom,
    nearBottom: shown.isNearBottom,
    escaped: shown.escapedFromLock,
  };
  const key = JSON.stringify(message);
  if (key === lastShown) {
    return;
  }
  lastShown = key;
  dioxus.send(message);
}

function setIsAtBottom(isAtBottom) {
  state.isAtBottom = isAtBottom;
  shown.isAtBottom = isAtBottom;
  show();
}

function setEscapedFromLock(escapedFromLock) {
  state.escapedFromLock = escapedFromLock;
  shown.escapedFromLock = escapedFromLock;
  show();
}

function setIsNearBottom(isNearBottom) {
  shown.isNearBottom = isNearBottom;
  show();
}

function stopScroll() {
  setEscapedFromLock(true);
  setIsAtBottom(false);
}

// Sets the scroll at once, even when the CSS asks for a smooth scroll, and
// notes where it went so its scroll event counts as the list's own.
function setScrollTop(scrollTop) {
  const { scrollBehavior } = getComputedStyle(scroll);
  const isSmooth = scrollBehavior !== "auto";
  if (isSmooth) {
    scroll.style.scrollBehavior = "auto";
  }
  scroll.scrollTop = scrollTop;
  state.ignoreScrollToTop = scroll.scrollTop;
  if (isSmooth) {
    scroll.style.scrollBehavior = scrollBehavior;
  }
}

// The scrollTop of the bottom, a pixel short of the end.
function targetScrollTop() {
  const lastPixel = scroll.scrollHeight - 1;
  return lastPixel - scroll.clientHeight;
}

// The scrollTop a scroll to the bottom aims at: the target, never above
// the top.
function calculatedTargetScrollTop() {
  const target = targetScrollTop();
  return Math.max(target, 0);
}

function scrollDifference() {
  const target = calculatedTargetScrollTop();
  return target - scroll.scrollTop;
}

function isNearBottom() {
  const difference = scrollDifference();
  return difference <= nearBottomOffset;
}

// Whether the reader is selecting text in the list with the mouse.
function isSelecting() {
  if (!mouse.isDown) {
    return false;
  }
  const selection = window.getSelection();
  if (!selection || !selection.rangeCount) {
    return false;
  }
  const range = selection.getRangeAt(0);
  const common = range.commonAncestorContainer;
  const holdsList = common.contains(scroll);
  const isInsideList = scroll.contains(common);
  return holdsList || isInsideList;
}

// The next speed of the spring, from its speed and the distance left.
function velocityAfter(spring, velocity, distance) {
  const kept = spring.damping * velocity;
  const pull = spring.stiffness * distance;
  const force = kept + pull;
  return force / spring.mass;
}

// Scrolls to the bottom, as use-stick-to-bottom's scrollToBottom.
function scrollToBottom(request) {
  if (!request.preserveScrollPosition) {
    setIsAtBottom(true);
  }
  const wait = Number(request.wait) || 0;
  const now = Date.now();
  const waitElapsed = now + wait;
  const behavior = request.behaviour;
  const ignoreEscapes = request.ignoreEscapes ?? false;
  let startTarget = calculatedTargetScrollTop();
  const duration = request.duration ?? 0;
  const durationElapsed = waitElapsed + duration;

  // Moves the list one step closer to the bottom.
  function step(scrollTop, tickDelta) {
    if (behavior === instant) {
      const target = calculatedTargetScrollTop();
      setScrollTop(target);
      return;
    }
    const distance = scrollDifference();
    state.velocity = velocityAfter(behavior, state.velocity, distance);
    const travelled = state.velocity * tickDelta;
    state.accumulated += travelled;
    const nextTop = scroll.scrollTop + state.accumulated;
    setScrollTop(nextTop);
    // A move smaller than the element can take adds up until it can.
    const hasMoved = scroll.scrollTop !== scrollTop;
    if (hasMoved) {
      state.accumulated = 0;
    }
  }

  // One frame of the scroll.
  function frame(promise) {
    if (!isOpen) {
      return false;
    }
    if (!state.isAtBottom) {
      state.animation = undefined;
      return false;
    }
    const scrollTop = scroll.scrollTop;
    const tick = performance.now();
    const lastTick = state.lastTick ?? tick;
    const elapsed = tick - lastTick;
    const tickDelta = elapsed / frameDuration;
    state.animation ||= { behavior, promise, ignoreEscapes };
    const isPlaying = state.animation.behavior === behavior;
    if (isPlaying) {
      state.lastTick = tick;
    }
    if (isSelecting()) {
      return next();
    }
    const frameNow = Date.now();
    const isWaiting = waitElapsed > frameNow;
    if (isWaiting) {
      return next();
    }
    const target = calculatedTargetScrollTop();
    const aim = Math.min(startTarget, target);
    const isShort = scrollTop < aim;
    if (isShort) {
      if (isPlaying) {
        step(scrollTop, tickDelta);
      }
      return next();
    }
    const isFollowing = durationElapsed > frameNow;
    if (isFollowing) {
      startTarget = target;
      return next();
    }
    state.animation = undefined;
    const endTarget = calculatedTargetScrollTop();
    const isStillShort = scroll.scrollTop < endTarget;
    if (isStillShort) {
      const remaining = durationElapsed - frameNow;
      const left = Math.max(0, remaining);
      return scrollToBottom({
        behaviour: options.resize,
        ignoreEscapes,
        duration: left || undefined,
      });
    }
    return state.isAtBottom;
  }

  async function next() {
    const promise = new Promise(requestAnimationFrame).then(() => frame(promise));
    const isAtBottom = await promise;
    // A frame after the scroll ends, the next spring starts from rest.
    requestAnimationFrame(() => {
      if (!state.animation) {
        state.lastTick = undefined;
        state.velocity = 0;
      }
    });
    return isAtBottom;
  }

  if (request.wait !== true) {
    state.animation = undefined;
  }
  const isPlayingAlready = state.animation?.behavior === behavior;
  if (isPlayingAlready) {
    return state.animation.promise;
  }
  return next();
}

function handleScroll(event) {
  if (event.target !== scroll) {
    return;
  }
  const scrollTop = scroll.scrollTop;
  const ignoreScrollToTop = state.ignoreScrollToTop;
  let lastScrollTop = state.lastScrollTop ?? scrollTop;
  state.lastScrollTop = scrollTop;
  state.ignoreScrollToTop = undefined;
  // The reader's scroll up can come in the same event as the list's own
  // scroll down: it then counts from where the list went.
  const isIgnoredBelow = ignoreScrollToTop > scrollTop;
  if (ignoreScrollToTop && isIgnoredBelow) {
    lastScrollTop = ignoreScrollToTop;
  }
  setIsNearBottom(isNearBottom());
  // A resize can come after its scroll event: the scroll settles later.
  setTimeout(() => {
    const isOwnScroll = scrollTop === ignoreScrollToTop;
    if (state.resizeDifference || isOwnScroll) {
      return;
    }
    if (isSelecting()) {
      stopScroll();
      return;
    }
    const isScrollingDown = scrollTop > lastScrollTop;
    const isScrollingUp = scrollTop < lastScrollTop;
    if (state.animation?.ignoreEscapes) {
      setScrollTop(lastScrollTop);
      return;
    }
    if (isScrollingUp) {
      stopScroll();
    }
    if (isScrollingDown) {
      setEscapedFromLock(false);
    }
    const isHeld = !state.escapedFromLock;
    if (isHeld && isNearBottom()) {
      setIsAtBottom(true);
    }
  }, settleDelay);
}

// The element a wheel turn over `target` scrolls.
function scrollingAncestor(target) {
  let element = target;
  while (true) {
    const { overflow } = getComputedStyle(element);
    if (scrollingOverflows.has(overflow)) {
      return element;
    }
    if (!element.parentElement) {
      return null;
    }
    element = element.parentElement;
  }
}

// Turning the wheel up lets go of the bottom at once, so the scroll that
// plays never fights the wheel.
function handleWheel(event) {
  const scroller = scrollingAncestor(event.target);
  if (scroller !== scroll) {
    return;
  }
  const isTurningUp = event.deltaY < 0;
  const canScroll = scroll.scrollHeight > scroll.clientHeight;
  const ignoresEscapes = state.animation?.ignoreEscapes;
  if (isTurningUp && canScroll && !ignoresEscapes) {
    stopScroll();
  }
}

function handleResize([entry]) {
  const { height } = entry.contentRect;
  const firstHeight = previousHeight ?? height;
  const difference = height - firstHeight;
  state.resizeDifference = difference;
  // The browser can scroll past the bottom: bring it back.
  const bottom = targetScrollTop();
  if (scroll.scrollTop > bottom) {
    setScrollTop(bottom);
  }
  setIsNearBottom(isNearBottom());
  if (difference >= 0) {
    let behaviour = options.initial;
    if (previousHeight) {
      behaviour = options.resize;
    }
    let duration = retainDuration;
    if (behaviour === instant) {
      duration = undefined;
    }
    scrollToBottom({
      behaviour,
      wait: true,
      preserveScrollPosition: true,
      duration,
    });
  } else if (isNearBottom()) {
    setEscapedFromLock(false);
    setIsAtBottom(true);
  }
  previousHeight = height;
  // Forgets the resize once its scroll events are settled.
  requestAnimationFrame(() => {
    setTimeout(() => {
      if (state.resizeDifference === difference) {
        state.resizeDifference = 0;
      }
    }, settleDelay);
  });
}

const observer = new ResizeObserver(handleResize);

function close() {
  isOpen = false;
  scroll.removeEventListener("scroll", handleScroll);
  scroll.removeEventListener("wheel", handleWheel);
  observer.disconnect();
}

// Rust sends the options first.
const opening = await dioxus.recv();
options = optionsOf(opening);
// An element whose CSS leaves its overflow visible scrolls.
if (getComputedStyle(scroll).overflow === "visible") {
  scroll.style.overflow = "auto";
}
scroll.addEventListener("scroll", handleScroll, passive);
scroll.addEventListener("wheel", handleWheel, passive);
observer.observe(content);
while (isOpen) {
  const message = await dioxus.recv();
  switch (message.kind) {
    case "options":
      options = optionsOf(message);
      break;
    case "scroll": {
      const behaviour = behaviourOf(message.behaviour);
      scrollToBottom({ behaviour });
      break;
    }
    case "stop":
      stopScroll();
      break;
    case "close":
      close();
      break;
  }
}
