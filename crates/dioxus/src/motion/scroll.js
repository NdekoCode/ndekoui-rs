// What the scripts that follow a scroll share: the scrolling area, how far
// it has gone, a value on a spring and the elements in view. It mirrors
// `ndekoui-core`'s `motion::scroll` and `motion::follow`.
//
// Ported from framer-motion 14.9.1 and motion-dom 14.9.1, MIT License,
// Copyright (c) 2024 Motion B.V. THIRD_PARTY_NOTICES.md holds the notice.
const container = __CONTAINER__;
const EDGES = { start: 0, center: 0.5, end: 1 };
function frameLoop(task) {
  let pending = 0;
  let lastAt = null;
  function run(now) {
    let delta = 1000 / 60;
    if (lastAt !== null) {
      const elapsed = now - lastAt;
      delta = Math.min(Math.max(elapsed, 1), 40);
    }
    lastAt = now;
    pending = 0;
    const goesOn = task(now, delta);
    if (goesOn) {
      pending = requestAnimationFrame(run);
    }
  }
  function start() {
    if (pending) {
      return;
    }
    lastAt = null;
    pending = requestAnimationFrame(run);
  }
  function stop() {
    cancelAnimationFrame(pending);
    pending = 0;
  }
  onClose(stop);
  return { start, stop };
}
function scrollerOf(area) {
  return area ?? document.scrollingElement;
}
function followScroll(area, read) {
  const frame = frameLoop(() => {
    read();
    return false;
  });
  listen(area ?? window, 'scroll', frame.start);
  listen(window, 'resize', frame.start);
  if (area) {
    const observer = new ResizeObserver(frame.start);
    observer.observe(area);
    onClose(() => observer.disconnect());
  }
  read();
}
function clamp(min, max, value) {
  const atLeastMin = Math.max(min, value);
  return Math.min(max, atLeastMin);
}
function shareBetween(from, to, value) {
  const range = to - from;
  if (range === 0) {
    return 1;
  }
  return (value - from) / range;
}
function mapRange(value, [inputStart, inputEnd], [outputStart, outputEnd]) {
  const share = shareBetween(inputStart, inputEnd, value);
  const held = clamp(0, 1, share);
  return outputStart + (outputEnd - outputStart) * held;
}
function wrap(min, max, value) {
  const range = max - min;
  const turned = (value - min) % range;
  return ((turned + range) % range) + min;
}
function yProgressOf(area) {
  const scroller = scrollerOf(area);
  const room = scroller.scrollHeight - scroller.clientHeight;
  const share = shareBetween(0, room, scroller.scrollTop);
  return clamp(0, 1, share);
}
function xProgressOf(area) {
  const scroller = scrollerOf(area);
  const room = scroller.scrollWidth - scroller.clientWidth;
  let left = scroller.scrollLeft;
  if (getComputedStyle(scroller).direction === 'rtl') {
    left = -left;
  }
  const share = shareBetween(0, room, left);
  return clamp(0, 1, share);
}
function edgePoint(edge, length) {
  if (edge in EDGES) {
    return length * EDGES[edge];
  }
  const amount = Number.parseFloat(edge) || 0;
  if (edge.endsWith('px')) {
    return amount;
  }
  if (edge.endsWith('%')) {
    return (length * amount) / 100;
  }
  if (edge.endsWith('vw')) {
    return (document.documentElement.clientWidth * amount) / 100;
  }
  if (edge.endsWith('vh')) {
    return (document.documentElement.clientHeight * amount) / 100;
  }
  return length * amount;
}
function edgesOf(offset) {
  const text = offset.trim();
  const [targetEdge, containerEdge] = text.split(' ');
  if (containerEdge) {
    return [targetEdge, containerEdge];
  }
  if (text in EDGES) {
    return [text, text];
  }
  return [text, 'start'];
}
function insetOf(target, scroller) {
  let inset = 0;
  let current = target;
  while (current instanceof HTMLElement && current !== scroller) {
    inset += current.offsetTop;
    current = current.offsetParent;
  }
  return inset;
}
function progressThrough(target, [start, end]) {
  const scroller = scrollerOf(container);
  const inset = insetOf(target, scroller);
  function scrollAt(offset) {
    const [targetEdge, containerEdge] = edgesOf(offset);
    const targetPoint = edgePoint(targetEdge, target.clientHeight);
    const containerPoint = edgePoint(containerEdge, scroller.clientHeight);
    return inset + targetPoint - containerPoint;
  }
  const from = scrollAt(start);
  const to = scrollAt(end);
  const hasNoLength = from === to;
  if (hasNoLength && scroller.scrollTop < from) {
    return 0;
  }
  const share = shareBetween(from, to, scroller.scrollTop);
  return clamp(0, 1, share);
}
function scaleTransform(name, factor) {
  if (factor === 1) {
    return 'none';
  }
  return `${name}(${factor})`;
}
function offsetTransform(name, pixels) {
  if (pixels === 0) {
    return 'none';
  }
  return `${name}(${pixels}px)`;
}
// How far from its target, and how fast, a spring is `seconds` later.
function springStep({ stiffness, damping, mass }, offset, speed, seconds) {
  const frequency = Math.sqrt(stiffness / mass);
  const ratio = damping / (2 * Math.sqrt(stiffness * mass));
  const decay = ratio * frequency;
  if (ratio < 1) {
    const turns = frequency * Math.sqrt(1 - ratio * ratio);
    const swing = (speed + decay * offset) / turns;
    const envelope = Math.exp(-decay * seconds);
    const sin = Math.sin(turns * seconds);
    const cos = Math.cos(turns * seconds);
    const nextOffset = envelope * (offset * cos + swing * sin);
    const cosSpeed = swing * turns - decay * offset;
    const sinSpeed = offset * turns + decay * swing;
    const nextSpeed = envelope * (cosSpeed * cos - sinSpeed * sin);
    return [nextOffset, nextSpeed];
  }
  if (ratio === 1) {
    const push = speed + frequency * offset;
    const envelope = Math.exp(-frequency * seconds);
    const nextOffset = envelope * (offset + push * seconds);
    const nextSpeed = envelope * (speed - frequency * push * seconds);
    return [nextOffset, nextSpeed];
  }
  const spread = frequency * Math.sqrt(ratio * ratio - 1);
  const slow = spread - decay;
  const fast = -spread - decay;
  const slowShare = (speed - fast * offset) / (slow - fast);
  const fastShare = offset - slowShare;
  const slowPart = slowShare * Math.exp(slow * seconds);
  const fastPart = fastShare * Math.exp(fast * seconds);
  return [slowPart + fastPart, slow * slowPart + fast * fastPart];
}
// A value that follows its target on a spring. `tick` moves it at each
// frame, and a new target steers it from the frame after it is set.
function springFollower(spring, value) {
  let speed = 0;
  let target = value;
  let nextTarget = null;
  let lastAt = null;
  function aim(wanted, now) {
    if (lastAt !== null) {
      nextTarget = wanted;
      return;
    }
    if (wanted === value) {
      return;
    }
    target = wanted;
    speed = 0;
    lastAt = now;
  }
  function tick(now) {
    if (lastAt === null) {
      return value;
    }
    const seconds = Math.max(now - lastAt, 0) / 1000;
    lastAt = now;
    const [offset, nextSpeed] = springStep(spring, value - target, speed, seconds);
    value = target + offset;
    speed = nextSpeed;
    if (nextTarget !== null) {
      target = nextTarget;
      nextTarget = null;
      return value;
    }
    const isSlow = Math.abs(speed) <= spring.restSpeed;
    const isClose = Math.abs(offset) <= spring.restDelta;
    if (isSlow && isClose) {
      value = target;
      lastAt = null;
    }
    return value;
  }
  return { aim, tick, isMoving: () => lastAt !== null };
}
// How much faster a row runs while its container scrolls: 0 at rest, and
// below 0 on the way up. Make a new one each time the row starts to run.
function scrollBoost() {
  const spring = { stiffness: 400, damping: 50, mass: 1, restDelta: 0.001, restSpeed: 0.01 };
  const smooth = springFollower(spring, 0);
  let top = scrollerOf(container).scrollTop;
  let movedAt = performance.now();
  let velocity = 0;
  return (now) => {
    const nextTop = scrollerOf(container).scrollTop;
    let nextVelocity = velocity;
    if (nextTop !== top) {
      const elapsed = clamp(1, 30, now - movedAt);
      nextVelocity = ((nextTop - top) / elapsed) * 1000;
      top = nextTop;
      movedAt = now;
    } else if (now - movedAt > 30) {
      nextVelocity = 0;
    }
    if (nextVelocity !== velocity) {
      velocity = nextVelocity;
      smooth.aim(velocity, now);
    }
    return (smooth.tick(now) / 1000) * 4;
  };
}
function watchView(target, { root = null, margin = '0px', amount = 0, once = false }, report) {
  let isInView = false;
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting === isInView) {
          continue;
        }
        isInView = entry.isIntersecting;
        report(isInView);
        if (once) {
          observer.disconnect();
          return;
        }
      }
    },
    { root, rootMargin: margin, threshold: amount }
  );
  observer.observe(target);
  onClose(() => observer.disconnect());
}
