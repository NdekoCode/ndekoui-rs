use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;
use ndekoui_dioxus::visibility::use_document_visible;

/// Where the script takes the mark of the element it watches.
const MARK_SLOT: &str = "__MARK__";
/// Where the script takes the share of the scene that must show.
const AMOUNT_SLOT: &str = "__AMOUNT__";
/// The share of a scene that must show for it to move.
const IN_VIEW_SHARE: f64 = 0.3;
/// What tells the script the element goes away.
const CLOSE: &str = "close";

/// Sends whether at least the share `__AMOUNT__` of the element is on
/// screen, as motion's `useInView` with that `amount` reads it, each time
/// that changes. The script runs in the
/// page, since Dioxus desktop and mobile run Rust outside the webview.
const WATCH: &str = r#"
await new Promise(requestAnimationFrame);
const element = document.querySelector(`[data-ndekoui-scene-play="__MARK__"]`);
if (!element) {
  return;
}
let isInView = false;
function follow(entries) {
  const latest = entries.at(-1);
  if (!latest) {
    return;
  }
  const isIntersecting = latest.isIntersecting;
  if (isIntersecting === isInView) {
    return;
  }
  isInView = isIntersecting;
  dioxus.send(isInView);
}
const observer = new IntersectionObserver(follow, { threshold: __AMOUNT__ });
observer.observe(element);
await dioxus.recv();
observer.disconnect();
"#;

/// The number of the next element watched.
static NEXT_SCENE_PLAY: AtomicU64 = AtomicU64::new(0);

/// Whether a scene moves: write `"data-ndekoui-scene-play": play.mark()`
/// on its root and hand the root's `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct ScenePlay {
    number: u64,
    is_mounted: Signal<bool>,
    /// True while a visitor can see the scene move: on screen, in a
    /// visible tab, without reduced motion.
    pub is_playing: bool,
    /// True under reduced motion: the scene rests on its still frame.
    pub is_still: bool,
}

impl ScenePlay {
    /// The value of the root's `data-ndekoui-scene-play` attribute. It comes once
    /// the root has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    /// The selector of the root in the page, for a script that reads it.
    pub fn selector(&self) -> String {
        let number = self.number;
        format!("[data-ndekoui-scene-play=\"{number}\"]")
    }

    /// Give it the root's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

fn next_scene_play_number() -> u64 {
    NEXT_SCENE_PLAY.fetch_add(1, Ordering::Relaxed)
}

async fn listen(mut is_in_view: Signal<bool>, mut script: Eval) {
    loop {
        let received = script.recv::<bool>().await;
        match received {
            Ok(in_view) => is_in_view.set(in_view),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// An illustration moves only while someone can see it. Everything that
/// loops in a scene hangs on `is_playing`, so nothing runs off screen, in
/// a hidden tab or under reduced motion.
pub fn use_scene_play() -> ScenePlay {
    let number = use_hook(next_scene_play_number);
    let is_mounted = use_signal(|| false);
    let is_in_view = use_signal(|| false);
    let watching = use_hook(|| CopyValue::new(None::<Eval>));
    let is_tab_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        let is_watching = watching.peek().is_some();
        if !has_mounted || is_watching {
            return;
        }
        let mark = number.to_string();
        let source = WATCH.replace(MARK_SLOT, &mark);
        let amount = IN_VIEW_SHARE.to_string();
        let source = source.replace(AMOUNT_SLOT, &amount);
        let script = document::eval(&source);
        let mut kept = watching;
        kept.set(Some(script));
        spawn(listen(is_in_view, script));
    });
    use_drop(move || {
        let script = *watching.peek();
        if let Some(script) = script {
            let _ = script.send(CLOSE);
        }
    });
    let is_still = should_reduce_motion();
    let in_view = is_in_view();
    let tab_visible = is_tab_visible();
    let is_on_screen = in_view && tab_visible;
    let is_playing = is_on_screen && !is_still;
    ScenePlay {
        number,
        is_mounted,
        is_playing,
        is_still,
    }
}
