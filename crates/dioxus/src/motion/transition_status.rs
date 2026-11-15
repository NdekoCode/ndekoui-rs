//! Base UI's transition status for Dioxus: an element that a condition
//! shows, which enters with `data-starting-style` and leaves with
//! `data-ending-style`, so its CSS transitions play, as Base UI's
//! `useTransitionStatus` and `useOpenChangeComplete` give them to a checkbox
//! indicator, a field error or a popup.
//!
//! ```ignore
//! let transition = use_transition_status(is_checked);
//! rsx! {
//!     if transition.is_mounted() {
//!         span {
//!             "data-starting-style": transition.starting_style(),
//!             "data-ending-style": transition.ending_style(),
//!             "data-ndekoui-transition": transition.mark(),
//!             onmounted: move |_| transition.on_mounted(),
//!         }
//!     }
//! }
//! ```
//!
//! An element shown when the part is created draws at rest. Shown later, it
//! draws its starting look for the frame it first appears in, then drops it
//! in a task posted after that frame. Hidden, it takes its ending look, and
//! a script finds it by its mark and answers once its finite animations have
//! finished, so it leaves the page then: a script keeps the time, since
//! Dioxus desktop and mobile run Rust outside the webview.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::transition_status::{TransitionState, TransitionStatus};

/// Where the script takes the mark of the element.
const MARK_SLOT: &str = "__MARK__";

/// Answers in a task posted after the next frame, as React renders Base
/// UI's next state once the frame is drawn.
const WAIT_FOR_FRAME: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
await new Promise((resolve) => {
  const channel = new MessageChannel();
  channel.port1.onmessage = resolve;
  channel.port2.postMessage(null);
});
return true;
"#;

/// Answers once the finite animations of the element marked `__MARK__` have
/// finished, a frame after the change, as Base UI's `useAnimationsFinished`
/// waits. An animation cancelled because the style changed again may have
/// been replaced, so the wait starts over while one still runs.
const WAIT_FOR_ANIMATIONS: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
const element = document.querySelector(`[data-ndekoui-transition="__MARK__"]`);
if (!element || !element.getAnimations) {
  return true;
}
const finite = () => element.getAnimations().filter((animation) => {
  const timing = animation.effect?.getTiming();
  return timing?.duration !== Infinity && timing?.iterations !== Infinity;
});
for (;;) {
  const running = finite();
  try {
    await Promise.all(running.map((animation) => animation.finished));
    return true;
  } catch {
    const current = finite();
    const stillRuns = current.some((animation) => animation.pending || animation.playState !== "finished");
    if (!stillRuns) {
      return true;
    }
  }
}
"#;

/// The number of the next transition status, for its mark.
static NEXT_TRANSITION: AtomicU64 = AtomicU64::new(0);

/// The entry and exit of one element that a condition shows.
#[derive(Clone, Copy)]
pub struct TransitionPresence {
    state: Signal<TransitionState>,
    /// Whether the element is in the page, for its mark.
    has_element: Signal<bool>,
    /// The wait under way.
    running: CopyValue<Option<Task>>,
    /// The number its element's `data-ndekoui-transition` mark carries.
    number: u64,
}

impl TransitionPresence {
    /// Whether the element is in the page: while it is shown, and while it
    /// leaves. Draw the element under an `if` that reads it.
    pub fn is_mounted(&self) -> bool {
        let state = *self.state.read();
        state.is_mounted()
    }

    /// The step of its entry or exit, if one is under way.
    pub fn status(&self) -> Option<TransitionStatus> {
        let state = *self.state.read();
        state.status()
    }

    /// The value of the element's `data-starting-style`.
    pub fn starting_style(&self) -> Option<&'static str> {
        let state = *self.state.read();
        state.starting_style()
    }

    /// The value of the element's `data-ending-style`.
    pub fn ending_style(&self) -> Option<&'static str> {
        let state = *self.state.read();
        state.ending_style()
    }

    /// The value of the element's `data-ndekoui-transition` attribute: write
    /// `"data-ndekoui-transition": transition.mark()` on the element, so the
    /// part finds its animations in the page. It comes once the element has
    /// mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_element = *self.has_element.read();
        if !has_element {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Call it from the element's `onmounted`.
    pub fn on_mounted(&self) {
        let mut has_element = self.has_element;
        has_element.set(true);
    }

    /// Moves the state when the element is shown or hidden, then waits for
    /// what ends the step it starts.
    fn follow(self, is_open: bool) {
        let current = *self.state.peek();
        let next = current.toggled(is_open);
        let has_changed = next != current;
        if has_changed {
            let mut state = self.state;
            state.set(next);
        }
        self.stop();
        let waits_for_frame = next.waits_for_frame(is_open);
        if waits_for_frame {
            let task = spawn(self.wait_for_frame(is_open));
            self.keep(task);
            return;
        }
        let waits_for_animations = next.waits_for_animations(is_open);
        if waits_for_animations {
            let task = spawn(self.wait_for_animations(is_open));
            self.keep(task);
        }
    }

    fn keep(self, task: Task) {
        let mut running = self.running;
        running.set(Some(task));
    }

    fn stop(self) {
        let mut running = self.running;
        let started = *running.peek();
        running.set(None);
        if let Some(task) = started {
            task.cancel();
        }
    }

    async fn wait_for_frame(self, is_open: bool) {
        let waiting = document::eval(WAIT_FOR_FRAME);
        let _ = waiting.join::<bool>().await;
        let current = *self.state.peek();
        let next = current.frame_drawn(is_open);
        let mut state = self.state;
        state.set(next);
    }

    async fn wait_for_animations(self, is_open: bool) {
        let mark = self.number.to_string();
        let script = WAIT_FOR_ANIMATIONS.replace(MARK_SLOT, &mark);
        let waiting = document::eval(&script);
        let _ = waiting.join::<bool>().await;
        let current = *self.state.peek();
        let next = current.animations_finished(is_open);
        let mut state = self.state;
        state.set(next);
        let has_left = !next.is_mounted();
        if has_left {
            let mut has_element = self.has_element;
            has_element.set(false);
        }
    }
}

/// Follows an element that `is_open` shows: it draws at rest when shown
/// from the start, enters with its starting look when shown later, and
/// leaves with its ending look once hidden.
pub fn use_transition_status(is_open: bool) -> TransitionPresence {
    let number = use_hook(next_transition_number);
    let state = use_signal(|| TransitionState::new(is_open));
    let has_element = use_signal(|| false);
    let running = use_hook(|| CopyValue::new(None));
    let transition = TransitionPresence {
        state,
        has_element,
        running,
        number,
    };
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_open,), move |(is_open,)| {
        transition.follow(is_open);
    });
    use_effect(follow);
    transition
}

fn next_transition_number() -> u64 {
    NEXT_TRANSITION.fetch_add(1, Ordering::Relaxed)
}
