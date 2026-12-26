#![allow(dead_code, reason = "each scene uses only some of the helpers")]

use dioxus::document::Eval;
use dioxus::prelude::*;

use super::use_scene_play::ScenePlay;

const SELECTOR_SLOT: &str = "__SELECTOR__";
const CREATE_SLOT: &str = "__CREATE__";
const PLAY: &str = "play";
const PAUSE: &str = "pause";
const CLOSE: &str = "close";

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
