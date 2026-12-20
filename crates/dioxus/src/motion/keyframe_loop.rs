use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
pub use ndekoui_core::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue};

const MARK_SLOT: &str = "__MARK__";
const TRACKS_SLOT: &str = "__TRACKS__";

const PLAY_LOOP: &str = r#"
requestAnimationFrame(() => {
  const element = document.querySelector(`[data-ndekoui-loop="__MARK__"]`);
  if (!element) {
    return;
  }
  const playing = element.__ndekouiLoop ?? [];
  for (const animation of playing) {
    animation.cancel();
  }
  const started = [];
  for (const [keyframes, options] of __TRACKS__) {
    try {
      const animation = element.animate(keyframes, options);
      started.push(animation);
    } catch {
      continue;
    }
  }
  element.__ndekouiLoop = started;
});
"#;

static NEXT_LOOP: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct KeyframeLoopMark {
    number: u64,
    is_mounted: Signal<bool>,
    played: CopyValue<Option<String>>,
}

impl KeyframeLoopMark {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        let value = number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    fn follow(&self, plan: &KeyframeLoop) {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let tracks = plan.script();
        let last = self.played.cloned();
        let plays_already = last.as_deref() == Some(tracks.as_str());
        if plays_already {
            return;
        }
        let number = self.number;
        let mark = number.to_string();
        let script = PLAY_LOOP.replace(MARK_SLOT, &mark);
        let script = script.replace(TRACKS_SLOT, &tracks);
        let mut played = self.played;
        played.set(Some(tracks));
        let _ = document::eval(&script);
    }
}

pub fn use_keyframe_loop(plan: &KeyframeLoop) -> KeyframeLoopMark {
    let number = use_hook(next_loop_number);
    let is_mounted = use_signal(|| false);
    let played = use_hook(|| CopyValue::new(None));
    let looped = KeyframeLoopMark {
        number,
        is_mounted,
        played,
    };
    looped.follow(plan);
    looped
}

fn next_loop_number() -> u64 {
    NEXT_LOOP.fetch_add(1, Ordering::Relaxed)
}
