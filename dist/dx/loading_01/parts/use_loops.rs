//! When the loops of a thinking mark run: made when the mark starts
//! running, paused whenever nobody sees it, and landed at rest when it
//! stops. A script runs them, since Dioxus desktop and mobile run Rust
//! outside the page.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::loops::{LoopSpec, specs_json};

/// Where the script takes the mark of the element that holds the loops.
const MARK_SLOT: &str = "__MARK__";

/// Where the script takes the loops, as `[selector, index, keyframes,
/// fallback, timing]` entries.
const LOOPS_SLOT: &str = "__LOOPS__";

/// What tells the script the mark stopped running: its elements glide back
/// to rest.
const LAND: &str = "land";

/// What tells the script the mark goes straight to rest.
const CANCEL: &str = "cancel";

/// Makes the loops once the mark is in the page, paused; plays them only
/// while the mark touches the screen in the tab that is shown; and on the
/// message it waits for, lands each element at rest or lets go of it.
const RUN_LOOPS: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
const root = document.querySelector('[data-ndekoui-loops="__MARK__"]');
const animations = [];
for (const [selector, index, keyframes, fallback, timing] of __LOOPS__) {
  const element = root?.querySelectorAll(selector)[index];
  if (!element) {
    continue;
  }
  const options = { ...timing, iterations: Infinity };
  let animation;
  try {
    animation = element.animate(keyframes, options);
  } catch {
    if (!fallback) {
      continue;
    }
    animation = element.animate(fallback, options);
  }
  animation.pause();
  animations.push(animation);
}
let isOnScreen = false;
function report() {
  const isTabShown = document.visibilityState === "visible";
  const isShowing = isOnScreen && isTabShown;
  for (const animation of animations) {
    if (animation.playState === "idle") {
      continue;
    }
    if (isShowing) {
      animation.play();
    } else {
      animation.pause();
    }
  }
}
const observer = new IntersectionObserver((entries) => {
  const latest = entries.at(-1);
  if (!latest) {
    return;
  }
  isOnScreen = latest.isIntersecting;
  report();
});
if (root) {
  observer.observe(root);
}
document.addEventListener("visibilitychange", report);
const message = await dioxus.recv();
observer.disconnect();
document.removeEventListener("visibilitychange", report);
function poseOf(element) {
  const styles = getComputedStyle(element);
  return { transform: styles.transform, opacity: styles.opacity };
}
for (const animation of animations) {
  const target = animation.effect?.target;
  const canGlide = message === "land" && target?.isConnected;
  if (!canGlide) {
    animation.cancel();
    continue;
  }
  const shown = poseOf(target);
  animation.cancel();
  const rest = poseOf(target);
  target.animate([shown, rest], { duration: 220, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
}
"#;

/// The number of the next mark that loops.
static NEXT_LOOPS: AtomicU64 = AtomicU64::new(0);

/// Whether an indicator may loop: while it runs and the reduced motion
/// setting is off. The script plays its loops only while the mark is on
/// screen in the tab that is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopGate {
    pub can_loop: bool,
    pub is_still: bool,
}

/// `useLoopGate`.
pub fn use_loop_gate(is_running: bool) -> LoopGate {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let can_loop = is_running && !is_still;
    LoopGate { can_loop, is_still }
}

/// The element that holds the loops: write `"data-ndekoui-loops":
/// looped.mark()` on it and hand its `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct LoopsMark {
    number: u64,
    is_mounted: Signal<bool>,
    script: CopyValue<Option<Eval>>,
}

impl LoopsMark {
    /// The value of the element's `data-ndekoui-loops` attribute. It comes
    /// once the element has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Starts the loops when the mark starts running, and stops them when
    /// it stops.
    fn follow(&self, can_loop: bool, is_still: bool, specs_of: impl FnOnce() -> Vec<LoopSpec>) {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return;
        }
        let is_running = self.script.peek().is_some();
        let is_unchanged = can_loop == is_running;
        if is_unchanged {
            return;
        }
        if can_loop {
            self.start(specs_of());
            return;
        }
        let message = finish_message_of(is_still);
        self.send(message);
        let mut stored = self.script;
        stored.set(None);
    }

    fn start(&self, specs: Vec<LoopSpec>) {
        let mark = self.number.to_string();
        let loops = specs_json(&specs);
        let source = RUN_LOOPS.replace(MARK_SLOT, &mark);
        let source = source.replace(LOOPS_SLOT, &loops);
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
    }

    /// Tells the running script how the mark stops, if one runs.
    fn send(self, message: &str) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }
}

/// Stopped by the reduced motion setting, a mark goes straight to rest
/// instead of gliding there.
fn finish_message_of(is_still: bool) -> &'static str {
    if is_still {
        return CANCEL;
    }
    LAND
}

/// `useLoops`: the loops `specs_of` gives, on the element that takes the
/// mark, made when it starts running and paused whenever it is not seen.
/// When it stops running each element glides back to its resting style and
/// the loops are gone. Call it on every render.
pub fn use_loops(can_loop: bool, specs_of: impl FnOnce() -> Vec<LoopSpec>) -> LoopsMark {
    let number = use_hook(next_loops_number);
    let is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None));
    let should_reduce_motion = use_prefers_reduced_motion();
    let looped = LoopsMark {
        number,
        is_mounted,
        script,
    };
    let is_still = should_reduce_motion();
    looped.follow(can_loop, is_still, specs_of);
    use_drop(move || looped.send(CANCEL));
    looped
}

fn next_loops_number() -> u64 {
    NEXT_LOOPS.fetch_add(1, Ordering::Relaxed)
}
