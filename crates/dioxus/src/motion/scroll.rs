//! Following a scroll in the page, as motion's `useScroll`, `useSpring` and
//! `useInView`. A script reads the scroll and draws what follows it, frame
//! by frame, since Dioxus desktop and mobile run Rust outside the webview.
//!
//! ```ignore
//! const SLIDE: &str = r#"
//! followScroll(container, () => {
//!   const progress = progressThrough(element, ['start end', 'end start']);
//!   element.style.transform = offsetTransform('translateY', 40 * progress);
//! });
//! "#;
//!
//! let page = use_page_script(&scroll_script(container_ref, SLIDE), |_: ()| {});
//! ```
//!
//! On top of what `use_page_script` gives, a body wrapped by
//! `scroll_script` may use `container` (the area, or `null` for the page)
//! and the functions of `scroll.js`. The inline style a script writes must
//! not change in Rust: Dioxus would write it over the script's.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::{Reveal, RevealPhase, ScrollOffset, SpringOptions};

use super::script::{PageScript, use_page_script};

const TOOLS: &str = include_str!("scroll.js");
/// Stops a script whose area has left the page, so it never follows the page
/// in its place.
const NEEDS_CONTAINER: &str = "if (!container) {\n  return;\n}\n";
/// Where the tools take the scrolling area.
const CONTAINER_SLOT: &str = "__CONTAINER__";
/// When a spring is done, unless its options say otherwise.
const REST_DELTA: f64 = 0.001;
const REST_SPEED: f64 = 0.01;

/// The number of the next scrolling area.
static NEXT_CONTAINER: AtomicU64 = AtomicU64::new(0);

fn next_container_number() -> u64 {
    NEXT_CONTAINER.fetch_add(1, Ordering::Relaxed)
}

/// A scrolling area that a component follows instead of the page: write
/// `"data-ndekoui-scroll": area.mark()` on it and hand its `onmounted`
/// event to `on_mounted`. It must not be `position: static`.
#[derive(Clone, Copy, PartialEq)]
pub struct ScrollContainer {
    number: u64,
    is_mounted: Signal<bool>,
}

impl ScrollContainer {
    /// The value of the area's `data-ndekoui-scroll` attribute. It comes
    /// once the area has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let mark = self.number.to_string();
        Some(mark)
    }

    /// Give it the area's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// A scrolling area to hand to the components that follow it.
pub fn use_scroll_container() -> ScrollContainer {
    let number = use_hook(next_container_number);
    let is_mounted = use_signal(|| false);
    ScrollContainer { number, is_mounted }
}

/// `body` with the scroll tools, on `container` or on the page without one.
/// It is empty while the container is not in the page yet.
pub fn scroll_script(container: Option<ScrollContainer>, body: &str) -> String {
    let Some(container) = container else {
        let tools = TOOLS.replace(CONTAINER_SLOT, "null");
        return format!("{tools}{body}");
    };
    let Some(mark) = container.mark() else {
        return String::new();
    };
    let found = format!("document.querySelector('[data-ndekoui-scroll=\"{mark}\"]')");
    let tools = TOOLS.replace(CONTAINER_SLOT, &found);
    format!("{tools}{NEEDS_CONTAINER}{body}")
}

/// An offset as the scripts take it: `["start end","end start"]`.
pub fn offset_literal(offset: ScrollOffset) -> String {
    format!("{offset:?}")
}

/// A spring as the scripts take it.
pub fn spring_literal(options: &SpringOptions) -> String {
    let [stiffness, damping, mass] = options.physics();
    let rest_delta = options.rest_delta.unwrap_or(REST_DELTA);
    let rest_speed = options.rest_speed.unwrap_or(REST_SPEED);
    format!(
        "{{ stiffness: {stiffness}, damping: {damping}, mass: {mass}, restDelta: {rest_delta}, restSpeed: {rest_speed} }}"
    )
}

/// When an element counts as in view, as motion's `useInView` takes it.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct InViewOptions {
    /// The area that shows the element: the window when there is none.
    pub root: Option<ScrollContainer>,
    /// Grows or shrinks that area, as `"0px 0px -200px 0px"`.
    pub margin: Option<&'static str>,
    /// The share of the element that must show, from 0 (any part of it) to 1.
    pub amount: f64,
    /// Stays in view for good once it has been.
    pub once: bool,
}

/// An element watched as it comes into view: write
/// `"data-ndekoui-script": view.mark()` on it and hand its `onmounted`
/// event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct ElementInView {
    page: PageScript,
    is_in_view: Signal<bool>,
}

impl ElementInView {
    /// The value of the element's `data-ndekoui-script` attribute.
    pub fn mark(&self) -> Option<String> {
        self.page.mark()
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, event: MountedEvent) {
        self.page.on_mounted(event);
    }

    /// Whether the element is in view: `false` until it first shows, as on
    /// the server.
    pub fn is_in_view(&self) -> bool {
        let is_in_view = self.is_in_view;
        is_in_view()
    }
}

/// Watches an element as `options` says. Call it on every render.
pub fn use_in_view_within(options: InViewOptions) -> ElementInView {
    let mut is_in_view = use_signal(|| false);
    let margin = options.margin.unwrap_or("0px");
    let amount = options.amount;
    let once = options.once;
    let body = format!(
        "watchView(element, {{ root: container, margin: {margin:?}, amount: {amount}, once: {once} }}, (isInView) => dioxus.send(isInView));"
    );
    let source = scroll_script(options.root, &body);
    let page = use_page_script(&source, move |shows: bool| is_in_view.set(shows));
    ElementInView { page, is_in_view }
}

/// The inline style of an element that moves between the two looks of
/// `reveal` as `is_visible` changes. It starts hidden, without moving. Call
/// it on every render.
pub fn use_reveal(reveal: &Reveal, is_visible: bool) -> String {
    let mut phase = use_hook(|| CopyValue::new(RevealPhase::default()));
    let last = *phase.peek();
    let next = last.next(is_visible);
    if next != last {
        phase.set(next);
    }
    reveal.style(next)
}
