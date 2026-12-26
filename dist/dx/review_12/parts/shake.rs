use dioxus::prelude::*;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

pub const SHAKE_REST: &str = "transform:none";

const MARK_SLOT: &str = "__MARK__";

const PLAY_SHAKE: &str = r#"
const element = document.querySelector(`[data-ndekoui-shake="__MARK__"]`);
if (!element?.animate) {
  return;
}
const frames = [0, -4, 4, -2, 0].map((offset) => ({
  transform: `translateX(${offset}px)`,
  easing: "ease-in-out",
}));
element.animate(frames, { duration: 240 });
"#;

#[derive(Clone, Copy, PartialEq)]
pub struct Shake {
    mark: Signal<String>,
    is_mounted: Signal<bool>,
}

impl Shake {
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let mark = (self.mark)();
        Some(mark)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

pub fn use_shake() -> Shake {
    let id = use_id();
    let mark = use_signal(|| id);
    let is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut has_played = use_signal(|| false);
    use_effect(move || {
        let can_play = is_mounted();
        if !can_play {
            return;
        }
        let played = *has_played.peek();
        if played {
            return;
        }
        has_played.set(true);
        let reduces = *should_reduce_motion.peek();
        if reduces {
            return;
        }
        let current = mark.peek().clone();
        let script = PLAY_SHAKE.replace(MARK_SLOT, &current);
        let _ = document::eval(&script);
    });
    Shake { mark, is_mounted }
}
