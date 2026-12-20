use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    ScrollContainer, scroll_script, use_running_script, use_scroll_container,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const DEFAULT_LERP: f64 = 0.12;

/// Smooths the wheel of `container`, or of the page without one.
const SMOOTH: &str = r#"
const MIN_LERP = 0.01;
const LINE_HEIGHT = 100 / 3;
const REFERENCE_FRAME_MS = 1000 / 60;
const SETTLED_DISTANCE = 0.5;
const OWN_WRITE_TOLERANCE = 1.5;
const IGNORE_ATTRIBUTE = 'data-smooth-scroll-ignore';
function hidesOverflow(element) {
  const overflowY = getComputedStyle(element).overflowY;
  const isHidden = overflowY === 'hidden';
  const isClipped = overflowY === 'clip';
  return isHidden || isClipped;
}
function windowScroller() {
  const root = document.documentElement;
  return {
    eventTarget: window,
    boundary: root,
    read: () => window.scrollY,
    max: () => root.scrollHeight - root.clientHeight,
    pageHeight: () => root.clientHeight,
    isLocked: () => {
      const isRootLocked = hidesOverflow(root);
      const isBodyLocked = hidesOverflow(document.body);
      return isRootLocked || isBodyLocked;
    },
    write: (top) => window.scrollTo({ top, behavior: 'instant' }),
  };
}
function elementScroller(element) {
  return {
    eventTarget: element,
    boundary: element,
    read: () => element.scrollTop,
    max: () => element.scrollHeight - element.clientHeight,
    pageHeight: () => element.clientHeight,
    isLocked: () => hidesOverflow(element),
    write: (top) => element.scrollTo({ top, behavior: 'instant' }),
  };
}
function pixelDeltaOf(event, scroller) {
  if (event.deltaMode === WheelEvent.DOM_DELTA_LINE) {
    return event.deltaY * LINE_HEIGHT;
  }
  if (event.deltaMode === WheelEvent.DOM_DELTA_PAGE) {
    return event.deltaY * scroller.pageHeight();
  }
  return event.deltaY;
}
function ownsWheel(element, delta) {
  if (element.hasAttribute(IGNORE_ATTRIBUTE)) {
    return true;
  }
  const style = getComputedStyle(element);
  const isAuto = style.overflowY === 'auto';
  const isScroll = style.overflowY === 'scroll';
  const room = element.scrollHeight - element.clientHeight;
  const isScrollable = isAuto || isScroll;
  if (!isScrollable || room <= 0) {
    return false;
  }
  if (delta < 0) {
    return element.scrollTop > 0;
  }
  const lastPosition = room - 1;
  return element.scrollTop < lastPosition;
}
function isInsideOwnScroller(start, boundary, delta) {
  let node = null;
  if (start instanceof Element) {
    node = start;
  }
  while (node && node !== boundary) {
    if (ownsWheel(node, delta)) {
      return true;
    }
    node = node.parentElement;
  }
  return false;
}
function isGestureForBrowser(event) {
  const sidewaysAmount = Math.abs(event.deltaX);
  const downwardAmount = Math.abs(event.deltaY);
  const isHorizontal = sidewaysAmount > downwardAmount;
  const isPinchZoom = event.ctrlKey;
  const isSideways = event.shiftKey;
  const isEmpty = event.deltaY === 0;
  const isHandled = event.defaultPrevented;
  return isHorizontal || isPinchZoom || isSideways || isEmpty || isHandled;
}
function attachSmoothScroll(scroller, lerp) {
  const easing = clamp(MIN_LERP, 1, lerp);
  const keptPerFrame = 1 - easing;
  let current = scroller.read();
  let target = current;
  let lastWritten = current;
  let lastTime = 0;
  let frameId = 0;
  const stop = () => {
    cancelAnimationFrame(frameId);
    frameId = 0;
  };
  const step = (time) => {
    let elapsed = REFERENCE_FRAME_MS;
    if (lastTime > 0) {
      elapsed = time - lastTime;
    }
    lastTime = time;
    const frames = elapsed / REFERENCE_FRAME_MS;
    const kept = Math.pow(keptPerFrame, frames);
    const factor = 1 - kept;
    const max = scroller.max();
    target = clamp(0, max, target);
    const gap = target - current;
    current += gap * factor;
    const remainingGap = target - current;
    const remaining = Math.abs(remainingGap);
    const isSettled = remaining < SETTLED_DISTANCE;
    if (isSettled) {
      current = target;
    }
    lastWritten = current;
    scroller.write(current);
    if (isSettled) {
      frameId = 0;
      return;
    }
    frameId = requestAnimationFrame(step);
  };
  const onWheel = (event) => {
    if (isGestureForBrowser(event)) {
      return;
    }
    if (scroller.isLocked()) {
      return;
    }
    const delta = pixelDeltaOf(event, scroller);
    if (isInsideOwnScroller(event.target, scroller.boundary, delta)) {
      return;
    }
    const isAnimating = frameId !== 0;
    if (!isAnimating) {
      current = scroller.read();
      target = current;
    }
    // At an edge with nothing left to finish, the wheel goes back to the browser: it chains to
    // the page around a scrolling area, and keeps the overscroll bounce of the page.
    const max = scroller.max();
    const pushesPastTop = delta < 0 && target <= 0;
    const pushesPastBottom = delta > 0 && target >= max;
    const pushesPastEdge = pushesPastTop || pushesPastBottom;
    if (pushesPastEdge && !isAnimating) {
      return;
    }
    event.preventDefault();
    const nextTarget = target + delta;
    target = clamp(0, max, nextTarget);
    if (!isAnimating) {
      lastTime = 0;
      frameId = requestAnimationFrame(step);
    }
  };
  // Keyboard, scrollbar, anchors, focus and find in page scroll natively: when the position
  // moves without us, the smoothing stops and starts again from there.
  const onScroll = () => {
    const position = scroller.read();
    const offset = position - lastWritten;
    const drift = Math.abs(offset);
    if (drift <= OWN_WRITE_TOLERANCE) {
      return;
    }
    stop();
    current = position;
    target = position;
    lastWritten = position;
  };
  const onWheelEvent = (event) => {
    if (event instanceof WheelEvent) {
      onWheel(event);
    }
  };
  // The wheel listener cannot be passive: taking over the wheel means cancelling its default.
  scroller.eventTarget.addEventListener('wheel', onWheelEvent, {
    passive: false,
  });
  scroller.eventTarget.addEventListener('scroll', onScroll, { passive: true });
  return () => {
    stop();
    scroller.eventTarget.removeEventListener('wheel', onWheelEvent);
    scroller.eventTarget.removeEventListener('scroll', onScroll);
  };
}
let scroller = windowScroller();
if (container) {
  scroller = elementScroller(container);
}
onClose(attachSmoothScroll(scroller, __LERP__));
"#;

/// What `use_smooth_scroll` takes.
#[derive(Clone, Copy, PartialEq)]
pub struct SmoothScrollOptions {
    /// The scrolling area to smooth, instead of the page.
    pub container: Option<ScrollContainer>,
    /// The share of the way left that each frame covers, from 0.01 to 1.
    pub lerp: f64,
    /// Whether the wheel is smoothed.
    pub enabled: bool,
}

/// Smooths the wheel of the page, or of a scrolling area. Touch, the
/// keyboard and the scrollbar stay native, and so does everything under
/// reduced motion. Call it on every render.
pub fn use_smooth_scroll(options: SmoothScrollOptions) {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut has_mounted = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || has_mounted.set(true));
    let is_wanted = options.enabled && !should_reduce_motion();
    let is_running = is_wanted && has_mounted();
    let source = is_running.then(|| {
        let body = SMOOTH.replace("__LERP__", &options.lerp.to_string());
        scroll_script(options.container, &body)
    });
    use_running_script(source, |_: ()| {});
}

/// A scrolling area whose wheel glides. An element inside that scrolls, or
/// that carries `data-smooth-scroll-ignore`, keeps its own.
#[component]
pub fn SmoothScroll(
    /// Smooths the page instead of an area of its own.
    #[props(default)]
    root: bool,
    /// The share of the way left that each frame covers, from 0.01 to 1.
    #[props(default = DEFAULT_LERP)]
    lerp: f64,
    /// Whether the wheel is smoothed.
    #[props(default = true)]
    enabled: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let area = use_scroll_container();
    let mut container = Some(area);
    let mut area_class = "relative overflow-y-auto";
    if root {
        container = None;
        area_class = "";
    }
    use_smooth_scroll(SmoothScrollOptions {
        container,
        lerp,
        enabled,
    });
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[area_class, &caller_class]);

    rsx! {
        div {
            "data-ndekoui-scroll": area.mark(),
            onmounted: move |event| area.on_mounted(event),
            class: root_class,
            {children}
        }
    }
}
