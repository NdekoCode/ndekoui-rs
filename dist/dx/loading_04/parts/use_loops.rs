use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::loops::{LoopSpec, specs_json};

const MARK_SLOT: &str = "__MARK__";

const LOOPS_SLOT: &str = "__LOOPS__";

const LAND: &str = "land";

const CANCEL: &str = "cancel";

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

static NEXT_LOOPS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopGate {
    pub can_loop: bool,
    pub is_still: bool,
}

pub fn use_loop_gate(is_running: bool) -> LoopGate {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let can_loop = is_running && !is_still;
    LoopGate { can_loop, is_still }
}

#[derive(Clone, Copy, PartialEq)]
pub struct LoopsMark {
    number: u64,
    is_mounted: Signal<bool>,
    script: CopyValue<Option<Eval>>,
}

impl LoopsMark {
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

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

fn finish_message_of(is_still: bool) -> &'static str {
    if is_still {
        return CANCEL;
    }
    LAND
}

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
