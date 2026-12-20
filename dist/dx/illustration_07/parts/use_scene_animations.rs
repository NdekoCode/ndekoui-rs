#![allow(dead_code, reason = "each scene uses only some of the helpers")]

use dioxus::document::Eval;
use dioxus::prelude::*;

use super::use_scene_play::ScenePlay;

/// Where the script takes the selector of the stage.
const SELECTOR_SLOT: &str = "__SELECTOR__";
/// Where the script takes the function that makes the animations.
const CREATE_SLOT: &str = "__CREATE__";
const PLAY: &str = "play";
const PAUSE: &str = "pause";
/// What tells the script the stage goes away or its content changed.
const CLOSE: &str = "close";

/// Finds the stage, then waits for messages: the first `play` makes the
/// animations with the scene's function, each `play` and `pause` plays
/// or holds them where they are, and `close` cancels them. The script runs
/// in the page, since Dioxus desktop and mobile run Rust outside the
/// webview.
const RUN: &str = r#"
await new Promise(requestAnimationFrame);
const stage = document.querySelector(`__SELECTOR__`);
if (!stage) {
  return;
}
const create = __CREATE__;
let made = null;
for (;;) {
  const message = await dioxus.recv();
  if (message === "play") {
    made ??= create(stage);
    for (const animation of made) {
      animation.play();
    }
    continue;
  }
  if (message === "pause") {
    for (const animation of made ?? []) {
      animation.pause();
    }
    continue;
  }
  break;
}
for (const animation of made ?? []) {
  animation.cancel();
}
"#;

/// The script of one content of the scene, and whether it was last told
/// to play.
struct Running {
    key: String,
    script: Eval,
    told: Option<bool>,
}

fn message_of(is_playing: bool) -> &'static str {
    if is_playing {
        return PLAY;
    }
    PAUSE
}

fn close(running: CopyValue<Option<Running>>) {
    let mut running = running;
    let taken = running.try_write();
    let Ok(mut taken) = taken else {
        return;
    };
    let stopped = taken.take();
    drop(taken);
    if let Some(stopped) = stopped {
        let _ = stopped.script.send(CLOSE);
    }
}

/// The looping animations of a scene, made on its stage the first time it
/// plays. They pause while the scene does not play and resume where they
/// stopped, so nothing runs off screen or in a hidden tab. A new
/// `reset_key` drops them and makes them again, for a scene whose content
/// changed. `create` is a JavaScript function of the stage that gives back
/// the animations it started. Call it on every render.
pub fn use_scene_animations(play: &ScenePlay, is_playing: bool, create: &str, reset_key: &str) {
    let running = use_hook(|| CopyValue::new(None::<Running>));
    use_drop(move || close(running));
    let has_mounted = play.mark().is_some();
    if !has_mounted {
        return;
    }
    let last_key = (*running.peek()).as_ref().map(|last| last.key.clone());
    let is_same = last_key.as_deref() == Some(reset_key);
    if !is_same {
        close(running);
        let selector = play.selector();
        let source = RUN.replace(SELECTOR_SLOT, &selector);
        let source = source.replace(CREATE_SLOT, create);
        let script = document::eval(&source);
        let started = Running {
            key: reset_key.to_string(),
            script,
            told: None,
        };
        let mut kept = running;
        kept.set(Some(started));
    }
    let mut kept = running;
    let mut written = kept.write();
    let Some(current) = (*written).as_mut() else {
        return;
    };
    let is_told = current.told == Some(is_playing);
    if is_told {
        return;
    }
    let _ = current.script.send(message_of(is_playing));
    current.told = Some(is_playing);
}
