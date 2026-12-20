const mark = "__MARK__";
const scroll = document.querySelector(`[data-ndekoui-stick="${mark}"]`);
const content = document.querySelector(`[data-ndekoui-stick-content="${mark}"]`);
if (!scroll || !content) {
  return;
}
const nearBottomOffset = 70;
const retainDuration = 350;
const frameDuration = 1000 / 60;
const settleDelay = 1;
const instant = "instant";
const scrollingOverflows = new Set(["scroll", "auto"]);
const passive = { passive: true };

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

function targetScrollTop() {
  const lastPixel = scroll.scrollHeight - 1;
  return lastPixel - scroll.clientHeight;
}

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

function velocityAfter(spring, velocity, distance) {
  const kept = spring.damping * velocity;
  const pull = spring.stiffness * distance;
  const force = kept + pull;
  return force / spring.mass;
}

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
    const hasMoved = scroll.scrollTop !== scrollTop;
    if (hasMoved) {
      state.accumulated = 0;
    }
  }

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
  const isIgnoredBelow = ignoreScrollToTop > scrollTop;
  if (ignoreScrollToTop && isIgnoredBelow) {
    lastScrollTop = ignoreScrollToTop;
  }
  setIsNearBottom(isNearBottom());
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

const opening = await dioxus.recv();
options = optionsOf(opening);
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
