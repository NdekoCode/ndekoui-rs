//! A short sideways shake as an element appears, as motion's
//! `animate={{ x: [0, -4, 4, -2, 0] }}` over 240ms. Under reduced motion it
//! stays still. Its look at rest is motion's: `transform:none`. A script
//! plays it in the page, since Dioxus desktop and mobile run Rust outside
//! the webview.

use dioxus::prelude::*;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

/// The inline style of a shaking element at rest.
pub const SHAKE_REST: &str = "transform:none";

/// Where the script takes the mark of the element.
const MARK_SLOT: &str = "__MARK__";

/// Motion eases each keyframe of a tween in and out.
const PLAY_SHAKE: &str = r#"
const element = document.querySelector(`[data-ndekoui-shake="__MARK__"]`);
if (!element?.animate) {
  return;
}
const frames = [0, -4, 4, -2, 0].map((offset) => ({
  transform: `translateX(${offset}px)`,
  easing: "ease-in-out",
}));
element.animate(frames, { duration: 240 });
"#;

/// The shaking element: give it `mark()` as its `data-ndekoui-shake`
/// attribute, and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
pub struct Shake {
    mark: Signal<String>,
    is_mounted: Signal<bool>,
}

impl Shake {
    /// The element's `data-ndekoui-shake` attribute, once it has mounted,
    /// so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let mark = (self.mark)();
        Some(mark)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// Shakes the element once it is in the page, unless the person prefers
/// reduced motion. Remount the element to shake it again.
pub fn use_shake() -> Shake {
    let id = use_id();
    let mark = use_signal(|| id);
    let is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut has_played = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let can_play = is_mounted();
        if !can_play {
            return;
        }
        let played = *has_played.peek();
        if played {
            return;
        }
        has_played.set(true);
        let reduces = *should_reduce_motion.peek();
        if reduces {
            return;
        }
        let current = mark.peek().clone();
        let script = PLAY_SHAKE.replace(MARK_SLOT, &current);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    });
    Shake { mark, is_mounted }
}
