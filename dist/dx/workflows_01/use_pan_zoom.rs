use dioxus::document::Eval;
use dioxus::prelude::*;

use super::layout::{Point, Rect};

pub const MIN_ZOOM: f64 = 0.4;

pub const MAX_ZOOM: f64 = 1.6;

const FULL_SIZE: i32 = 100;

/// What the script reports when the zoom changes, with the new percentage.
const PERCENT_REPORT: &str = "percent";

/// What the script reports once the frame has a size.
const MEASURED_REPORT: &str = "measured";

/// What a command of Rust tells the script, then up to five numbers.
type Command = (&'static str, f64, f64, f64, f64, f64);

/// `createCanvasView` and the watch of its frame, in the page: Dioxus desktop and mobile run Rust
/// outside the webview, and a drag or a pinch changes the transform on every frame. The script
/// that runs it adds what its canvas does with the pointers, then follows the commands of
/// `CanvasView` with `commandView`. It reports the zoom and the first size of the frame. A listener
/// given to `subscribe` hears every change of the view.
pub const VIEW_SCRIPT: &str = r#"
const MIN_ZOOM = 0.4;
const MAX_ZOOM = 1.6;
const FIT_MAX_ZOOM = 1;
const FIT_MIN_ZOOM = 0.75;
const FIT_MARGIN = 20;
const REVEAL_MARGIN = 16;
const EASED = "transform 220ms cubic-bezier(0.23, 1, 0.32, 1)";
const LINE_PIXELS = 16;
const WHEEL_DOM_DELTA_LINE = 1;
const WHEEL_ZOOM_RATE = 0.01;
const WHEEL_ZOOM_LIMIT = 24;

function clamp(value, min, max) {
  const atLeast = Math.max(value, min);
  return Math.min(atLeast, max);
}

function transitionOf(isEased) {
  if (isEased) {
    return EASED;
  }
  return "none";
}

function shiftOf(start, end, min, max) {
  if (start < min) {
    return min - start;
  }
  if (end > max) {
    const back = max - end;
    const untilStart = min - start;
    return Math.max(back, untilStart);
  }
  return 0;
}

function startOf(frameSize, contentStart, contentSize, zoom) {
  const scaled = contentSize * zoom;
  const room = frameSize - FIT_MARGIN * 2;
  if (scaled <= room) {
    return (frameSize - scaled) / 2 - contentStart * zoom;
  }
  return FIT_MARGIN - contentStart * zoom;
}

function spanOf(pointers) {
  const [first, second] = Array.from(pointers.values());
  if (!first || !second) {
    return null;
  }
  const centre = { x: (first.x + second.x) / 2, y: (first.y + second.y) / 2 };
  const distance = Math.hypot(second.x - first.x, second.y - first.y);
  return { centre, distance };
}

function wheelUnitOf(event) {
  if (event.deltaMode === WHEEL_DOM_DELTA_LINE) {
    return LINE_PIXELS;
  }
  return 1;
}

function isZoomWheel(event) {
  return event.ctrlKey || event.metaKey;
}

function createCanvasView(frame, plane, onPercent) {
  let viewport = { x: 0, y: 0, zoom: 1 };
  let content = { x: 0, y: 0, width: 1, height: 1 };
  let coveredShare = 0;
  let pinned = null;
  let isManual = false;
  let hasFitted = false;
  let percent = 100;
  const listeners = new Set();
  const pointers = new Map();

  function sizeOf() {
    return { width: frame.clientWidth, height: frame.clientHeight };
  }

  function apply(next, isEased) {
    const x = Math.round(next.x);
    const y = Math.round(next.y);
    viewport = { x, y, zoom: next.zoom };
    plane.style.transition = transitionOf(isEased);
    plane.style.transform = `translate(${x}px, ${y}px) scale(${next.zoom})`;
    const nextPercent = Math.round(next.zoom * 100);
    if (nextPercent !== percent) {
      percent = nextPercent;
      onPercent(percent);
    }
    listeners.forEach((listener) => listener());
  }

  function localOf(client) {
    const rect = frame.getBoundingClientRect();
    return { x: client.x - rect.left, y: client.y - rect.top };
  }

  function centreOf() {
    const size = sizeOf();
    return { x: size.width / 2, y: size.height / 2 };
  }

  function zoomedAround(factor, anchor) {
    const zoom = clamp(viewport.zoom * factor, MIN_ZOOM, MAX_ZOOM);
    const ratio = zoom / viewport.zoom;
    const x = anchor.x - (anchor.x - viewport.x) * ratio;
    const y = anchor.y - (anchor.y - viewport.y) * ratio;
    return { x, y, zoom };
  }

  function fitted() {
    const size = sizeOf();
    const roomX = size.width - FIT_MARGIN * 2;
    const roomY = size.height - FIT_MARGIN * 2;
    const scale = Math.min(roomX / content.width, roomY / content.height);
    const zoom = clamp(scale, FIT_MIN_ZOOM, FIT_MAX_ZOOM);
    const x = startOf(size.width, content.x, content.width, zoom);
    const y = startOf(size.height, content.y, content.height, zoom);
    return { x, y, zoom };
  }

  function revealed(box) {
    const size = sizeOf();
    const left = box.x * viewport.zoom + viewport.x;
    const top = box.y * viewport.zoom + viewport.y;
    const right = left + box.width * viewport.zoom;
    const bottom = top + box.height * viewport.zoom;
    const visibleHeight = size.height * (1 - coveredShare);
    const maxX = size.width - REVEAL_MARGIN;
    const maxY = visibleHeight - REVEAL_MARGIN;
    const dx = shiftOf(left, right, REVEAL_MARGIN, maxX);
    const dy = shiftOf(top, bottom, REVEAL_MARGIN, maxY);
    if (dx === 0 && dy === 0) {
      return null;
    }
    return { ...viewport, x: viewport.x + dx, y: viewport.y + dy };
  }

  function refit(isEased) {
    hasFitted = true;
    apply(fitted(), isEased);
  }

  function absorbScroll() {
    const left = frame.scrollLeft;
    const top = frame.scrollTop;
    if (left === 0 && top === 0) {
      return;
    }
    frame.scrollLeft = 0;
    frame.scrollTop = 0;
    apply({ ...viewport, x: viewport.x - left, y: viewport.y - top }, false);
  }

  function reveal(box) {
    absorbScroll();
    if (!hasFitted) {
      return;
    }
    const next = revealed(box);
    if (next) {
      apply(next, true);
    }
  }

  function panBy(dx, dy) {
    isManual = true;
    apply({ ...viewport, x: viewport.x + dx, y: viewport.y + dy }, false);
  }

  function pinch(before, after) {
    if (before.distance === 0) {
      return;
    }
    const factor = after.distance / before.distance;
    const zoomed = zoomedAround(factor, localOf(before.centre));
    const x = zoomed.x + after.centre.x - before.centre.x;
    const y = zoomed.y + after.centre.y - before.centre.y;
    isManual = true;
    apply({ x, y, zoom: zoomed.zoom }, false);
  }

  return {
    subscribe(listener) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    zoom() {
      return viewport.zoom;
    },
    origin() {
      return { x: viewport.x, y: viewport.y };
    },
    toPlane(client) {
      const local = localOf(client);
      const x = (local.x - viewport.x) / viewport.zoom;
      const y = (local.y - viewport.y) / viewport.zoom;
      return { x, y };
    },
    zoomStep(factor) {
      isManual = true;
      apply(zoomedAround(factor, centreOf()), true);
    },
    zoomTo(zoom) {
      isManual = true;
      apply(zoomedAround(zoom / viewport.zoom, centreOf()), true);
    },
    fit() {
      isManual = false;
      refit(true);
    },
    setScene(bounds, covered) {
      content = bounds;
      coveredShare = covered;
    },
    settle() {
      const isFirst = !hasFitted;
      if (isFirst || !isManual) {
        refit(!isFirst);
      }
      if (!pinned) {
        return;
      }
      const next = revealed(pinned);
      if (next) {
        apply(next, !isFirst);
      }
    },
    reveal,
    pin(box) {
      pinned = box;
      if (box) {
        reveal(box);
      }
    },
    absorbScroll,
    grab(pointerId, at) {
      pointers.set(pointerId, at);
    },
    drag(pointerId, now) {
      const last = pointers.get(pointerId);
      if (!last) {
        return;
      }
      const before = spanOf(pointers);
      pointers.set(pointerId, now);
      const after = spanOf(pointers);
      if (before && after) {
        pinch(before, after);
        return;
      }
      panBy(now.x - last.x, now.y - last.y);
    },
    release(pointerId) {
      pointers.delete(pointerId);
    },
    isHeld() {
      return pointers.size > 0;
    },
    takeWheel(event) {
      const unit = wheelUnitOf(event);
      if (!isZoomWheel(event)) {
        panBy(-event.deltaX * unit, -event.deltaY * unit);
        return;
      }
      const raw = event.deltaY * unit;
      const delta = clamp(raw, -WHEEL_ZOOM_LIMIT, WHEEL_ZOOM_LIMIT);
      const factor = Math.exp(-delta * WHEEL_ZOOM_RATE);
      const anchor = localOf({ x: event.clientX, y: event.clientY });
      isManual = true;
      apply(zoomedAround(factor, anchor), false);
    },
  };
}

// A plain wheel pans only while the focus is inside the parent of the frame, so a page scrolled
// past the canvas keeps scrolling. A pinch always zooms the canvas under it, never the page. The
// first size is left to the canvas, which knows by then what it shows. Returns what stops it.
function watchFrame(frame, view, onMeasured) {
  const scope = frame.parentElement ?? frame;
  let hasMeasured = false;
  function measure() {
    if (hasMeasured) {
      view.settle();
      return;
    }
    hasMeasured = true;
    onMeasured();
  }
  function takeWheel(event) {
    const isEngaged = scope.matches(":focus-within");
    const isZoom = isZoomWheel(event);
    if (!isEngaged && !isZoom) {
      return;
    }
    event.preventDefault();
    view.takeWheel(event);
  }
  const observer = new ResizeObserver(measure);
  observer.observe(frame);
  frame.addEventListener("wheel", takeWheel, { passive: false });
  frame.addEventListener("scroll", view.absorbScroll);
  return () => {
    observer.disconnect();
    frame.removeEventListener("wheel", takeWheel);
    frame.removeEventListener("scroll", view.absorbScroll);
  };
}

function boxOf([, x, y, width, height]) {
  return { x, y, width, height };
}

// Runs a command of `CanvasView` on the view.
function commandView(view, command) {
  const [kind, value] = command;
  if (kind === "scene") {
    view.setScene(boxOf(command), command[5]);
    return;
  }
  if (kind === "pin") {
    view.pin(boxOf(command));
    return;
  }
  if (kind === "unpin") {
    view.pin(null);
    return;
  }
  if (kind === "settle") {
    view.settle();
    return;
  }
  if (kind === "zoomStep") {
    view.zoomStep(value);
    return;
  }
  if (kind === "zoomTo") {
    view.zoomTo(value);
    return;
  }
  if (kind === "fit") {
    view.fit();
  }
}
"#;

/// The zoom as a whole percentage.
pub fn percent_of(zoom: f64) -> i32 {
    let percent = (zoom * 100.0).round();
    percent as i32
}

/// Pan and zoom of a canvas as one transform on one plane element. The script of the canvas owns
/// the transform; this handle sends it commands, and keeps what it reports. Only the zoom
/// percentage draws again when it changes.
#[derive(Clone, Copy, PartialEq)]
pub struct CanvasView {
    script: CopyValue<Option<Eval>>,
    percent: Signal<i32>,
    is_measured: Signal<bool>,
}

impl CanvasView {
    fn send(self, command: Command) {
        let Ok(running) = self.script.try_peek() else {
            return;
        };
        let Some(script) = *running else {
            return;
        };
        let _ = script.send(command);
    }

    fn send_rect(self, kind: &'static str, rect: Rect) {
        let command = (kind, rect.x, rect.y, rect.width, rect.height, 0.0);
        self.send(command);
    }

    /// Runs the script of the canvas, which starts with `VIEW_SCRIPT`.
    pub fn start(self, source: &str) -> Eval {
        let running = document::eval(source);
        let mut script = self.script;
        script.set(Some(running));
        running
    }

    /// Takes a report of the script, and says whether it was the view's.
    pub fn take_report(self, kind: &str, value: f64) -> bool {
        if kind == PERCENT_REPORT {
            let mut percent = self.percent;
            let rounded = value.round() as i32;
            percent.set(rounded);
            return true;
        }
        if kind == MEASURED_REPORT {
            let mut is_measured = self.is_measured;
            is_measured.set(true);
            return true;
        }
        false
    }

    /// The zoom as a whole percentage. Only what reads it draws again when it changes.
    pub fn percent(self) -> i32 {
        let percent = self.percent;
        percent()
    }

    pub fn is_measured(self) -> bool {
        let is_measured = self.is_measured;
        is_measured()
    }

    pub fn zoom_step(self, factor: f64) {
        self.send(("zoomStep", factor, 0.0, 0.0, 0.0, 0.0));
    }

    pub fn zoom_to(self, zoom: f64) {
        self.send(("zoomTo", zoom, 0.0, 0.0, 0.0, 0.0));
    }

    /// Shows everything again and hands the view back to the canvas, which refits it on its own.
    pub fn fit(self) {
        self.send(("fit", 0.0, 0.0, 0.0, 0.0, 0.0));
    }

    /// What Fit shows, and the share of the frame a sheet covers from the bottom, from 0 to 1.
    pub fn set_scene(self, bounds: Rect, covered: f64) {
        let command = (
            "scene",
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height,
            covered,
        );
        self.send(command);
    }

    /// Called when the frame, the layout or the sheet changed: refits a view nobody moved.
    pub fn settle(self) {
        self.send(("settle", 0.0, 0.0, 0.0, 0.0, 0.0));
    }

    /// The box to keep in view, now and whenever the frame changes size.
    pub fn pin(self, rect: Option<Rect>) {
        let Some(rect) = rect else {
            self.send(("unpin", 0.0, 0.0, 0.0, 0.0, 0.0));
            return;
        };
        self.send_rect("pin", rect);
    }

    /// Brings a box into view, unless a pointer is down: the script of the canvas knows.
    pub fn reveal(self, rect: Rect) {
        self.send_rect("reveal", rect);
    }

    /// While a step moves, the script of the canvas draws the grid it snaps to, `cell` pixels of the
    /// plane apart, and keeps it under the plane as the view changes.
    pub fn follow_grid(self, is_moving: bool, cell: Point) {
        let value = f64::from(u8::from(is_moving));
        self.send(("grid", value, cell.x, cell.y, 0.0, 0.0));
    }

    fn stop(self) {
        self.send(("close", 0.0, 0.0, 0.0, 0.0, 0.0));
    }
}

/// The view of a canvas. Call it in the component that renders the frame; that component runs the
/// script with `start`, and the script stops when it goes away.
pub fn use_pan_zoom() -> CanvasView {
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let percent = use_signal(|| FULL_SIZE);
    let is_measured = use_signal(|| false);
    let view = CanvasView {
        script,
        percent,
        is_measured,
    };
    use_drop(move || view.stop());
    view
}
