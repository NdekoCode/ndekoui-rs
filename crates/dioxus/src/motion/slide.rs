//! Slides the children of an element to their new places when its layout
//! changes, as motion's `layout='position'` with a `layoutDependency` does.
//!
//! ```ignore
//! let slide = use_layout_slide();
//! // While rendering, before a list that pops its leaving rows:
//! slide.follow(&layout, &transition, should_reduce_motion);
//! rsx! {
//!     span {
//!         "data-ndekoui-slide": slide.mark(),
//!         onmounted: move |event| slide.on_mounted(event),
//!         ...
//!     }
//! }
//! ```
//!
//! While the component renders a new layout, a script measures the
//! children where they stand: Dioxus web runs the script at once and writes
//! the render to the page after it. In the next animation frame, once the
//! page has changed, each child still in the flow starts where it stood and
//! slides to its new place with the Web Animations API, so its inline style
//! stays the render's. A child that just came in, or one popped out of the
//! flow while it leaves, does not slide. A slide caught by the next one
//! restarts from where it was drawn. The script follows the rules of
//! `travel_start` in `ndekoui-core` for a box that keeps its new size.
//!
//! Elements spread over several lists slide together as the items of one
//! slide, as motion's `layout='position'` elements in a `LayoutGroup`: each
//! writes `"data-ndekoui-slide-item": slide.mark()`, hands its `onmounted`
//! event to `on_mounted`, and slides on its own from where the page drew
//! it. Give no item a parent that slides too.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::Transition;

/// Where the script takes the mark of the element whose children slide.
const MARK_SLOT: &str = "__MARK__";
/// Where the script takes the slide's length, in milliseconds.
const DURATION_SLOT: &str = "__DURATION__";
/// Where the script takes the slide's timing function.
const EASING_SLOT: &str = "__EASING__";
/// Where the script takes the timing function for engines without
/// `linear()`, or nothing.
const FALLBACK_SLOT: &str = "__FALLBACK__";

/// Measures the children of the element marked `__MARK__` and the items
/// marked with it, then slides them to their new places once the page has
/// changed.
const SLIDE_ON_CHANGE: &str = r#"
const container = document.querySelector(`[data-ndekoui-slide="__MARK__"]`);
const items = document.querySelectorAll(`[data-ndekoui-slide-item="__MARK__"]`);
const elements = [];
if (container) {
  elements.push(...container.children);
}
elements.push(...items);
const boxOf = (element) => {
  const rect = element.getBoundingClientRect();
  const left = rect.left + window.scrollX;
  const top = rect.top + window.scrollY;
  return { left, top, width: rect.width, height: rect.height };
};
const measured = [];
for (const element of elements) {
  const drawn = boxOf(element);
  measured.push([element, drawn]);
}
const settledMove = (distance) => {
  const magnitude = Math.abs(distance);
  const isNear = magnitude <= 0.01;
  const isUnknown = Number.isNaN(distance);
  if (isNear || isUnknown) {
    return 0;
  }
  return distance;
};
const play = (element, keyframes, easing) => {
  if (!easing) {
    return false;
  }
  const options = { duration: __DURATION__, easing, id: "ndekoui-slide" };
  try {
    element.animate(keyframes, options);
    return true;
  } catch {
    return false;
  }
};
requestAnimationFrame(() => {
  for (const [element, last] of measured) {
    if (!element.isConnected) {
      continue;
    }
    const position = getComputedStyle(element).position;
    if (position === "absolute") {
      continue;
    }
    // A drag keeps the element it holds under the pointer.
    const isHeld = element.hasAttribute("data-ndekoui-drag-held");
    if (isHeld) {
      continue;
    }
    for (const animation of element.getAnimations()) {
      if (animation.id === "ndekoui-slide") {
        animation.cancel();
      }
    }
    const current = boxOf(element);
    const hasWidth = current.width > 0;
    const hasHeight = current.height > 0;
    const hasSize = hasWidth && hasHeight;
    if (!hasSize) {
      continue;
    }
    const across = settledMove(last.left - current.left);
    const down = settledMove(last.top - current.top);
    const hasStayedAcross = across === 0;
    const hasStayedDown = down === 0;
    const isStill = hasStayedAcross && hasStayedDown;
    if (isStill) {
      continue;
    }
    const transform = `translate(${across}px, ${down}px) scale(1, 1)`;
    const keyframes = [
      { transform, transformOrigin: "0 0" },
      { transform: "none", transformOrigin: "0 0" },
    ];
    const isPlaying = play(element, keyframes, "__EASING__");
    if (!isPlaying) {
      play(element, keyframes, "__FALLBACK__");
    }
  }
});
"#;

/// The number of the next element whose children slide.
static NEXT_SLIDE: AtomicU64 = AtomicU64::new(0);

/// The element whose children slide: write `"data-ndekoui-slide":
/// slide.mark()` on it and hand its `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct LayoutSlide {
    number: u64,
    is_mounted: Signal<bool>,
    layout: CopyValue<Option<String>>,
}

impl LayoutSlide {
    /// The value of the element's `data-ndekoui-slide` attribute. It comes
    /// once the element has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        let value = number.to_string();
        Some(value)
    }

    /// Give it the `onmounted` event of the element, or of an item.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Call it while the component renders, before anything in the render
    /// that changes the page, such as a list that pops its leaving rows.
    /// When `layout` differs from the last render's, the children slide
    /// from where they stand to their new places with `transition`.
    /// Nothing moves under reduced motion.
    pub fn follow(&self, layout: &str, transition: &Transition, should_reduce_motion: bool) {
        let last = self.layout.cloned();
        let is_same = last.as_deref() == Some(layout);
        if is_same {
            return;
        }
        let mut kept = self.layout;
        let owned = layout.to_string();
        kept.set(Some(owned));
        let is_first = last.is_none();
        if is_first {
            return;
        }
        let has_mounted = *self.is_mounted.peek();
        let is_still = should_reduce_motion || !has_mounted;
        if is_still {
            return;
        }
        let milliseconds = transition.milliseconds();
        let has_duration = milliseconds > 0.0;
        if !has_duration {
            return;
        }
        let timing = transition.css_timing();
        let fallback = transition.css_fallback_timing();
        let fallback_easing = fallback.map(|timing| timing.easing);
        let fallback_text = fallback_easing.unwrap_or_default();
        let number = self.number;
        let mark = number.to_string();
        let duration = milliseconds.to_string();
        let easing = js_text(&timing.easing);
        let fallback = js_text(&fallback_text);
        let script = SLIDE_ON_CHANGE.replace(MARK_SLOT, &mark);
        let script = script.replace(DURATION_SLOT, &duration);
        let script = script.replace(EASING_SLOT, &easing);
        let script = script.replace(FALLBACK_SLOT, &fallback);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }
}

/// Starts the slides of an element's children.
pub fn use_layout_slide() -> LayoutSlide {
    let number = use_hook(next_slide_number);
    let is_mounted = use_signal(|| false);
    let layout = use_hook(|| CopyValue::new(None));
    LayoutSlide {
        number,
        is_mounted,
        layout,
    }
}

fn next_slide_number() -> u64 {
    NEXT_SLIDE.fetch_add(1, Ordering::Relaxed)
}

/// `value` as the inside of a double-quoted JavaScript string.
fn js_text(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\");
    escaped.replace('"', "\\\"")
}
