use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{
    AddEventListenerOptions, Element, Event, HtmlDivElement, HtmlElement, ResizeObserver,
    WheelEvent,
};

use super::layout::{Point, Rect};

pub const MIN_ZOOM: f64 = 0.4;

pub const MAX_ZOOM: f64 = 1.6;

/// Fit never enlarges past full size: a small flow stays readable instead of filling the frame.
const FIT_MAX_ZOOM: f64 = 1.0;

/// Nor does it shrink a flow until its text cannot be read: what does not fit is reached by panning.
const FIT_MIN_ZOOM: f64 = 0.75;

const FIT_MARGIN: f64 = 20.0;

const REVEAL_MARGIN: f64 = 16.0;

const EASED: &str = "transform 220ms cubic-bezier(0.23, 1, 0.32, 1)";

/// A wheel that reports lines, as some mice do, moves this many pixels a line.
const LINE_PIXELS: f64 = 16.0;

const WHEEL_DOM_DELTA_LINE: u32 = 1;

const WHEEL_ZOOM_RATE: f64 = 0.01;

/// One wheel event never zooms by more than about a quarter.
const WHEEL_ZOOM_LIMIT: f64 = 24.0;

const NO_BOX: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 1.0,
    height: 1.0,
};

const FULL_SIZE: i32 = 100;

#[derive(Clone, Copy)]
struct Viewport {
    x: f64,
    y: f64,
    zoom: f64,
}

#[derive(Clone, Copy)]
struct Span {
    centre: Point,
    distance: f64,
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let at_least = value.max(min);
    at_least.min(max)
}

fn transition_of(is_eased: bool) -> &'static str {
    if is_eased {
        return EASED;
    }
    "none"
}

/// How far a span has to move to sit between two edges. Its start wins when it is too long to fit.
fn shift_of(start: f64, end: f64, min: f64, max: f64) -> f64 {
    if start < min {
        return min - start;
    }
    if end > max {
        let back = max - end;
        let until_start = min - start;
        return back.max(until_start);
    }
    0.0
}

/// Where the content starts along one axis of the frame: centred when it fits, at the margin when it
/// does not, so the start of the flow is what shows.
fn start_of(frame_size: f64, content_start: f64, content_size: f64, zoom: f64) -> f64 {
    let scaled = content_size * zoom;
    let room = frame_size - FIT_MARGIN * 2.0;
    if scaled <= room {
        return (frame_size - scaled) / 2.0 - content_start * zoom;
    }
    FIT_MARGIN - content_start * zoom
}

/// The zoom as a whole percentage.
pub fn percent_of(zoom: f64) -> i32 {
    let percent = (zoom * 100.0).round();
    percent as i32
}

fn span_of(pointers: &[(i32, Point)]) -> Option<Span> {
    let (_, first) = pointers.first()?;
    let (_, second) = pointers.get(1)?;
    let centre = Point {
        x: (first.x + second.x) / 2.0,
        y: (first.y + second.y) / 2.0,
    };
    let distance = (second.x - first.x).hypot(second.y - first.y);
    Some(Span { centre, distance })
}

fn point_of(pointers: &[(i32, Point)], pointer_id: i32) -> Option<Point> {
    let (_, point) = pointers.iter().find(|(id, _)| *id == pointer_id)?;
    Some(*point)
}

/// Sets the point of a pointer, at its place when it is known, as a `Map` keeps its keys in order.
fn set_point(pointers: &mut Vec<(i32, Point)>, pointer_id: i32, at: Point) {
    let found = pointers.iter_mut().find(|(id, _)| *id == pointer_id);
    if let Some((_, point)) = found {
        *point = at;
        return;
    }
    pointers.push((pointer_id, at));
}

fn wheel_unit_of(event: &WheelEvent) -> f64 {
    if event.delta_mode() == WHEEL_DOM_DELTA_LINE {
        return LINE_PIXELS;
    }
    1.0
}

/// Ctrl or Cmd with the wheel, which is also how a trackpad reports a pinch.
fn is_zoom_wheel(event: &WheelEvent) -> bool {
    event.ctrl_key() || event.meta_key()
}

/// Pan and zoom of a canvas as one transform on one plane element. The transform is written to the
/// element, never through a signal: a drag or a pinch changes it on every frame. Only the zoom
/// percentage is a signal, for the text that shows it; what follows every change subscribes.
#[derive(Clone, Copy)]
pub struct CanvasView {
    frame: NodeRef<Div>,
    plane: NodeRef<Div>,
    viewport: StoredValue<Viewport>,
    content: StoredValue<Rect>,
    /// The share of the frame a sheet covers from the bottom, from 0 to 1.
    covered_share: StoredValue<f64>,
    pinned: StoredValue<Option<Rect>>,
    /// True once a person has moved the view: it is no longer refitted when the frame changes size.
    is_manual: StoredValue<bool>,
    has_fitted: StoredValue<bool>,
    pointers: StoredValue<Vec<(i32, Point)>>,
    percent: RwSignal<i32>,
    /// Notified on each change of the view, for what subscribes.
    changed: Trigger,
}

impl CanvasView {
    fn size_of(self) -> Option<(f64, f64)> {
        let frame = self.frame.get_untracked()?;
        let width = f64::from(frame.client_width());
        let height = f64::from(frame.client_height());
        Some((width, height))
    }

    fn apply(self, next: Viewport, is_eased: bool) {
        let x = next.x.round();
        let y = next.y.round();
        let rounded = Viewport {
            x,
            y,
            zoom: next.zoom,
        };
        self.viewport.set_value(rounded);
        if let Some(plane) = self.plane.get_untracked() {
            let style = HtmlElement::style(&plane);
            let transform = format!("translate({x}px, {y}px) scale({})", next.zoom);
            let _ = style.set_property("transition", transition_of(is_eased));
            let _ = style.set_property("transform", &transform);
        }
        let percent = percent_of(next.zoom);
        let is_same = self.percent.get_untracked() == percent;
        if !is_same {
            self.percent.set(percent);
        }
        self.changed.notify();
    }

    fn local_of(self, client: Point) -> Point {
        let Some(frame) = self.frame.get_untracked() else {
            return client;
        };
        let rect = frame.get_bounding_client_rect();
        Point {
            x: client.x - rect.left(),
            y: client.y - rect.top(),
        }
    }

    fn centre_of(self) -> Point {
        let Some((width, height)) = self.size_of() else {
            return Point { x: 0.0, y: 0.0 };
        };
        Point {
            x: width / 2.0,
            y: height / 2.0,
        }
    }

    /// The point under `anchor` stays under it while the zoom changes.
    fn zoomed_around(self, factor: f64, anchor: Point) -> Viewport {
        let viewport = self.viewport.get_value();
        let zoom = clamp(viewport.zoom * factor, MIN_ZOOM, MAX_ZOOM);
        let ratio = zoom / viewport.zoom;
        let x = anchor.x - (anchor.x - viewport.x) * ratio;
        let y = anchor.y - (anchor.y - viewport.y) * ratio;
        Viewport { x, y, zoom }
    }

    fn fitted(self) -> Option<Viewport> {
        let (width, height) = self.size_of()?;
        let content = self.content.get_value();
        let room_x = width - FIT_MARGIN * 2.0;
        let room_y = height - FIT_MARGIN * 2.0;
        let scale_x = room_x / content.width;
        let scale_y = room_y / content.height;
        let scale = scale_x.min(scale_y);
        let zoom = clamp(scale, FIT_MIN_ZOOM, FIT_MAX_ZOOM);
        let x = start_of(width, content.x, content.width, zoom);
        let y = start_of(height, content.y, content.height, zoom);
        Some(Viewport { x, y, zoom })
    }

    fn revealed(self, rect: Rect) -> Option<Viewport> {
        let (width, height) = self.size_of()?;
        let viewport = self.viewport.get_value();
        let left = rect.x * viewport.zoom + viewport.x;
        let top = rect.y * viewport.zoom + viewport.y;
        let right = left + rect.width * viewport.zoom;
        let bottom = top + rect.height * viewport.zoom;
        let visible_height = height * (1.0 - self.covered_share.get_value());
        let max_x = width - REVEAL_MARGIN;
        let max_y = visible_height - REVEAL_MARGIN;
        let dx = shift_of(left, right, REVEAL_MARGIN, max_x);
        let dy = shift_of(top, bottom, REVEAL_MARGIN, max_y);
        let is_still_x = dx == 0.0;
        let is_still_y = dy == 0.0;
        if is_still_x && is_still_y {
            return None;
        }
        let moved = Viewport {
            x: viewport.x + dx,
            y: viewport.y + dy,
            zoom: viewport.zoom,
        };
        Some(moved)
    }

    fn refit(self, is_eased: bool) {
        let Some(next) = self.fitted() else {
            return;
        };
        self.has_fitted.set_value(true);
        self.apply(next, is_eased);
    }

    /// Focus on a step outside the frame makes the browser scroll the frame to it. The scroll is
    /// taken back and given to the transform, so the plane stays the only thing that moves.
    fn absorb_scroll(self) {
        let Some(frame) = self.frame.get_untracked() else {
            return;
        };
        let left = frame.scroll_left();
        let top = frame.scroll_top();
        let is_at_origin = left == 0 && top == 0;
        if is_at_origin {
            return;
        }
        frame.set_scroll_left(0);
        frame.set_scroll_top(0);
        let viewport = self.viewport.get_value();
        let moved = Viewport {
            x: viewport.x - f64::from(left),
            y: viewport.y - f64::from(top),
            zoom: viewport.zoom,
        };
        self.apply(moved, false);
    }

    pub fn reveal(self, rect: Rect) {
        self.absorb_scroll();
        if !self.has_fitted.get_value() {
            return;
        }
        let Some(next) = self.revealed(rect) else {
            return;
        };
        self.apply(next, true);
    }

    fn pan_by(self, dx: f64, dy: f64) {
        self.is_manual.set_value(true);
        let viewport = self.viewport.get_value();
        let moved = Viewport {
            x: viewport.x + dx,
            y: viewport.y + dy,
            zoom: viewport.zoom,
        };
        self.apply(moved, false);
    }

    fn pinch(self, before: Span, after: Span) {
        if before.distance == 0.0 {
            return;
        }
        let factor = after.distance / before.distance;
        let anchor = self.local_of(before.centre);
        let zoomed = self.zoomed_around(factor, anchor);
        let x = zoomed.x + after.centre.x - before.centre.x;
        let y = zoomed.y + after.centre.y - before.centre.y;
        self.is_manual.set_value(true);
        let pinched = Viewport {
            x,
            y,
            zoom: zoomed.zoom,
        };
        self.apply(pinched, false);
    }

    /// Makes the running effect run again on each change of the view, as `subscribe` does: the
    /// effect's cleanup unsubscribes it.
    pub fn subscribe(self) {
        self.changed.track();
    }

    /// The zoom as a whole percentage. Only what reads it draws again when it changes.
    pub fn percent(self) -> i32 {
        self.percent.get()
    }

    pub fn zoom(self) -> f64 {
        let viewport = self.viewport.get_value();
        viewport.zoom
    }

    pub fn origin(self) -> Point {
        let viewport = self.viewport.get_value();
        Point {
            x: viewport.x,
            y: viewport.y,
        }
    }

    /// A point of the screen as a point of the plane.
    pub fn to_plane(self, client: Point) -> Point {
        let local = self.local_of(client);
        let viewport = self.viewport.get_value();
        Point {
            x: (local.x - viewport.x) / viewport.zoom,
            y: (local.y - viewport.y) / viewport.zoom,
        }
    }

    pub fn zoom_step(self, factor: f64) {
        self.is_manual.set_value(true);
        let centre = self.centre_of();
        let zoomed = self.zoomed_around(factor, centre);
        self.apply(zoomed, true);
    }

    pub fn zoom_to(self, zoom: f64) {
        self.is_manual.set_value(true);
        let current = self.viewport.get_value();
        let factor = zoom / current.zoom;
        let centre = self.centre_of();
        let zoomed = self.zoomed_around(factor, centre);
        self.apply(zoomed, true);
    }

    /// Shows everything again and hands the view back to the canvas, which refits it on its own.
    pub fn fit(self) {
        self.is_manual.set_value(false);
        self.refit(true);
    }

    /// What Fit shows, and the share of the frame a sheet covers from the bottom, from 0 to 1.
    pub fn set_scene(self, bounds: Rect, covered: f64) {
        self.content.set_value(bounds);
        self.covered_share.set_value(covered);
    }

    /// Called when the frame, the layout or the sheet changed: refits a view nobody moved.
    pub fn settle(self) {
        let is_first = !self.has_fitted.get_value();
        let is_manual = self.is_manual.get_value();
        if is_first || !is_manual {
            self.refit(!is_first);
        }
        let Some(pinned) = self.pinned.get_value() else {
            return;
        };
        let Some(next) = self.revealed(pinned) else {
            return;
        };
        self.apply(next, !is_first);
    }

    /// The box to keep in view, now and whenever the frame changes size.
    pub fn pin(self, rect: Option<Rect>) {
        self.pinned.set_value(rect);
        if let Some(rect) = rect {
            self.reveal(rect);
        }
    }

    pub fn grab(self, pointer_id: i32, at: Point) {
        self.pointers
            .update_value(|pointers| set_point(pointers, pointer_id, at));
    }

    /// One pointer pans. Two pointers pinch: the zoom follows their distance, the pan their middle.
    pub fn drag(self, pointer_id: i32, now: Point) {
        let mut pointers = self.pointers.get_value();
        let Some(last) = point_of(&pointers, pointer_id) else {
            return;
        };
        let before = span_of(&pointers);
        set_point(&mut pointers, pointer_id, now);
        let after = span_of(&pointers);
        self.pointers.set_value(pointers);
        if let (Some(before), Some(after)) = (before, after) {
            self.pinch(before, after);
            return;
        }
        self.pan_by(now.x - last.x, now.y - last.y);
    }

    pub fn release(self, pointer_id: i32) {
        self.pointers
            .update_value(|pointers| pointers.retain(|(id, _)| *id != pointer_id));
    }

    pub fn is_held(self) -> bool {
        self.pointers.with_value(|pointers| !pointers.is_empty())
    }

    /// A plain wheel pans. A zoom wheel zooms around the pointer.
    fn take_wheel(self, event: &WheelEvent) {
        let unit = wheel_unit_of(event);
        if !is_zoom_wheel(event) {
            let dx = -event.delta_x() * unit;
            let dy = -event.delta_y() * unit;
            self.pan_by(dx, dy);
            return;
        }
        let raw = event.delta_y() * unit;
        let delta = clamp(raw, -WHEEL_ZOOM_LIMIT, WHEEL_ZOOM_LIMIT);
        let factor = (-delta * WHEEL_ZOOM_RATE).exp();
        let client = Point {
            x: f64::from(event.client_x()),
            y: f64::from(event.client_y()),
        };
        let anchor = self.local_of(client);
        self.is_manual.set_value(true);
        let zoomed = self.zoomed_around(factor, anchor);
        self.apply(zoomed, false);
    }
}

/// The frame's resize observer and its wheel and scroll listeners, which stop when dropped.
struct FrameWatch {
    frame: HtmlDivElement,
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut(Array)>,
    on_wheel: Closure<dyn FnMut(Event)>,
    on_scroll: Closure<dyn FnMut(Event)>,
}

impl FrameWatch {
    fn start(frame: HtmlDivElement, view: CanvasView, is_measured: RwSignal<bool>) -> Option<Self> {
        let own: Element = frame.clone().into();
        let scope = frame.parent_element().unwrap_or(own);
        let mut has_measured = false;
        // The first fit is left to the canvas, which knows by then what it shows.
        let on_resize = Closure::<dyn FnMut(Array)>::new(move |_entries: Array| {
            let _ = is_measured.try_set(true);
            if has_measured {
                view.settle();
            }
            has_measured = true;
        });
        let on_wheel = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Some(wheel) = event.dyn_ref::<WheelEvent>() else {
                return;
            };
            let is_engaged = scope.matches(":focus-within").unwrap_or(false);
            let is_zoom = is_zoom_wheel(wheel);
            if !is_engaged && !is_zoom {
                return;
            }
            event.prevent_default();
            view.take_wheel(wheel);
        });
        let on_scroll = Closure::<dyn FnMut(Event)>::new(move |_: Event| view.absorb_scroll());
        let observer = ResizeObserver::new(on_resize.as_ref().unchecked_ref()).ok()?;
        observer.observe(&frame);
        let options = AddEventListenerOptions::new();
        options.set_passive(false);
        let wheel_callback = on_wheel.as_ref().unchecked_ref();
        let _ = frame.add_event_listener_with_callback_and_add_event_listener_options(
            "wheel",
            wheel_callback,
            &options,
        );
        let scroll_callback = on_scroll.as_ref().unchecked_ref();
        let _ = frame.add_event_listener_with_callback("scroll", scroll_callback);
        let watch = Self {
            frame,
            observer,
            _on_resize: on_resize,
            on_wheel,
            on_scroll,
        };
        Some(watch)
    }
}

impl Drop for FrameWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
        let wheel_callback = self.on_wheel.as_ref().unchecked_ref();
        let _ = self
            .frame
            .remove_event_listener_with_callback("wheel", wheel_callback);
        let scroll_callback = self.on_scroll.as_ref().unchecked_ref();
        let _ = self
            .frame
            .remove_event_listener_with_callback("scroll", scroll_callback);
    }
}

/// The frame and the plane of a canvas, with its view.
pub struct PanZoom {
    pub frame: NodeRef<Div>,
    pub plane: NodeRef<Div>,
    pub view: CanvasView,
    pub is_measured: Signal<bool>,
}

/// The frame and the plane of a canvas, with its view. Call it in the component that renders them,
/// before any effect that uses the view. A plain wheel pans only while the focus is inside the
/// parent of the frame, so a page scrolled past the canvas keeps scrolling. A pinch always zooms the
/// canvas under it, never the page.
pub fn use_pan_zoom() -> PanZoom {
    let frame = NodeRef::<Div>::new();
    let plane = NodeRef::<Div>::new();
    let first = Viewport {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };
    let view = CanvasView {
        frame,
        plane,
        viewport: StoredValue::new(first),
        content: StoredValue::new(NO_BOX),
        covered_share: StoredValue::new(0.0),
        pinned: StoredValue::new(None),
        is_manual: StoredValue::new(false),
        has_fitted: StoredValue::new(false),
        pointers: StoredValue::new(Vec::new()),
        percent: RwSignal::new(FULL_SIZE),
        changed: Trigger::new(),
    };
    let is_measured = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<FrameWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = frame.get() else {
            return;
        };
        let started = FrameWatch::start(element, view, is_measured);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    PanZoom {
        frame,
        plane,
        view,
        is_measured: is_measured.into(),
    }
}
