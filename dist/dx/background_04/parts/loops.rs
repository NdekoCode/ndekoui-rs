use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;

use super::showing::SHOWING_JS;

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

pub fn loops_js() -> String {
    format!("{SHOWING_JS}{LOOPS_JS}")
}

const MARK_SLOT: &str = "__MARK__";
const BODY_SLOT: &str = "__BODY__";
const CLOSE: &str = "close";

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

const SET_STYLE: &str = r#"
const host = document.querySelector(`[data-ndekoui-scene="__MARK__"]`);
host?.style.setProperty(__PROPERTY__, __VALUE__);
"#;

static NEXT_SCENE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct Scene {
    number: u64,
    is_mounted: Signal<bool>,
    running: CopyValue<Option<(String, Eval)>>,
}

impl Scene {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn has_mounted(&self) -> bool {
        let is_mounted = self.is_mounted;
        is_mounted()
    }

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

    pub fn send(&self, message: f64) {
        let running = self.running.peek();
        let Some((_, script)) = &*running else {
            return;
        };
        let _ = script.send(message);
    }

    pub fn tell(&self, name: &str, value: &str) {
        let running = self.running.peek();
        let Some((_, script)) = &*running else {
            return;
        };
        let _ = script.send((name, value));
    }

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
        let _ = document::eval(&script);
    }
}

fn next_scene_number() -> u64 {
    NEXT_SCENE.fetch_add(1, Ordering::Relaxed)
}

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
