//! floating-ui 1.8.0's `autoUpdate` with Base UI's options: place the
//! positioner again when a scrolling ancestor of the anchor or of the
//! positioner scrolls or resizes, when the anchor or the positioner
//! changes size, and when the anchor moves on the page.
//!
//! Ported from floating-ui 1.8.0 (`@floating-ui/dom`), MIT License,
//! Copyright (c) 2021-present Floating UI contributors.
//! THIRD_PARTY_NOTICES.md holds the full notice.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use js_sys::{Array, Function, Reflect};
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    DomRect, Element, EventTarget, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, ResizeObserver, ResizeObserverEntry, Window,
};

use super::platform::Page;

const SCROLL: &str = "scroll";
const RESIZE: &str = "resize";
/// How long floating-ui waits before it watches an anchor out of view
/// again.
const HIDDEN_RETRY_MS: i32 = 1000;
/// The threshold it watches an anchor out of view with.
const HIDDEN_THRESHOLD: f64 = 1e-7;
/// The option that makes the document the observer's root.
const ROOT: &str = "root";

/// What an observer calls back with its entries.
type EntriesCallback = Closure<dyn FnMut(Array)>;

/// Places a positioner again while it lives; stops when dropped.
pub(super) struct AutoUpdate {
    listened: Vec<EventTarget>,
    listener: Closure<dyn Fn()>,
    resize_observer: Option<ResizeObserver>,
    _resized: Option<EntriesCallback>,
    reobserve_frame: Rc<Cell<Option<i32>>>,
    move_watch: Rc<MoveWatch>,
}

impl Drop for AutoUpdate {
    fn drop(&mut self) {
        let function: &Function = self.listener.as_ref().unchecked_ref();
        for target in &self.listened {
            let _ = target.remove_event_listener_with_callback(SCROLL, function);
            let _ = target.remove_event_listener_with_callback(RESIZE, function);
        }
        self.move_watch.stop();
        if let Some(observer) = &self.resize_observer {
            observer.disconnect();
        }
        let frame = self.reobserve_frame.take();
        cancel_frame(frame);
    }
}

/// Starts placing the positioner again on every change that can move it,
/// and places it once now.
pub(super) fn auto_update(
    anchor: &Element,
    positioner: &Element,
    update: Rc<dyn Fn()>,
) -> Option<AutoUpdate> {
    let page = Page::current()?;
    let mut listened = page.overflow_ancestors(anchor);
    let positioner_ancestors = page.overflow_ancestors(positioner);
    listened.extend(positioner_ancestors);
    let on_change = update.clone();
    let listener = Closure::<dyn Fn()>::new(move || on_change());
    let function: &Function = listener.as_ref().unchecked_ref();
    for target in &listened {
        let _ = target.add_event_listener_with_callback(SCROLL, function);
        let _ = target.add_event_listener_with_callback(RESIZE, function);
    }
    let move_watch = MoveWatch::start(anchor, page.window.clone(), update.clone());
    let reobserve_frame = Rc::new(Cell::new(None));
    let (resize_observer, resized) = watch_sizes(
        anchor,
        positioner,
        &page.window,
        &reobserve_frame,
        update.clone(),
    );
    update();
    let auto = AutoUpdate {
        listened,
        listener,
        resize_observer,
        _resized: resized,
        reobserve_frame,
        move_watch,
    };
    Some(auto)
}

type SizeWatch = (Option<ResizeObserver>, Option<EntriesCallback>);

/// A resize observer on the anchor and the positioner. When the anchor
/// resizes, the positioner is left out until the next frame, so the
/// change of size the placement makes does not count again.
fn watch_sizes(
    anchor: &Element,
    positioner: &Element,
    window: &Window,
    reobserve_frame: &Rc<Cell<Option<i32>>>,
    update: Rc<dyn Fn()>,
) -> SizeWatch {
    let observer_slot: Rc<RefCell<Option<ResizeObserver>>> = Rc::new(RefCell::new(None));
    let slot = observer_slot.clone();
    let anchor_element = anchor.clone();
    let floating = positioner.clone();
    let frame = reobserve_frame.clone();
    let frame_window = window.clone();
    let resized = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
        let first = entries.get(0);
        let entry = first.dyn_ref::<ResizeObserverEntry>();
        let is_anchor = entry.is_some_and(|found| found.target() == anchor_element);
        let observer = slot.borrow().clone();
        if let Some(observer) = observer.filter(|_| is_anchor) {
            observer.unobserve(&floating);
            let last = frame.take();
            cancel_frame(last);
            let next = observe_next_frame(&frame_window, observer, floating.clone());
            frame.set(next);
        }
        update();
    });
    let callback: &Function = resized.as_ref().unchecked_ref();
    let Ok(observer) = ResizeObserver::new(callback) else {
        return (None, None);
    };
    observer.observe(anchor);
    observer.observe(positioner);
    observer_slot.replace(Some(observer.clone()));
    (Some(observer), Some(resized))
}

fn observe_next_frame(window: &Window, observer: ResizeObserver, element: Element) -> Option<i32> {
    let callback = Closure::once_into_js(move || observer.observe(&element));
    let function: &Function = callback.unchecked_ref();
    window.request_animation_frame(function).ok()
}

fn cancel_frame(frame: Option<i32>) {
    let Some(id) = frame else {
        return;
    };
    let Some(window) = web_sys::window() else {
        return;
    };
    let _ = window.cancel_animation_frame(id);
}

/// floating-ui's `observeMove`: an intersection observer whose root
/// margin hugs the anchor, so any move of the anchor changes how much of
/// it shows.
pub(super) struct MoveWatch {
    anchor: Element,
    window: Window,
    on_move: Rc<dyn Fn()>,
    observer: RefCell<Option<IntersectionObserver>>,
    observed: RefCell<Option<EntriesCallback>>,
    timeout: Cell<Option<i32>>,
    retry: RefCell<Option<Closure<dyn FnMut()>>>,
    resize: RefCell<Option<Closure<dyn Fn()>>>,
}

impl MoveWatch {
    fn start(anchor: &Element, window: Window, on_move: Rc<dyn Fn()>) -> Rc<Self> {
        let watch = Rc::new(Self {
            anchor: anchor.clone(),
            window,
            on_move,
            observer: RefCell::new(None),
            observed: RefCell::new(None),
            timeout: Cell::new(None),
            retry: RefCell::new(None),
            resize: RefCell::new(None),
        });
        let weak = Rc::downgrade(&watch);
        let resize = Closure::<dyn Fn()>::new(move || refresh_from(&weak, true, 1.0));
        let function: &Function = resize.as_ref().unchecked_ref();
        let _ = watch
            .window
            .add_event_listener_with_callback(RESIZE, function);
        watch.resize.replace(Some(resize));
        watch.refresh(true, 1.0);
        watch
    }

    fn cleanup(&self) {
        let timeout = self.timeout.take();
        if let Some(id) = timeout {
            self.window.clear_timeout_with_handle(id);
        }
        let observer = self.observer.take();
        if let Some(observer) = observer {
            observer.disconnect();
        }
    }

    fn stop(&self) {
        let resize = self.resize.take();
        if let Some(resize) = &resize {
            let function: &Function = resize.as_ref().unchecked_ref();
            let _ = self
                .window
                .remove_event_listener_with_callback(RESIZE, function);
        }
        self.cleanup();
    }

    fn refresh(self: &Rc<Self>, skip: bool, threshold: f64) {
        self.cleanup();
        let rect = self.anchor.get_bounding_client_rect();
        if !skip {
            (self.on_move)();
        }
        let has_width = rect.width() != 0.0;
        let has_height = rect.height() != 0.0;
        let has_size = has_width && has_height;
        if !has_size {
            return;
        }
        let Some(document) = self.window.document() else {
            return;
        };
        let Some(html) = document.document_element() else {
            return;
        };
        let root_margin = root_margin_of(&rect, &html);
        let clamped = threshold.clamp(0.0, 1.0);
        let settled = settled_threshold(clamped);
        let init = observer_init(&root_margin, settled);
        let root_key = JsValue::from_str(ROOT);
        let _ = Reflect::set(&init, &root_key, &document);
        let weak = Rc::downgrade(self);
        let first_update = Cell::new(true);
        let observed = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
            let Some(watch) = weak.upgrade() else {
                return;
            };
            watch.observe(&entries, &rect, threshold, &first_update);
        });
        let callback: &Function = observed.as_ref().unchecked_ref();
        let created = IntersectionObserver::new_with_options(callback, &init);
        let observer = match created {
            Ok(observer) => observer,
            Err(_) => {
                let plain = observer_init(&root_margin, settled);
                let retried = IntersectionObserver::new_with_options(callback, &plain);
                let Ok(observer) = retried else {
                    return;
                };
                observer
            }
        };
        observer.observe(&self.anchor);
        self.observer.replace(Some(observer));
        self.observed.replace(Some(observed));
    }

    fn observe(
        self: &Rc<Self>,
        entries: &Array,
        rect: &DomRect,
        threshold: f64,
        first_update: &Cell<bool>,
    ) {
        let first = entries.get(0);
        let Some(entry) = first.dyn_ref::<IntersectionObserverEntry>() else {
            return;
        };
        let ratio = entry.intersection_ratio();
        let now = self.anchor.get_bounding_client_rect();
        let is_same = rects_are_equal(rect, &now);
        if !is_same {
            self.refresh(false, 1.0);
            return;
        }
        let is_threshold = ratio == threshold;
        if !is_threshold {
            let is_first = first_update.get();
            if !is_first {
                self.refresh(false, 1.0);
                return;
            }
            let is_hidden = ratio == 0.0;
            if is_hidden {
                self.retry_later();
            } else {
                self.refresh(false, ratio);
            }
        }
        first_update.set(false);
    }

    /// floating-ui waits a second before it watches an anchor out of view
    /// again, with the smallest threshold.
    fn retry_later(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let retry =
            Closure::<dyn FnMut()>::new(move || refresh_from(&weak, false, HIDDEN_THRESHOLD));
        let function: &Function = retry.as_ref().unchecked_ref();
        let set = self
            .window
            .set_timeout_with_callback_and_timeout_and_arguments_0(function, HIDDEN_RETRY_MS);
        self.timeout.set(set.ok());
        self.retry.replace(Some(retry));
    }
}

/// The options of the intersection observer that watches the anchor
/// move, without its root: older browsers take no document as the root.
fn observer_init(root_margin: &str, threshold: f64) -> IntersectionObserverInit {
    let init = IntersectionObserverInit::new();
    init.set_root_margin(root_margin);
    let threshold_value = JsValue::from_f64(threshold);
    init.set_threshold(&threshold_value);
    init
}

fn refresh_from(weak: &Weak<MoveWatch>, skip: bool, threshold: f64) {
    let Some(watch) = weak.upgrade() else {
        return;
    };
    watch.refresh(skip, threshold);
}

/// The root margin that leaves only the anchor's box in the root.
fn root_margin_of(rect: &DomRect, html: &Element) -> String {
    let client_width = f64::from(html.client_width());
    let client_height = f64::from(html.client_height());
    let inset_top = rect.top().floor();
    let inset_right = (client_width - (rect.left() + rect.width())).floor();
    let inset_bottom = (client_height - (rect.top() + rect.height())).floor();
    let inset_left = rect.left().floor();
    let top = integer_text(-inset_top);
    let right = integer_text(-inset_right);
    let bottom = integer_text(-inset_bottom);
    let left = integer_text(-inset_left);
    format!("{top}px {right}px {bottom}px {left}px")
}

/// A whole number as JavaScript prints it: 0 for -0.
fn integer_text(value: f64) -> String {
    let is_zero = value == 0.0;
    if is_zero {
        return "0".to_string();
    }
    format!("{value}")
}

/// floating-ui's `max(0, min(1, threshold)) || 1`.
fn settled_threshold(threshold: f64) -> f64 {
    let is_zero = threshold == 0.0;
    let is_nan = threshold.is_nan();
    let is_unusable = is_zero || is_nan;
    if is_unusable {
        return 1.0;
    }
    threshold
}

fn rects_are_equal(a: &DomRect, b: &DomRect) -> bool {
    let same_x = a.x() == b.x();
    let same_y = a.y() == b.y();
    let same_width = a.width() == b.width();
    let same_height = a.height() == b.height();
    same_x && same_y && same_width && same_height
}
