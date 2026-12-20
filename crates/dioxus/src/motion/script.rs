use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::de::DeserializeOwned;

const MARK_SLOT: &str = "__MARK__";
const CLOSE: &str = "close";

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

const FIND_ELEMENT: &str = r#"
const element = document.querySelector(`[data-ndekoui-script="__MARK__"]`);
if (!element) {
  return;
}
"#;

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

static NEXT_SCRIPT: AtomicU64 = AtomicU64::new(0);

fn next_script_number() -> u64 {
    NEXT_SCRIPT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq)]
pub struct RunningScript {
    running: CopyValue<Option<Eval>>,
    source: CopyValue<Option<String>>,
    told: CopyValue<Option<String>>,
}

impl RunningScript {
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

#[derive(Clone, Copy, PartialEq)]
pub struct PageScript {
    number: u64,
    is_mounted: Signal<bool>,
    script: RunningScript,
}

impl PageScript {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let mark = self.number.to_string();
        Some(mark)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn tell(&self, message: &str) {
        self.script.tell(message);
    }
}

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
