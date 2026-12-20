//! The hover and the keyboard focus of the link or button an element sits
//! in, for a text that moves with its control. Text outside a link or a
//! button never reacts to the pointer: plain text that moves on hover reads
//! as something to click. A script listens in the page, since Dioxus
//! desktop and mobile run Rust outside the webview.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::motion::INTERACTIVE_ANCESTOR;

use crate::effect::{on_cleanup, use_cleanup_effect};

/// Where the script takes the mark of the element.
const MARK_SLOT: &str = "__MARK__";
/// Where the script takes the controls it looks for.
const CONTROLS_SLOT: &str = "__CONTROLS__";
/// What tells the script to stop listening.
const CLOSE: &str = "close";
/// The name the script gives a change of hover. Any other is a focus.
const HOVER: &str = "hover";

/// Sends `["hover", isHovered]` and `["focus", isFocused]` as they change.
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

/// The number of the next element.
static NEXT_ANCESTOR: AtomicU64 = AtomicU64::new(0);

/// What happens to the control around an element: write
/// `"data-ndekoui-ancestor": activity.mark()` on the element and hand its
/// `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct AncestorActivity {
    number: u64,
    is_mounted: Signal<bool>,
    /// A mouse or a pen rests on it. A finger does not hover.
    pub is_hovered: Signal<bool>,
    /// It holds the focus the keyboard gave.
    pub is_focused: Signal<bool>,
}

impl AncestorActivity {
    /// The value of the element's mark. It comes once the element has
    /// mounted, so the server render matches React's.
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

/// Follows the control around the element that takes the mark, while
/// `is_listening`. Call it on every render.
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
