use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::canvas_frame::{
    MEASURE_FUNCTION, Measure, RawMeasure, box_with_card, flow_size_of, home_view_of, insets_of,
    measure_of, reveal_shift_of,
};
use super::layout::{Box, FlowLayout, Point};
use super::viewport::{
    Size, View, ViewStore, clamped_to, create_view_store, fit_of, stepped_zoom, zoomed_around,
};

/// A press that moved less than this was a click on the empty canvas, not a drag.
const DRAG_SLACK_PX: f64 = 4.0;

const WHEEL_ZOOM_RATE: f64 = 0.0015;

/// Where the script takes the mark of the frame it follows.
const MARK_SLOT: &str = "__MARK__";

/// What tells the script the frame goes away.
const CLOSE: &str = "close";

/// The number of the next frame, for its mark.
static NEXT_FRAME: AtomicU64 = AtomicU64::new(0);

/// Follows the frame in the page, since Dioxus desktop runs Rust outside the webview. It sends
/// each size of the frame with what floats over it, a wheel turned with Ctrl or Cmd, and a drag
/// that starts on the empty canvas: a press on a control, or on a layer drawn outside the frame,
/// is not one. Each message is `[kind, a, b, c, measure]`.
const FRAME_SCRIPT: &str = r#"
const frame = document.querySelector('[data-ndekoui-viewport="__MARK__"]');
if (!frame) {
  return;
}
const SOLID = "button, a, input, textarea, select, label, [data-solid]";
let dragId = null;

function isOnBackground(target) {
  if (!(target instanceof Element)) {
    return false;
  }
  if (!frame.contains(target)) {
    return false;
  }
  return target.closest(SOLID) === null;
}

function resize([entry]) {
  const box = entry.contentRect;
  dioxus.send(["size", box.width, box.height, 0, measureOf(frame, false)]);
}

function zoomFromWheel(event) {
  const isZoomGesture = event.ctrlKey || event.metaKey;
  if (!isZoomGesture) {
    return;
  }
  event.preventDefault();
  const bounds = frame.getBoundingClientRect();
  const x = event.clientX - bounds.left;
  const y = event.clientY - bounds.top;
  dioxus.send(["wheel", x, y, event.deltaY, null]);
}

function startPan(event) {
  const isMainButton = event.button === 0;
  if (!isMainButton || !isOnBackground(event.target)) {
    return;
  }
  frame.setPointerCapture(event.pointerId);
  dragId = event.pointerId;
  dioxus.send(["down", event.clientX, event.clientY, 0, null]);
}

function pan(event) {
  if (event.pointerId !== dragId) {
    return;
  }
  dioxus.send(["move", event.clientX, event.clientY, 0, null]);
}

function endPan(event) {
  if (event.pointerId !== dragId) {
    return;
  }
  dragId = null;
  dioxus.send(["up", 0, 0, 0, null]);
}

function cancelPan() {
  dragId = null;
  dioxus.send(["cancel", 0, 0, 0, null]);
}

const observer = new ResizeObserver(resize);
observer.observe(frame);
frame.addEventListener("wheel", zoomFromWheel, { passive: false });
frame.addEventListener("pointerdown", startPan);
frame.addEventListener("pointermove", pan);
frame.addEventListener("pointerup", endPan);
frame.addEventListener("pointercancel", cancelPan);

while (true) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
}
observer.disconnect();
frame.removeEventListener("wheel", zoomFromWheel);
frame.removeEventListener("pointerdown", startPan);
frame.removeEventListener("pointermove", pan);
frame.removeEventListener("pointerup", endPan);
frame.removeEventListener("pointercancel", cancelPan);
"#;

/// Measures the frame once, with the card of the step that waits when asked.
const MEASURE_SCRIPT: &str = r#"
const [mark, withCard] = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-viewport="${mark}"]`);
if (!frame) {
  dioxus.send(null);
  return;
}
dioxus.send(measureOf(frame, withCard));
"#;

/// A message of the frame script: its kind, three numbers, and the measure that comes with a size.
type FrameMessage = (String, f64, f64, f64, Option<RawMeasure>);

#[derive(Clone, Copy, PartialEq)]
struct Drag {
    start_x: f64,
    start_y: f64,
    view: View,
    has_moved: bool,
}

/// Pan and zoom of the canvas: the frame wears `mark()` as its `data-ndekoui-viewport` attribute,
/// `ready_mark()` as its `data-ready`, and its `onmounted` event. A drag on the empty canvas pans,
/// Ctrl or Cmd with the wheel zooms round the pointer, and the view keeps its opening position
/// through a change of size for as long as nothing has moved it. One value for the whole life of
/// the canvas: the canvas, the tool bar and the mini map hold still while a step is typed into.
#[derive(Clone, Copy, PartialEq)]
pub struct Viewport {
    pub store: ViewStore,
    number: u64,
    is_mounted: Signal<bool>,
    is_ready: Signal<bool>,
    frame_size: CopyValue<Size>,
    layout: CopyValue<FlowLayout>,
    is_at_home: CopyValue<bool>,
    follows_run: CopyValue<bool>,
    drag: CopyValue<Option<Drag>>,
    should_reduce_motion: ReadSignal<bool>,
    on_background_press: Callback<()>,
    on_wheel_zoom: Callback<()>,
    script: CopyValue<Option<Eval>>,
}

impl Viewport {
    /// The value of the frame's `data-ndekoui-viewport` attribute, once it has mounted, so the
    /// server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// The plane stays hidden until the frame has been measured, so it never shows at the wrong place.
    pub fn ready_mark(&self) -> Option<&'static str> {
        let is_ready = (self.is_ready)();
        if !is_ready {
            return None;
        }
        Some("true")
    }

    /// True once the frame is in the page: the plane and the dots then follow the view.
    pub fn is_mounted(&self) -> bool {
        (self.is_mounted)()
    }

    pub fn frame_size_of(self) -> Size {
        self.frame_size.cloned()
    }

    pub fn zoom_by(self, direction: i8) {
        let size = self.frame_size_of();
        let centre = Point {
            x: size.width / 2.0,
            y: size.height / 2.0,
        };
        let current = self.store.rest();
        let zoom = stepped_zoom(current.zoom, direction);
        let zoomed = zoomed_around(current, zoom, centre);
        let kept = self.kept_in_frame(zoomed);
        self.take_over();
        self.move_to(kept);
    }

    pub fn fit(self) {
        let fit_measured = move |measure: Measure| {
            let insets = insets_of(&measure);
            let flow = self.flow_size();
            let size = self.frame_size_of();
            let fitted = fit_of(size, flow, insets);
            self.take_over();
            self.move_to(fitted);
        };
        self.measure_then(false, fit_measured);
    }

    pub fn go_home(self) {
        let mut is_at_home = self.is_at_home;
        is_at_home.set(true);
        let mut follows_run = self.follows_run;
        follows_run.set(true);
        let size = self.frame_size_of();
        if size.width == 0.0 {
            return;
        }
        self.measure_then(false, move |measure| self.move_home(&measure));
    }

    pub fn show(self, view: View) {
        let kept = self.kept_in_frame(view);
        self.take_over();
        self.store.jump(kept);
    }

    pub fn pan_by(self, offset_x: f64, offset_y: f64) {
        let current = self.store.rest();
        let moved = View {
            x: current.x + offset_x,
            y: current.y + offset_y,
            zoom: current.zoom,
        };
        self.show(moved);
    }

    /// Pans so a step shows clear of what floats over the frame.
    pub fn reveal(self, area: Box) {
        self.measure_then(false, move |measure| self.reveal_measured(&measure, &area));
    }

    /// Pans to the step the run is on, with its card when it waits, unless a person moved the view.
    pub fn follow(self, area: Box) {
        let follows_run = self.follows_run.cloned();
        if !follows_run {
            return;
        }
        let follow_measured = move |measure: Measure| {
            let view = self.store.get();
            let both = box_with_card(&area, &measure, view);
            self.reveal_measured(&measure, &both);
        };
        self.measure_then(true, follow_measured);
    }

    pub fn start_following(self) {
        let mut follows_run = self.follows_run;
        follows_run.set(true);
    }

    /// Once a person moves the view it is theirs: it stops following the run and stays where they put it.
    fn take_over(self) {
        let mut is_at_home = self.is_at_home;
        is_at_home.set(false);
        let mut follows_run = self.follows_run;
        follows_run.set(false);
    }

    fn flow_size(self) -> Size {
        let layout = self.layout.read();
        flow_size_of(&layout)
    }

    fn kept_in_frame(self, view: View) -> View {
        let flow = self.flow_size();
        let size = self.frame_size_of();
        clamped_to(view, size, flow)
    }

    fn move_to(self, view: View) {
        let should_reduce_motion = *self.should_reduce_motion.peek();
        if should_reduce_motion {
            self.store.jump(view);
            return;
        }
        self.store.glide(view);
    }

    fn move_home(self, measure: &Measure) {
        let size = self.frame_size_of();
        let home = {
            let layout = self.layout.read();
            home_view_of(measure, size, &layout)
        };
        self.move_to(home);
    }

    fn reveal_measured(self, measure: &Measure, area: &Box) {
        let size = self.frame_size_of();
        if size.width == 0.0 {
            return;
        }
        let current = self.store.rest();
        let Some(shift) = reveal_shift_of(measure, size, current, area) else {
            return;
        };
        let moved = View {
            x: current.x + shift.x,
            y: current.y + shift.y,
            zoom: current.zoom,
        };
        let kept = self.kept_in_frame(moved);
        let mut is_at_home = self.is_at_home;
        is_at_home.set(false);
        self.move_to(kept);
    }

    /// The opening view follows the size of the flow for as long as nothing has moved it.
    fn settle_home(self) {
        let size = self.frame_size_of();
        let is_measured = size.width > 0.0;
        let is_at_home = self.is_at_home.cloned();
        let can_go_home = is_measured && is_at_home;
        if !can_go_home {
            return;
        }
        self.measure_then(false, move |measure| self.move_home(&measure));
    }

    /// The frame, its overlays and the card are read in the page, then `then` runs with them.
    fn measure_then(self, with_card: bool, then: impl FnOnce(Measure) + 'static) {
        let is_mounted = *self.is_mounted.peek();
        if !is_mounted {
            return;
        }
        let mark = self.number.to_string();
        let measuring = async move {
            let Some(measure) = measure_frame(mark, with_card).await else {
                return;
            };
            then(measure);
        };
        spawn(measuring);
    }

    fn resize(self, size: Size, measure: Measure) {
        let mut frame_size = self.frame_size;
        frame_size.set(size);
        let is_at_home = self.is_at_home.cloned();
        if is_at_home {
            let home = {
                let layout = self.layout.read();
                home_view_of(&measure, size, &layout)
            };
            self.store.jump(home);
        } else {
            let flow = self.flow_size();
            let kept = clamped_to(self.store.rest(), size, flow);
            self.store.jump(kept);
        }
        let mut is_ready = self.is_ready;
        let was_ready = *is_ready.peek();
        if !was_ready {
            is_ready.set(true);
        }
    }

    fn zoom_from_wheel(self, anchor: Point, delta_y: f64) {
        let current = self.store.rest();
        let exponent = -delta_y * WHEEL_ZOOM_RATE;
        let zoom = current.zoom * exponent.exp();
        let zoomed = zoomed_around(current, zoom, anchor);
        let kept = self.kept_in_frame(zoomed);
        self.take_over();
        self.store.jump(kept);
        self.on_wheel_zoom.call(());
    }

    fn start_pan(self, x: f64, y: f64) {
        let started = Drag {
            start_x: x,
            start_y: y,
            view: self.store.rest(),
            has_moved: false,
        };
        let mut drag = self.drag;
        drag.set(Some(started));
    }

    fn pan(self, x: f64, y: f64) {
        let mut drag = self.drag;
        let Some(mut current) = drag.cloned() else {
            return;
        };
        let offset_x = x - current.start_x;
        let offset_y = y - current.start_y;
        let distance = offset_x.hypot(offset_y);
        let is_still = !current.has_moved && distance < DRAG_SLACK_PX;
        if is_still {
            return;
        }
        current.has_moved = true;
        drag.set(Some(current));
        self.show(View {
            x: current.view.x + offset_x,
            y: current.view.y + offset_y,
            zoom: current.view.zoom,
        });
    }

    fn end_pan(self) {
        let mut drag = self.drag;
        let ended = drag.cloned();
        drag.set(None);
        let Some(current) = ended else {
            return;
        };
        if !current.has_moved {
            self.on_background_press.call(());
        }
    }

    fn cancel_pan(self) {
        let mut drag = self.drag;
        drag.set(None);
    }

    fn receive(self, message: FrameMessage) {
        let (kind, first, second, third, measured) = message;
        match kind.as_str() {
            "size" => {
                let Some(raw) = measured else {
                    return;
                };
                let size = Size {
                    width: first,
                    height: second,
                };
                self.resize(size, measure_of(raw));
            }
            "wheel" => {
                let anchor = Point {
                    x: first,
                    y: second,
                };
                self.zoom_from_wheel(anchor, third);
            }
            "down" => self.start_pan(first, second),
            "move" => self.pan(first, second),
            "up" => self.end_pan(),
            "cancel" => self.cancel_pan(),
            _ => {}
        }
    }

    /// Starts the script, once the frame carries its mark.
    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let mark = self.number.to_string();
        let body = FRAME_SCRIPT.replace(MARK_SLOT, &mark);
        let source = [MEASURE_FUNCTION, &body].concat();
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    fn close(self) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(CLOSE);
    }
}

async fn measure_frame(mark: String, with_card: bool) -> Option<Measure> {
    let source = [MEASURE_FUNCTION, MEASURE_SCRIPT].concat();
    let mut script = document::eval(&source);
    let _ = script.send((mark, with_card));
    let received = script.recv::<Option<RawMeasure>>().await;
    let Ok(Some(raw)) = received else {
        return None;
    };
    Some(measure_of(raw))
}

/// Reads the frame script for as long as the frame lives.
async fn listen(viewport: Viewport, mut script: Eval) {
    loop {
        let received = script.recv::<FrameMessage>().await;
        match received {
            Ok(message) => viewport.receive(message),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn next_frame_number() -> u64 {
    NEXT_FRAME.fetch_add(1, Ordering::Relaxed)
}

/// `on_background_press` hears a click on the empty canvas. `on_wheel_zoom` hears the one gesture
/// a demonstration cannot see by itself: a wheel is neither a press nor a key. Both are kept for
/// the life of the canvas, so they come from `use_callback`.
pub fn use_viewport(
    layout: &FlowLayout,
    on_background_press: Callback<()>,
    on_wheel_zoom: Callback<()>,
) -> Viewport {
    let store = use_hook(create_view_store);
    let number = use_hook(next_frame_number);
    let is_mounted = use_signal(|| false);
    let is_ready = use_signal(|| false);
    let frame_size = use_hook(|| {
        CopyValue::new(Size {
            width: 0.0,
            height: 0.0,
        })
    });
    let mut latest_layout = use_hook(|| CopyValue::new(layout.clone()));
    latest_layout.set(layout.clone());
    let is_at_home = use_hook(|| CopyValue::new(true));
    let follows_run = use_hook(|| CopyValue::new(true));
    let drag = use_hook(|| CopyValue::new(None));
    let should_reduce_motion = use_prefers_reduced_motion();
    let script = use_hook(|| CopyValue::new(None));
    let viewport = Viewport {
        store,
        number,
        is_mounted,
        is_ready,
        frame_size,
        layout: latest_layout,
        is_at_home,
        follows_run,
        drag,
        should_reduce_motion,
        on_background_press,
        on_wheel_zoom,
        script,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            viewport.open();
        }
    });
    use_drop(move || viewport.close());
    let width = layout.width;
    let height = layout.height;
    let trunk_x = layout.trunk_x;
    let should_reduce = should_reduce_motion();
    let follow_size = use_reactive((&width, &height, &trunk_x, &should_reduce), move |_| {
        viewport.settle_home();
    });
    use_effect(follow_size);
    viewport
}

/// Hears every change of the view for as long as the component lives.
fn use_view_listener(store: ViewStore, listener: impl Fn() + 'static) {
    let subscription = use_hook(move || {
        let unsubscribe = store.subscribe(listener);
        CopyValue::new(Some(unsubscribe))
    });
    use_drop(move || {
        let mut subscription = subscription;
        let unsubscribe = subscription.write().take();
        let Some(unsubscribe) = unsubscribe else {
            return;
        };
        unsubscribe();
    });
}

/// The view as it stands, for the plane and the dots: only what reads it draws again on each frame
/// of a drag or a glide.
pub fn use_shown_view(store: ViewStore) -> Signal<View> {
    let shown = use_signal(|| store.get());
    let listener = move || {
        let mut shown = shown;
        let view = store.get();
        shown.set(view);
    };
    use_view_listener(store, listener);
    shown
}

fn percent_of(view: View) -> i64 {
    let percent = view.zoom * 100.0;
    let lifted = percent + 0.5;
    lifted.floor() as i64
}

/// The zoom as a whole percentage, where the view will rest. Only the text that shows it reads
/// this, so a drag draws nothing else again.
pub fn use_zoom_percent(store: ViewStore) -> i64 {
    let percent = use_signal(|| percent_of(store.rest()));
    let listener = move || {
        let mut percent = percent;
        let next = percent_of(store.rest());
        let is_same = *percent.peek() == next;
        if !is_same {
            percent.set(next);
        }
    };
    use_view_listener(store, listener);
    percent()
}
