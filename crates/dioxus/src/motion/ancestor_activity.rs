use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::motion::INTERACTIVE_ANCESTOR;

use crate::effect::{on_cleanup, use_cleanup_effect};

const MARK_SLOT: &str = "__MARK__";
const CONTROLS_SLOT: &str = "__CONTROLS__";
const CLOSE: &str = "close";
const HOVER: &str = "hover";

const WATCH: &str = r#"
await new Promise(requestAnimationFrame);
const element = document.querySelector(`[data-ndekoui-ancestor="__MARK__"]`);
const control = element?.closest(`__CONTROLS__`);
if (!control) {
  return;
}
const onEnter = (event) => {
  if (event.pointerType === "touch") {
    return;
  }
  dioxus.send(["hover", true]);
};
const onLeave = () => {
  dioxus.send(["hover", false]);
};
const onFocus = (event) => {
  const isFromKeyboard = event.target.matches(":focus-visible");
  dioxus.send(["focus", isFromKeyboard]);
};
const onBlur = () => {
  dioxus.send(["focus", false]);
};
control.addEventListener("pointerenter", onEnter);
control.addEventListener("pointerleave", onLeave);
control.addEventListener("focusin", onFocus);
control.addEventListener("focusout", onBlur);
await dioxus.recv();
control.removeEventListener("pointerenter", onEnter);
control.removeEventListener("pointerleave", onLeave);
control.removeEventListener("focusin", onFocus);
control.removeEventListener("focusout", onBlur);
"#;

static NEXT_ANCESTOR: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct AncestorActivity {
    number: u64,
    is_mounted: Signal<bool>,
    pub is_hovered: Signal<bool>,
    pub is_focused: Signal<bool>,
}

impl AncestorActivity {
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
}

async fn listen(activity: AncestorActivity, mut script: Eval) {
    loop {
        let received = script.recv::<(String, bool)>().await;
        let (kind, is_active) = match received {
            Ok(change) => change,
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        };
        let mut changed = activity.is_focused;
        if kind == HOVER {
            changed = activity.is_hovered;
        }
        let is_same = *changed.peek() == is_active;
        if !is_same {
            changed.set(is_active);
        }
    }
}

pub fn use_ancestor_activity(is_listening: bool) -> AncestorActivity {
    let number = use_hook(next_ancestor_number);
    let is_mounted = use_signal(|| false);
    let is_hovered = use_signal(|| false);
    let is_focused = use_signal(|| false);
    let activity = AncestorActivity {
        number,
        is_mounted,
        is_hovered,
        is_focused,
    };
    let follow = use_reactive((&is_listening,), move |(is_wanted,)| {
        let has_mounted = is_mounted();
        let is_idle = !has_mounted || !is_wanted;
        if is_idle {
            return;
        }
        let mark = number.to_string();
        let source = WATCH.replace(MARK_SLOT, &mark);
        let source = source.replace(CONTROLS_SLOT, INTERACTIVE_ANCESTOR);
        let script = document::eval(&source);
        let listening = spawn(listen(activity, script));
        on_cleanup(move || {
            let _ = script.send(CLOSE);
            listening.cancel();
        });
    });
    use_cleanup_effect(follow);
    activity
}

fn next_ancestor_number() -> u64 {
    NEXT_ANCESTOR.fetch_add(1, Ordering::Relaxed)
}
