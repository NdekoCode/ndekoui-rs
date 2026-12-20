//! What a background script runs while its host shows, as page JavaScript
//! a scene body declares before it uses it.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;

use super::showing::SHOWING_JS;

/// `runWhileShowing` and `landTransitions`, after `SHOWING_JS`.
///
/// Endless animations run only while the host shows: off screen and in a
/// hidden tab they are paused, keep their place and ask for no frame.
const LOOPS_JS: &str = r#"
function landTransitions(host) {
  const animations = host.getAnimations({ subtree: true });
  for (const animation of animations) {
    if (animation instanceof CSSTransition) {
      animation.finish();
    }
  }
}
function runWhileShowing(host, animations, onShowing) {
  for (const animation of animations) {
    animation.pause();
  }
  const stopWatching = watchShowing(host, (isShowing) => {
    onShowing?.(isShowing);
    for (const animation of animations) {
      if (isShowing) {
        animation.play();
      } else {
        animation.pause();
      }
    }
  });
  return () => {
    stopWatching();
    for (const animation of animations) {
      animation.cancel();
    }
  };
}
"#;

/// `watchShowing`, `runWhileShowing` and `landTransitions`, the page
/// JavaScript a scene body declares before it uses them.
pub fn loops_js() -> String {
    format!("{SHOWING_JS}{LOOPS_JS}")
}

/// Where the script takes the mark of its element.
const MARK_SLOT: &str = "__MARK__";
/// Where the script takes the function it runs on the element.
const BODY_SLOT: &str = "__BODY__";
/// What tells the script to stop.
const CLOSE: &str = "close";

/// Waits for the page to hold the mark, runs the body on the element, as a
/// React effect runs on its ref, hands it each message until it is told
/// to stop, then runs the cleanup it gave back. The body gives back a
/// cleanup function, or `{ stop, receive }` when it takes messages. The
/// script runs in the page, since Dioxus desktop and mobile run Rust
/// outside the webview.
const RUN: &str = r#"
await new Promise(requestAnimationFrame);
const host = document.querySelector(`[data-ndekoui-scene="__MARK__"]`);
if (!host) {
  return;
}
const ran = (__BODY__)(host);
let stop = ran;
let receive = null;
if (ran && typeof ran === "object") {
  stop = ran.stop;
  receive = ran.receive;
}
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  receive?.(message);
}
if (typeof stop === "function") {
  stop();
}
"#;

/// Sets one property of the element's inline style.
const SET_STYLE: &str = r#"
const host = document.querySelector(`[data-ndekoui-scene="__MARK__"]`);
host?.style.setProperty(__PROPERTY__, __VALUE__);
"#;

/// The number of the next element that runs a script.
static NEXT_SCENE: AtomicU64 = AtomicU64::new(0);

/// An element that runs a script in the page: write
/// `"data-ndekoui-scene": scene.mark()` on it and hand its `onmounted`
/// event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct Scene {
    number: u64,
    is_mounted: Signal<bool>,
    running: CopyValue<Option<(String, Eval)>>,
}

impl Scene {
    /// The value of the element's `data-ndekoui-scene` attribute. It comes
    /// once the element has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Whether the element is on the page.
    pub fn has_mounted(&self) -> bool {
        let is_mounted = self.is_mounted;
        is_mounted()
    }

    /// Runs `body`, a JavaScript function of the element, once the element
    /// has mounted. A new body stops the script of the last one first;
    /// `None` only stops it.
    fn follow(&self, body: Option<String>) {
        let has_mounted = self.has_mounted();
        if !has_mounted {
            return;
        }
        let last = self.running.peek();
        let last_body = (*last).as_ref().map(|(body, _)| body.clone());
        drop(last);
        let is_same = last_body == body;
        if is_same {
            return;
        }
        self.close();
        let Some(body) = body else {
            return;
        };
        let mark = self.number.to_string();
        let script = RUN.replace(MARK_SLOT, &mark);
        let script = script.replace(BODY_SLOT, &body);
        let started = document::eval(&script);
        let mut running = self.running;
        running.set(Some((body, started)));
    }

    /// Stops the script that runs, if any.
    fn close(&self) {
        let mut running = self.running;
        let taken = running.try_write();
        let Ok(mut taken) = taken else {
            return;
        };
        let stopped = taken.take();
        drop(taken);
        let Some((_, script)) = stopped else {
            return;
        };
        let _ = script.send(CLOSE);
    }

    /// Hands `message` to the script that runs, if any.
    pub fn send(&self, message: f64) {
        let running = self.running.peek();
        let Some((_, script)) = &*running else {
            return;
        };
        let _ = script.send(message);
    }

    /// Hands the message `[name, value]` to the script that runs, if any.
    pub fn tell(&self, name: &str, value: &str) {
        let running = self.running.peek();
        let Some((_, script)) = &*running else {
            return;
        };
        let _ = script.send((name, value));
    }

    /// Sets `property` of the element's inline style to `value`, once it
    /// has mounted.
    pub fn set_style(&self, property: &str, value: &str) {
        let has_mounted = self.has_mounted();
        if !has_mounted {
            return;
        }
        let mark = self.number.to_string();
        let script = SET_STYLE.replace(MARK_SLOT, &mark);
        let property = format!("{property:?}");
        let script = script.replace("__PROPERTY__", &property);
        let value = format!("{value:?}");
        let script = script.replace("__VALUE__", &value);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }
}

fn next_scene_number() -> u64 {
    NEXT_SCENE.fetch_add(1, Ordering::Relaxed)
}

/// Runs `body`, a JavaScript function of the element that takes the mark
/// and gives back how to stop, while the element is on the page and the
/// body stays the same, as a React effect with its dependencies. Call it
/// on every render.
pub fn use_scene(body: Option<String>) -> Scene {
    let number = use_hook(next_scene_number);
    let is_mounted = use_signal(|| false);
    let running = use_hook(|| CopyValue::new(None));
    let scene = Scene {
        number,
        is_mounted,
        running,
    };
    use_drop(move || scene.close());
    scene.follow(body);
    scene
}
