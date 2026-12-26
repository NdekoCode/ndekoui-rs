use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

const MARK_SLOT: &str = "__MARK__";

const LOOPS_SLOT: &str = "__LOOPS__";

const PLAY: &str = "play";

const PAUSE: &str = "pause";

const CANCEL: &str = "cancel";

const RUN_LOOPS: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
const root = document.querySelector('[data-ndekoui-scene-loops="__MARK__"]');
const animations = [];
for (const [selector, keyframes, duration, stagger] of __LOOPS__) {
  const parts = root ? Array.from(root.querySelectorAll(selector)) : [];
  parts.forEach((part, index) => {
    const animation = part.animate(keyframes, {
      duration,
      delay: index * stagger,
      iterations: Infinity,
      easing: "ease-in-out",
    });
    animation.pause();
    animations.push(animation);
  });
}
while (true) {
  const message = await dioxus.recv();
  if (message === "cancel") {
    for (const animation of animations) {
      animation.cancel();
    }
    break;
  }
  for (const animation of animations) {
    if (message === "play") {
      animation.play();
    } else {
      animation.pause();
    }
  }
}
"#;

static NEXT_SCENE: AtomicU64 = AtomicU64::new(0);

pub struct SceneLoop {
    pub selector: &'static str,
    pub keyframes: &'static str,
    pub duration: f64,
    pub stagger: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct SceneLoopsRoot {
    number: u64,
    is_mounted: Signal<bool>,
}

impl SceneLoopsRoot {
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
}

fn loop_json(scene_loop: &SceneLoop) -> String {
    let selector = format!("{:?}", scene_loop.selector);
    let keyframes = scene_loop.keyframes;
    let duration = scene_loop.duration;
    let stagger = scene_loop.stagger;
    format!("[{selector},{keyframes},{duration},{stagger}]")
}

fn loops_json(loops: &[SceneLoop]) -> String {
    let entries: Vec<String> = loops.iter().map(loop_json).collect();
    let body = entries.join(",");
    format!("[{body}]")
}

fn message_of(is_playing: bool) -> &'static str {
    if is_playing {
        return PLAY;
    }
    PAUSE
}

fn start(number: u64, loops: &[SceneLoop]) -> Eval {
    let mark = number.to_string();
    let source = RUN_LOOPS.replace(MARK_SLOT, &mark);
    let entries = loops_json(loops);
    let source = source.replace(LOOPS_SLOT, &entries);
    document::eval(&source)
}

fn send(script: CopyValue<Option<Eval>>, message: &str) {
    let running = script.try_peek();
    let Ok(running) = running else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(message);
}

fn stop(mut script: CopyValue<Option<Eval>>) {
    send(script, CANCEL);
    let taken = script.try_write();
    let Ok(mut taken) = taken else {
        return;
    };
    *taken = None;
}

pub fn use_scene_loops(loops: &'static [SceneLoop], is_playing: bool) -> SceneLoopsRoot {
    let should_reduce_motion = use_prefers_reduced_motion();
    let number = use_hook(|| NEXT_SCENE.fetch_add(1, Ordering::Relaxed));
    let is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let mut latest = use_hook(|| CopyValue::new(is_playing));
    latest.set(is_playing);
    use_effect(move || {
        let has_mounted = is_mounted();
        let is_still = should_reduce_motion();
        stop(script);
        let can_loop = has_mounted && !is_still;
        if !can_loop {
            return;
        }
        let started = start(number, loops);
        let playing = *latest.peek();
        let _ = started.send(message_of(playing));
        let mut kept = script;
        kept.set(Some(started));
    });
    use_effect(use_reactive!(|is_playing| {
        send(script, message_of(is_playing));
    }));
    use_drop(move || stop(script));
    SceneLoopsRoot { number, is_mounted }
}
