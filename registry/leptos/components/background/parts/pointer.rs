//! Where a pointer falls inside a host, followed from the window.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Element, Event, HtmlElement, PointerEvent};

use super::math::Point;

const TOUCH: &str = "touch";
const POINTER_LEAVE: &str = "pointerleave";

/// Where a point of the window falls inside `host`, in the pixels of its
/// own box, or `None` when it falls outside. A host that an ancestor
/// scales still answers in its own pixels.
pub fn place_in(host: &HtmlElement, client_x: f64, client_y: f64) -> Option<Point> {
    let rect = host.get_bounding_client_rect();
    let width = rect.width();
    let height = rect.height();
    let is_flat = width == 0.0;
    let is_thin = height == 0.0;
    if is_flat || is_thin {
        return None;
    }
    let is_inside_x = client_x >= rect.left() && client_x <= rect.right();
    let is_inside_y = client_y >= rect.top() && client_y <= rect.bottom();
    let is_inside = is_inside_x && is_inside_y;
    if !is_inside {
        return None;
    }
    let scale_x = f64::from(host.offset_width()) / width;
    let scale_y = f64::from(host.offset_height()) / height;
    let offset_x = client_x - rect.left();
    let offset_y = client_y - rect.top();
    let x = offset_x * scale_x;
    let y = offset_y * scale_y;
    Some(Point { x, y })
}

/// Where the centre of `element` falls inside `host`, or `None` when it
/// falls outside.
pub fn centre_in(host: &HtmlElement, element: &Element) -> Option<Point> {
    let rect = element.get_bounding_client_rect();
    let half_width = rect.width() / 2.0;
    let half_height = rect.height() / 2.0;
    let centre_x = rect.left() + half_width;
    let centre_y = rect.top() + half_height;
    place_in(host, centre_x, centre_y)
}

/// What a pointer watch calls: the place inside the host on a move, and
/// once when the pointer goes out of it.
pub struct PointerHandlers {
    pub on_move: Box<dyn Fn(f64, f64)>,
    pub on_leave: Box<dyn Fn()>,
}

struct Tracked {
    host: HtmlElement,
    client_x: f64,
    client_y: f64,
    frame: Option<AnimationFrameRequestHandle>,
    is_over: bool,
    handlers: PointerHandlers,
}

type SharedTracked = Rc<RefCell<Tracked>>;

/// Follows a pointer that can hover, from the window: content laid over a
/// background takes the pointer events of its own box, so a listener on
/// the background would go blind under a headline. The place is read once
/// a frame at most, and only on a frame where the pointer moved. Dropping
/// the watch, or `stop`, ends it and lets go of a pointer that was still
/// over the host.
pub struct PointerWatch {
    tracked: SharedTracked,
    on_move: Option<WindowListenerHandle>,
    on_gone: Closure<dyn Fn(Event)>,
}

impl PointerWatch {
    /// Starts following the pointer over `host`.
    pub fn start(host: HtmlElement, handlers: PointerHandlers) -> Self {
        let tracked = Tracked {
            host,
            client_x: 0.0,
            client_y: 0.0,
            frame: None,
            is_over: false,
            handlers,
        };
        let tracked = Rc::new(RefCell::new(tracked));
        let moved = tracked.clone();
        let on_move = window_event_listener(ev::pointermove, move |event| {
            pointer_moved(&moved, &event);
        });
        let gone = tracked.clone();
        let on_gone = Closure::<dyn Fn(Event)>::new(move |_event: Event| {
            pointer_gone(&gone);
        });
        let root = document().document_element();
        if let Some(root) = &root {
            let callback = on_gone.as_ref().unchecked_ref();
            let _ = root.add_event_listener_with_callback(POINTER_LEAVE, callback);
        }
        Self {
            tracked,
            on_move: Some(on_move),
            on_gone,
        }
    }
}

impl Drop for PointerWatch {
    fn drop(&mut self) {
        let on_move = self.on_move.take();
        if let Some(on_move) = on_move {
            on_move.remove();
        }
        let root = document().document_element();
        if let Some(root) = &root {
            let callback = self.on_gone.as_ref().unchecked_ref();
            let _ = root.remove_event_listener_with_callback(POINTER_LEAVE, callback);
        }
        pointer_gone(&self.tracked);
    }
}

fn pointer_moved(tracked: &SharedTracked, event: &PointerEvent) {
    let is_touch = event.pointer_type() == TOUCH;
    if is_touch {
        return;
    }
    let mut state = tracked.borrow_mut();
    state.client_x = f64::from(event.client_x());
    state.client_y = f64::from(event.client_y());
    let is_read_coming = state.frame.is_some();
    if is_read_coming {
        return;
    }
    let reader = tracked.clone();
    let requested = request_animation_frame_with_handle(move || read(&reader));
    state.frame = requested.ok();
}

fn read(tracked: &SharedTracked) {
    let mut state = tracked.borrow_mut();
    state.frame = None;
    let place = place_in(&state.host, state.client_x, state.client_y);
    let Some(place) = place else {
        drop(state);
        leave(tracked);
        return;
    };
    state.is_over = true;
    drop(state);
    let state = tracked.borrow();
    (state.handlers.on_move)(place.x, place.y);
}

fn pointer_gone(tracked: &SharedTracked) {
    let mut state = tracked.borrow_mut();
    let frame = state.frame.take();
    drop(state);
    if let Some(frame) = frame {
        frame.cancel();
    }
    leave(tracked);
}

fn leave(tracked: &SharedTracked) {
    let mut state = tracked.borrow_mut();
    if !state.is_over {
        return;
    }
    state.is_over = false;
    drop(state);
    let state = tracked.borrow();
    (state.handlers.on_leave)();
}
