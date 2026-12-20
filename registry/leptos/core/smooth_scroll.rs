use std::cell::Cell;
use std::rc::Rc;

use leptos::html::Div;
use leptos::leptos_dom::helpers::{
    AnimationFrameRequestHandle, request_animation_frame_with_handle,
};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys;
use leptos::web_sys::{
    AddEventListenerOptions, Element, EventTarget, ScrollBehavior, ScrollToOptions, WheelEvent,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const DEFAULT_LERP: f64 = 0.12;

const MIN_LERP: f64 = 0.01;

/// What one line of a wheel counts for, in pixels.
const LINE_HEIGHT: f64 = 100.0 / 3.0;

const REFERENCE_FRAME_MS: f64 = 1000.0 / 60.0;

const SETTLED_DISTANCE: f64 = 0.5;

const OWN_WRITE_TOLERANCE: f64 = 1.5;

/// An element that carries it keeps the browser's own wheel.
const IGNORE_ATTRIBUTE: &str = "data-smooth-scroll-ignore";

/// The page, or a scrolling area.
struct Scroller {
    /// The element that scrolls: the page's root for the page.
    element: Element,
    is_page: bool,
}

impl Scroller {
    /// `None` while the area is not in the page.
    fn find(container: Option<NodeRef<Div>>) -> Option<Self> {
        let Some(container) = container else {
            let element = document().document_element()?;
            return Some(Self {
                element,
                is_page: true,
            });
        };
        let element = container.get()?;
        Some(Self {
            element: element.into(),
            is_page: false,
        })
    }

    fn event_target(&self) -> EventTarget {
        if self.is_page {
            return window().into();
        }
        self.element.clone().into()
    }

    fn read(&self) -> f64 {
        if self.is_page {
            return window().scroll_y().unwrap_or_default();
        }
        f64::from(self.element.scroll_top())
    }

    fn max(&self) -> f64 {
        let room = self.element.scroll_height() - self.element.client_height();
        f64::from(room)
    }

    fn is_locked(&self) -> bool {
        let is_element_locked = hides_overflow(&self.element);
        if !self.is_page {
            return is_element_locked;
        }
        let body = document().body();
        let is_body_locked = body.is_some_and(|body| hides_overflow(&body));
        is_element_locked || is_body_locked
    }

    fn write(&self, top: f64) {
        let options = ScrollToOptions::new();
        options.set_top(top);
        options.set_behavior(ScrollBehavior::Instant);
        if self.is_page {
            window().scroll_to_with_scroll_to_options(&options);
            return;
        }
        self.element.scroll_to_with_scroll_to_options(&options);
    }
}

fn overflow_y_of(element: &Element) -> String {
    let style = window().get_computed_style(element);
    let Ok(Some(style)) = style else {
        return String::new();
    };
    let overflow = style.get_property_value("overflow-y");
    overflow.unwrap_or_default()
}

fn hides_overflow(element: &Element) -> bool {
    let overflow = overflow_y_of(element);
    matches!(overflow.as_str(), "hidden" | "clip")
}

fn pixel_delta_of(event: &WheelEvent, scroller: &Scroller) -> f64 {
    match event.delta_mode() {
        WheelEvent::DOM_DELTA_LINE => event.delta_y() * LINE_HEIGHT,
        WheelEvent::DOM_DELTA_PAGE => {
            let page_height = f64::from(scroller.element.client_height());
            event.delta_y() * page_height
        }
        _ => event.delta_y(),
    }
}

/// Whether an element inside the scroller takes the wheel itself.
fn owns_wheel(element: &Element, delta: f64) -> bool {
    if element.has_attribute(IGNORE_ATTRIBUTE) {
        return true;
    }
    let room = element.scroll_height() - element.client_height();
    if room <= 0 {
        return false;
    }
    let overflow = overflow_y_of(element);
    let is_scrollable = matches!(overflow.as_str(), "auto" | "scroll");
    if !is_scrollable {
        return false;
    }
    if delta < 0.0 {
        return element.scroll_top() > 0;
    }
    let last_position = room - 1;
    element.scroll_top() < last_position
}

fn is_inside_own_scroller(start: Option<EventTarget>, boundary: &Element, delta: f64) -> bool {
    let mut node = start.and_then(|start| start.dyn_into::<Element>().ok());
    while let Some(element) = node {
        let has_arrived = &element == boundary;
        if has_arrived {
            return false;
        }
        if owns_wheel(&element, delta) {
            return true;
        }
        node = element.parent_element();
    }
    false
}

fn is_gesture_for_browser(event: &WheelEvent) -> bool {
    let is_horizontal = event.delta_x().abs() > event.delta_y().abs();
    let is_pinch_zoom = event.ctrl_key();
    let is_sideways = event.shift_key();
    let is_empty = event.delta_y() == 0.0;
    let is_handled = event.default_prevented();
    is_horizontal || is_pinch_zoom || is_sideways || is_empty || is_handled
}

/// The way of a scroller to where the wheel sends it.
struct Glide {
    scroller: Scroller,
    kept_per_frame: f64,
    current: Cell<f64>,
    target: Cell<f64>,
    last_written: Cell<f64>,
    last_frame_at: Cell<Option<f64>>,
    pending: Cell<Option<AnimationFrameRequestHandle>>,
}

impl Glide {
    fn new(scroller: Scroller, lerp: f64) -> Self {
        let easing = lerp.clamp(MIN_LERP, 1.0);
        let position = scroller.read();
        Self {
            scroller,
            kept_per_frame: 1.0 - easing,
            current: Cell::new(position),
            target: Cell::new(position),
            last_written: Cell::new(position),
            last_frame_at: Cell::new(None),
            pending: Cell::new(None),
        }
    }

    fn stop(&self) {
        if let Some(pending) = self.pending.take() {
            pending.cancel();
        }
    }

    /// How long the frame counts for, in milliseconds.
    fn elapsed(&self) -> f64 {
        let performance = window().performance();
        let now = performance.map(|clock| clock.now()).unwrap_or_default();
        let last = self.last_frame_at.replace(Some(now));
        let Some(last) = last else {
            return REFERENCE_FRAME_MS;
        };
        now - last
    }

    fn step(self: &Rc<Self>) {
        self.pending.set(None);
        let frames = self.elapsed() / REFERENCE_FRAME_MS;
        let kept = self.kept_per_frame.powf(frames);
        let factor = 1.0 - kept;
        let highest = self.scroller.max().max(0.0);
        let target = self.target.get().clamp(0.0, highest);
        self.target.set(target);
        let gap = target - self.current.get();
        let mut current = self.current.get() + gap * factor;
        let remaining = (target - current).abs();
        let is_settled = remaining < SETTLED_DISTANCE;
        if is_settled {
            current = target;
        }
        self.current.set(current);
        self.last_written.set(current);
        self.scroller.write(current);
        if !is_settled {
            self.request_step();
        }
    }

    fn request_step(self: &Rc<Self>) {
        let glide = Rc::clone(self);
        let requested = request_animation_frame_with_handle(move || glide.step());
        self.pending.set(requested.ok());
    }

    fn on_wheel(self: &Rc<Self>, event: &WheelEvent) {
        if is_gesture_for_browser(event) {
            return;
        }
        if self.scroller.is_locked() {
            return;
        }
        let delta = pixel_delta_of(event, &self.scroller);
        if is_inside_own_scroller(event.target(), &self.scroller.element, delta) {
            return;
        }
        let is_animating = self.pending.get().is_some();
        if !is_animating {
            let position = self.scroller.read();
            self.current.set(position);
            self.target.set(position);
        }
        // At an edge with nothing left to finish, the wheel goes back to
        // the browser: it chains to the page around a scrolling area, and
        // keeps the overscroll bounce of the page.
        let highest = self.scroller.max().max(0.0);
        let target = self.target.get();
        let pushes_past_top = delta < 0.0 && target <= 0.0;
        let pushes_past_bottom = delta > 0.0 && target >= highest;
        let pushes_past_edge = pushes_past_top || pushes_past_bottom;
        if pushes_past_edge && !is_animating {
            return;
        }
        event.prevent_default();
        let next_target = target + delta;
        self.target.set(next_target.clamp(0.0, highest));
        if !is_animating {
            self.last_frame_at.set(None);
            self.request_step();
        }
    }

    /// Keyboard, scrollbar, anchors, focus and find in page scroll
    /// natively: when the position moves without us, the smoothing stops
    /// and starts again from there.
    fn on_scroll(&self) {
        let position = self.scroller.read();
        let drift = (position - self.last_written.get()).abs();
        if drift <= OWN_WRITE_TOLERANCE {
            return;
        }
        self.stop();
        self.current.set(position);
        self.target.set(position);
        self.last_written.set(position);
    }
}

/// The smoothing of a scroller, until it is dropped.
struct SmoothWheel {
    glide: Rc<Glide>,
    target: EventTarget,
    on_wheel: Closure<dyn FnMut(WheelEvent)>,
    on_scroll: Closure<dyn FnMut()>,
}

impl SmoothWheel {
    fn attach(scroller: Scroller, lerp: f64) -> Self {
        let target = scroller.event_target();
        let glide = Rc::new(Glide::new(scroller, lerp));
        let wheeled = Rc::clone(&glide);
        let on_wheel = Closure::<dyn FnMut(WheelEvent)>::new(move |event: WheelEvent| {
            wheeled.on_wheel(&event);
        });
        let scrolled = Rc::clone(&glide);
        let on_scroll = Closure::<dyn FnMut()>::new(move || scrolled.on_scroll());
        // The wheel listener cannot be passive: taking over the wheel means
        // cancelling its default.
        listen(&target, "wheel", on_wheel.as_ref().unchecked_ref(), false);
        listen(&target, "scroll", on_scroll.as_ref().unchecked_ref(), true);
        Self {
            glide,
            target,
            on_wheel,
            on_scroll,
        }
    }
}

impl Drop for SmoothWheel {
    fn drop(&mut self) {
        self.glide.stop();
        let on_wheel = self.on_wheel.as_ref().unchecked_ref();
        let _ = self
            .target
            .remove_event_listener_with_callback("wheel", on_wheel);
        let on_scroll = self.on_scroll.as_ref().unchecked_ref();
        let _ = self
            .target
            .remove_event_listener_with_callback("scroll", on_scroll);
    }
}

fn listen(target: &EventTarget, kind: &str, callback: &js_sys::Function, is_passive: bool) {
    let options = AddEventListenerOptions::new();
    options.set_passive(is_passive);
    let _ = target
        .add_event_listener_with_callback_and_add_event_listener_options(kind, callback, &options);
}

/// What `use_smooth_scroll` takes.
#[derive(Clone, Copy)]
pub struct SmoothScrollOptions {
    /// The scrolling area to smooth, instead of the page.
    pub container: Option<NodeRef<Div>>,
    /// The share of the way left that each frame covers, from 0.01 to 1.
    pub lerp: f64,
    /// Whether the wheel is smoothed.
    pub enabled: Signal<bool>,
}

/// Smooths the wheel of the page, or of a scrolling area. Touch, the
/// keyboard and the scrollbar stay native, and so does everything under
/// reduced motion.
pub fn use_smooth_scroll(options: SmoothScrollOptions) {
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_enabled = options.enabled.get();
        let reduces_motion = should_reduce_motion.get();
        if !is_enabled || reduces_motion {
            return;
        }
        let Some(scroller) = Scroller::find(options.container) else {
            return;
        };
        let wheel = SmoothWheel::attach(scroller, options.lerp);
        // Owned by this run of the effect, so the listeners go away when
        // the effect runs again or goes away.
        StoredValue::new_local(wheel);
    });
}

/// A scrolling area whose wheel glides. An element inside that scrolls, or
/// that carries `data-smooth-scroll-ignore`, keeps its own.
#[component]
pub fn SmoothScroll(
    children: Children,
    /// Smooths the page instead of an area of its own.
    #[prop(optional)]
    root: bool,
    /// The share of the way left that each frame covers, from 0.01 to 1.
    #[prop(default = DEFAULT_LERP)]
    lerp: f64,
    /// Whether the wheel is smoothed.
    #[prop(into, default = Signal::stored(true))]
    enabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let area = NodeRef::<Div>::new();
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
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[area_class, &caller_class])
    };

    view! {
        <div node_ref=area class=root_class>
            {children()}
        </div>
    }
}
