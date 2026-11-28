//! Plays an endless keyframe loop on an element with the Web Animations
//! API, as motion's `animate` keyframes with `repeat: Infinity` do.
//!
//! ```ignore
//! let should_reduce_motion = use_prefers_reduced_motion();
//! let plan = plan_of(should_reduce_motion());
//! let looped = use_keyframe_loop(&plan);
//! rsx! {
//!     span {
//!         "data-ndekoui-loop": looped.mark(),
//!         onmounted: move |event| looped.on_mounted(event),
//!     }
//! }
//! ```
//!
//! Once the element has mounted, a script finds it by its mark in the next
//! animation frame, after Dioxus has written the mark to the page, and plays
//! the plan. The element's inline style stays the render's. When the plan
//! changes, the loop it played stops and the new one starts from its first
//! keyframe. Nothing plays on the server.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
pub use ndekoui_core::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue};

/// Where the script takes the mark of the element that loops.
const MARK_SLOT: &str = "__MARK__";
/// Where the script takes the `[keyframes, options]` pairs of the plan.
const TRACKS_SLOT: &str = "__TRACKS__";

/// Stops the loop the element plays, then plays the plan's tracks and keeps
/// them on the element, so the next plan stops them.
const PLAY_LOOP: &str = r#"
requestAnimationFrame(() => {
  const element = document.querySelector(`[data-ndekoui-loop="__MARK__"]`);
  if (!element) {
    return;
  }
  const playing = element.__ndekouiLoop ?? [];
  for (const animation of playing) {
    animation.cancel();
  }
  const started = [];
  for (const [keyframes, options] of __TRACKS__) {
    try {
      const animation = element.animate(keyframes, options);
      started.push(animation);
    } catch {
      continue;
    }
  }
  element.__ndekouiLoop = started;
});
"#;

/// The number of the next element that loops.
static NEXT_LOOP: AtomicU64 = AtomicU64::new(0);

/// The element that loops: write `"data-ndekoui-loop": looped.mark()` on
/// it and hand its `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct KeyframeLoopMark {
    number: u64,
    is_mounted: Signal<bool>,
    played: CopyValue<Option<String>>,
}

impl KeyframeLoopMark {
    /// The value of the element's `data-ndekoui-loop` attribute. It comes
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

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Plays `plan` once the element has mounted, unless it plays already.
    fn follow(&self, plan: &KeyframeLoop) {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let tracks = plan.script();
        let last = self.played.cloned();
        let plays_already = last.as_deref() == Some(tracks.as_str());
        if plays_already {
            return;
        }
        let number = self.number;
        let mark = number.to_string();
        let script = PLAY_LOOP.replace(MARK_SLOT, &mark);
        let script = script.replace(TRACKS_SLOT, &tracks);
        let mut played = self.played;
        played.set(Some(tracks));
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }
}

/// Plays `plan` on the element that takes the mark, and plays it again
/// from the start each time it changes. Call it on every render.
pub fn use_keyframe_loop(plan: &KeyframeLoop) -> KeyframeLoopMark {
    let number = use_hook(next_loop_number);
    let is_mounted = use_signal(|| false);
    let played = use_hook(|| CopyValue::new(None));
    let looped = KeyframeLoopMark {
        number,
        is_mounted,
        played,
    };
    looped.follow(plan);
    looped
}

fn next_loop_number() -> u64 {
    NEXT_LOOP.fetch_add(1, Ordering::Relaxed)
}
