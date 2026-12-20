use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::Transition;

const MARK_SLOT: &str = "__MARK__";
const DURATION_SLOT: &str = "__DURATION__";
const EASING_SLOT: &str = "__EASING__";
const FALLBACK_SLOT: &str = "__FALLBACK__";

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

static NEXT_SLIDE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct LayoutSlide {
    number: u64,
    is_mounted: Signal<bool>,
    layout: CopyValue<Option<String>>,
}

impl LayoutSlide {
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

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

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
        let _ = document::eval(&script);
    }
}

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

fn js_text(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\");
    escaped.replace('"', "\\\"")
}
