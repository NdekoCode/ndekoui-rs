//! A script a component runs in the page for as long as it lives, since
//! Dioxus desktop and mobile run Rust outside the webview.
//!
//! ```ignore
//! let page = use_page_script(FOLLOW, move |point: (f64, f64)| aim(point));
//! rsx! {
//!     div {
//!         "data-ndekoui-script": page.mark(),
//!         onmounted: move |event| page.on_mounted(event),
//!     }
//! }
//! ```
//!
//! The script finds its element as `element` and may use:
//!
//! - `listen(target, kind, handler, options)`: a listener, passive unless
//!   `options` say otherwise;
//! - `onClose(task)`: what to do when the script stops;
//! - `registerProperty(name, syntax, inherits, initialValue)`: gives a
//!   custom property a type, so transitions and keyframes can move it;
//! - `onTold`: set it to a function to receive what `tell` sends;
//! - `dioxus.send(message)`: hands `message` to the component.
//!
//! It starts once the element has mounted, starts again when its source
//! changes, and stops when the component goes away.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::de::DeserializeOwned;

/// Where the script takes the mark of its element.
const MARK_SLOT: &str = "__MARK__";
/// What tells a script to stop.
const CLOSE: &str = "close";

/// What every script starts with. It waits for a frame, so Dioxus has
/// written the marks of this render to the page.
const OPENING: &str = r#"
const closing = [];
let onTold = null;
function onClose(task) {
  closing.push(task);
}
function listen(target, kind, handler, options = { passive: true }) {
  target.addEventListener(kind, handler, options);
  onClose(() => target.removeEventListener(kind, handler, options));
}
function registerProperty(name, syntax, inherits, initialValue) {
  try {
    CSS.registerProperty({ name, syntax, inherits, initialValue });
  } catch {
    return;
  }
}
await new Promise(requestAnimationFrame);
"#;

/// How a script finds the element of its component.
const FIND_ELEMENT: &str = r#"
const element = document.querySelector(`[data-ndekoui-script="__MARK__"]`);
if (!element) {
  return;
}
"#;

/// What every script ends with: it listens to the component until told to
/// stop, then cleans up after itself.
const CLOSING: &str = r#"
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  onTold?.(message);
}
for (const task of closing) {
  task();
}
"#;

/// The number of the next element that carries a script.
static NEXT_SCRIPT: AtomicU64 = AtomicU64::new(0);

fn next_script_number() -> u64 {
    NEXT_SCRIPT.fetch_add(1, Ordering::Relaxed)
}

/// The script a component runs, with what it runs and was last told.
#[derive(Clone, Copy, PartialEq)]
pub struct RunningScript {
    running: CopyValue<Option<Eval>>,
    source: CopyValue<Option<String>>,
    told: CopyValue<Option<String>>,
}

impl RunningScript {
    /// Hands `message` to the script's `onTold`, unless it was the last one
    /// the script received.
    pub fn tell(&self, message: &str) {
        let running = *self.running.peek();
        let Some(running) = running else {
            return;
        };
        let last = self.told.cloned();
        let is_known = last.as_deref() == Some(message);
        if is_known {
            return;
        }
        let mut told = self.told;
        told.set(Some(message.to_string()));
        let _ = running.send(message);
    }

    fn stop(self) {
        let mut running = self.running;
        let Ok(mut kept) = running.try_write() else {
            return;
        };
        let stopped = kept.take();
        let Some(stopped) = stopped else {
            return;
        };
        let _ = stopped.send(CLOSE);
    }

    /// Runs `source` in place of the last one, unless it is the same.
    fn follow<T: DeserializeOwned + 'static>(
        self,
        source: Option<String>,
        on_message: Callback<T>,
    ) {
        let is_known = *self.source.peek() == source;
        if is_known {
            return;
        }
        self.stop();
        if let Some(source) = &source {
            let script = format!("{OPENING}{source}{CLOSING}");
            let started = document::eval(&script);
            let mut running = self.running;
            running.set(Some(started));
            spawn(receive(started, on_message));
        }
        let mut told = self.told;
        told.set(None);
        let mut kept = self.source;
        kept.set(source);
    }
}

async fn receive<T: DeserializeOwned + 'static>(mut script: Eval, on_message: Callback<T>) {
    loop {
        let received = script.recv::<T>().await;
        let Ok(message) = received else {
            return;
        };
        on_message.call(message);
    }
}

/// Runs `source` in the page, once there is one, and hands what it sends to
/// `on_message`. Give it a source only once the elements it looks for have
/// mounted: nothing mounts on the server, so nothing runs there.
pub fn use_running_script<T: DeserializeOwned + 'static>(
    source: Option<String>,
    on_message: impl FnMut(T) + 'static,
) -> RunningScript {
    let on_message = use_callback(on_message);
    let script = use_hook(|| RunningScript {
        running: CopyValue::new(None),
        source: CopyValue::new(None),
        told: CopyValue::new(None),
    });
    use_drop(move || script.stop());
    script.follow(source, on_message);
    script
}

/// An element with a script: write `"data-ndekoui-script": page.mark()` on
/// it and hand its `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct PageScript {
    number: u64,
    is_mounted: Signal<bool>,
    script: RunningScript,
}

impl PageScript {
    /// The value of the element's `data-ndekoui-script` attribute. It comes
    /// once the element has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let mark = self.number.to_string();
        Some(mark)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Hands `message` to the script's `onTold`, unless it was the last one
    /// the script received.
    pub fn tell(&self, message: &str) {
        self.script.tell(message);
    }
}

/// Runs `body` on the element that takes the mark, and hands what it sends
/// to `on_message`. Call it on every render.
pub fn use_page_script<T: DeserializeOwned + 'static>(
    body: &str,
    on_message: impl FnMut(T) + 'static,
) -> PageScript {
    let number = use_hook(next_script_number);
    let is_mounted = use_signal(|| false);
    let has_mounted = is_mounted();
    let source = has_mounted.then(|| {
        let mark = number.to_string();
        let finder = FIND_ELEMENT.replace(MARK_SLOT, &mark);
        format!("{finder}{body}")
    });
    let script = use_running_script(source, on_message);
    PageScript {
        number,
        is_mounted,
        script,
    }
}
