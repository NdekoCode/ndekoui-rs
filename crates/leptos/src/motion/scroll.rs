//! Following a scroll, as motion's `useScroll` and `useSpring`: the
//! position of the page or of a scrolling area, the progress of an element
//! through it, and a value that follows another on a spring.
//!
//! ```ignore
//! let target = ElementNode::new();
//! let progress = use_scroll_progress(target, container_ref, ["start end", "end start"]);
//! view! { <div node_ref=target style=move || offset_transform("translateY", progress.get()) /> }
//! ```
//!
//! Each hook reads the page once a frame at most, and only after a scroll or
//! a change of size.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::Reflect;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{
    MeasuredSize, ScrollAxis, ScrollOffset, SpringFollow, SpringOptions, scrolled_share,
};
use web_sys::{Element, EventTarget, HtmlElement, ResizeObserver};

use super::frame_loop::{FrameLoop, clock_now};
use crate::listener::{Listener, Phase};

/// A listener that never cancels its event.
const PASSIVE: Phase = Phase {
    capture: false,
    passive: true,
};

/// An element of any tag, for a hook that reads it: hand it to the
/// element's `node_ref`.
#[derive(Clone, Copy)]
pub struct ElementNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl ElementNode {
    pub fn new() -> Self {
        Self {
            element: RwSignal::new_local(None),
        }
    }

    /// The element, once it is in the page.
    pub fn get(&self) -> Option<Element> {
        self.element.get()
    }
}

impl Default for ElementNode {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: ElementType> NodeRefContainer<E> for ElementNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// Where the page, or a scrolling area, is scrolled to. Each value is 0
/// until the page is read, as on the server.
#[derive(Clone, Copy)]
pub struct ScrollPosition {
    y: RwSignal<f64>,
    x_progress: RwSignal<f64>,
    y_progress: RwSignal<f64>,
}

impl ScrollPosition {
    /// How far it has scrolled down, in pixels.
    pub fn y(&self) -> Signal<f64> {
        self.y.into()
    }

    /// From 0 to 1, how far it has scrolled sideways.
    pub fn x_progress(&self) -> Signal<f64> {
        self.x_progress.into()
    }

    /// From 0 to 1, how far it has scrolled down.
    pub fn y_progress(&self) -> Signal<f64> {
        self.y_progress.into()
    }
}

/// Follows the scroll of `container`, or of the page without one, as
/// motion's `useScroll({ container })`.
pub fn use_scroll(container: Option<NodeRef<Div>>) -> ScrollPosition {
    let position = ScrollPosition {
        y: RwSignal::new(0.0),
        x_progress: RwSignal::new(0.0),
        y_progress: RwSignal::new(0.0),
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(scroller) = scroller_of(container) else {
            return;
        };
        let watch =
            ScrollWatch::start(&scroller, move |scroller| read_position(scroller, position));
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
    });
    position
}

/// From 0 to 1, how far `target` has gone down `container`, or the page
/// without one, between the two points of `offset`, as motion's
/// `useScroll({ target, container, offset })` gives `scrollYProgress`. The
/// container must not be `position: static`.
pub fn use_scroll_progress(
    target: ElementNode,
    container: Option<NodeRef<Div>>,
    offset: ScrollOffset,
) -> Signal<f64> {
    let progress = RwSignal::new(0.0);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(scroller) = scroller_of(container) else {
            return;
        };
        let Some(target) = target.get() else {
            return;
        };
        let watch = ScrollWatch::start(&scroller, move |scroller| {
            let next = progress_of(scroller, &target, offset);
            update(progress, next);
        });
        StoredValue::new_local(watch);
    });
    progress.into()
}

/// A value that follows `source` on a spring, as motion's `useSpring`.
pub fn use_spring(source: Signal<f64>, options: SpringOptions) -> Signal<f64> {
    let first = source.get_untracked();
    let value = RwSignal::new(first);
    let follow = Rc::new(RefCell::new(SpringFollow::new(first, options)));
    let ticking = Rc::clone(&follow);
    let frames = FrameLoop::new(move |now, _| {
        let mut follow = ticking.borrow_mut();
        let next = follow.tick(now);
        update(value, next);
        follow.is_moving()
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let target = source.get();
        let mut follow = follow.borrow_mut();
        follow.aim(target, clock_now());
        if follow.is_moving() {
            frames.start();
        }
    });
    value.into()
}

fn update(signal: RwSignal<f64>, next: f64) {
    let current = signal.try_get_untracked();
    let is_same = current == Some(next);
    if is_same {
        return;
    }
    signal.try_set(next);
}

/// The element that scrolls: the page's own without a container, and `None`
/// while the container is not in the page yet.
fn scroller_of(container: Option<NodeRef<Div>>) -> Option<Element> {
    let Some(container) = container else {
        return document().scrolling_element();
    };
    let element = container.get()?;
    Some(element.into())
}

/// Whether the page itself scrolls `scroller`.
fn is_page(scroller: &Element) -> bool {
    let page = document().scrolling_element();
    page.as_ref() == Some(scroller)
}

/// Reads a scroller after each of its scrolls and changes of size, once a
/// frame at most, and once at the start. Dropping it stops it.
struct ScrollWatch {
    _frames: FrameLoop,
    _listeners: [Listener; 2],
    _size: Option<SizeWatch>,
}

impl ScrollWatch {
    fn start(scroller: &Element, mut read: impl FnMut(&Element) + 'static) -> Self {
        let measured = scroller.clone();
        let frames = FrameLoop::new(move |_, _| {
            read(&measured);
            false
        });
        let window: EventTarget = window().into();
        let scrolls_page = is_page(scroller);
        let source = event_source_of(scroller, scrolls_page);
        let on_scroll = frames.clone();
        let on_resize = frames.clone();
        let listeners = [
            Listener::new(&source, "scroll", PASSIVE, move |_| on_scroll.start()),
            Listener::new(&window, "resize", PASSIVE, move |_| on_resize.start()),
        ];
        let mut size = None;
        if !scrolls_page {
            size = SizeWatch::start(scroller, frames.clone());
        }
        frames.start();
        Self {
            _frames: frames,
            _listeners: listeners,
            _size: size,
        }
    }
}

/// What the scroll events of a scroller reach: the page's go to the window.
fn event_source_of(scroller: &Element, scrolls_page: bool) -> EventTarget {
    if scrolls_page {
        return window().into();
    }
    scroller.clone().into()
}

/// Starts a frame each time an element's size changes, until dropped.
struct SizeWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut()>,
}

impl SizeWatch {
    fn start(element: &Element, frames: FrameLoop) -> Option<Self> {
        let on_resize = Closure::<dyn FnMut()>::new(move || frames.start());
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(element);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for SizeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn read_position(scroller: &Element, position: ScrollPosition) {
    let scroll_height = f64::from(scroller.scroll_height());
    let client_height = f64::from(scroller.client_height());
    let scroll_width = f64::from(scroller.scroll_width());
    let client_width = f64::from(scroller.client_width());
    let top = number_of(scroller, "scrollTop");
    let left = distance_from_start(scroller);
    let y_progress = scrolled_share(top, scroll_height - client_height);
    let x_progress = scrolled_share(left, scroll_width - client_width);
    update(position.y, top);
    update(position.y_progress, y_progress);
    update(position.x_progress, x_progress);
}

/// How far a scroller has gone sideways from where its lines start. One
/// that reads right to left counts its `scrollLeft` down from 0.
fn distance_from_start(scroller: &Element) -> f64 {
    let left = number_of(scroller, "scrollLeft");
    let style = window().get_computed_style(scroller);
    let Ok(Some(style)) = style else {
        return left;
    };
    let direction = style.get_property_value("direction");
    let is_right_to_left = direction.is_ok_and(|direction| direction == "rtl");
    if is_right_to_left {
        return -left;
    }
    left
}

fn progress_of(scroller: &Element, target: &Element, offset: ScrollOffset) -> f64 {
    let axis = ScrollAxis {
        current: number_of(scroller, "scrollTop"),
        container_length: f64::from(scroller.client_height()),
        target_length: f64::from(target.client_height()),
        target_inset: inset_of(target, scroller),
    };
    axis.progress(offset, viewport_size())
}

/// How far down the scroller's content the target starts, from its offset
/// parents, so the transforms that move it do not count.
fn inset_of(target: &Element, scroller: &Element) -> f64 {
    let mut inset = 0;
    let mut current = Some(target.clone());
    while let Some(element) = current {
        let has_arrived = &element == scroller;
        if has_arrived {
            break;
        }
        let Some(html) = element.dyn_ref::<HtmlElement>() else {
            break;
        };
        inset += html.offset_top();
        current = html.offset_parent();
    }
    f64::from(inset)
}

fn viewport_size() -> MeasuredSize {
    let root = document().document_element();
    let Some(root) = root else {
        return MeasuredSize {
            width: 0.0,
            height: 0.0,
        };
    };
    MeasuredSize {
        width: f64::from(root.client_width()),
        height: f64::from(root.client_height()),
    }
}

/// A property of an element with its decimals, which the bindings drop from
/// `scrollTop` and `scrollLeft`.
fn number_of(element: &Element, name: &str) -> f64 {
    let key = JsValue::from_str(name);
    let found = Reflect::get(element, &key);
    let number = found.ok().and_then(|value| value.as_f64());
    number.unwrap_or_default()
}
