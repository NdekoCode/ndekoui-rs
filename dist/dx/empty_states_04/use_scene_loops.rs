//! Calm loops on opacity and transform only, as Web Animations made once
//! and paused whenever the scene is not on screen. Under reduced motion
//! none is made, so the scene stays as drawn. A script runs them, since
//! Dioxus desktop and mobile run Rust outside the page.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

/// Where the script takes the mark of the element that holds the scene.
const MARK_SLOT: &str = "__MARK__";

/// Where the script takes the loops, as `[selector, keyframes, duration,
/// stagger]` entries.
const LOOPS_SLOT: &str = "__LOOPS__";

const PLAY: &str = "play";

const PAUSE: &str = "pause";

const CANCEL: &str = "cancel";

/// Makes the loops once the scene is in the page, paused, then plays,
/// pauses or cancels them on each message it receives.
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

/// The number of the next scene that loops.
static NEXT_SCENE: AtomicU64 = AtomicU64::new(0);

/// One loop of a scene: the parts `selector` finds, the keyframes they
/// play and their timing.
pub struct SceneLoop {
    pub selector: &'static str,
    /// The keyframes, as the JSON array `element.animate` takes.
    pub keyframes: &'static str,
    pub duration: f64,
    /// Each part after the first starts this much later, so the loop
    /// travels across them.
    pub stagger: f64,
}

/// The element that holds the scene: write `"data-ndekoui-scene-loops":
/// looped.mark()` on it and hand its `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct SceneLoopsRoot {
    number: u64,
    is_mounted: Signal<bool>,
}

impl SceneLoopsRoot {
    /// The value of the element's mark. It comes once the element has
    /// mounted, so the server render matches React's.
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

/// Tells the running script `message`, if one runs.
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

/// Cancels the loops and lets go of the script, if one runs.
fn stop(mut script: CopyValue<Option<Eval>>) {
    send(script, CANCEL);
    let taken = script.try_write();
    let Ok(mut taken) = taken else {
        return;
    };
    *taken = None;
}

/// `useSceneLoops`: the loops of the scene the returned root marks, made
/// once it is in the page and played only while `is_playing`.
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
