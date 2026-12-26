use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;
use ndekoui_dioxus::visibility::use_document_visible;

const MARK_SLOT: &str = "__MARK__";
const CLOSE: &str = "close";

const WATCH: &str = r#"
await new Promise(requestAnimationFrame);
const element = document.querySelector(`[data-ndekoui-seen="__MARK__"]`);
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
const observer = new IntersectionObserver(follow, { threshold: 0.2 });
observer.observe(element);
await dioxus.recv();
observer.disconnect();
"#;

static NEXT_SEEN: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct PlayWhileSeen {
    number: u64,
    is_mounted: Signal<bool>,
    pub is_on_screen: bool,
    pub is_playing: bool,
    pub is_still: bool,
}

impl PlayWhileSeen {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    pub fn selector(&self) -> String {
        let number = self.number;
        format!("[data-ndekoui-seen=\"{number}\"]")
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

fn next_seen_number() -> u64 {
    NEXT_SEEN.fetch_add(1, Ordering::Relaxed)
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

pub fn use_play_while_seen() -> PlayWhileSeen {
    let number = use_hook(next_seen_number);
    let is_mounted = use_signal(|| false);
    let is_in_view = use_signal(|| false);
    let watching = use_hook(|| CopyValue::new(None::<Eval>));
    let is_tab_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    use_effect(move || {
        let has_mounted = is_mounted();
        let is_watching = watching.peek().is_some();
        if !has_mounted || is_watching {
            return;
        }
        let mark = number.to_string();
        let source = WATCH.replace(MARK_SLOT, &mark);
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
    PlayWhileSeen {
        number,
        is_mounted,
        is_on_screen,
        is_playing,
        is_still,
    }
}
