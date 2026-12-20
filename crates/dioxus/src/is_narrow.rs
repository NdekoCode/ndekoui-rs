use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::is_narrow::is_narrow_at;
use serde::Deserialize;

const SCRIPT: &str = include_str!("is_narrow.js");
const MARK_SLOT: &str = "__MARK__";
const CLOSE: &str = "close";

static NEXT_ELEMENT: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Resize {
    width: f64,
    root_font_size: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct NarrowBox {
    number: u64,
    breakpoint_rem: f64,
    is_mounted: Signal<bool>,
    is_narrow: Signal<bool>,
    script: CopyValue<Option<Eval>>,
}

impl NarrowBox {
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn is_narrow(&self) -> bool {
        (self.is_narrow)()
    }

    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let mark = self.number.to_string();
        let source = SCRIPT.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    fn close(self) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(CLOSE);
    }

    fn receive(self, resize: Resize) {
        let is_below = is_narrow_at(resize.width, self.breakpoint_rem, resize.root_font_size);
        let mut is_narrow = self.is_narrow;
        let current = is_narrow.try_peek().map(|current| *current);
        let is_same = current == Ok(is_below);
        if is_same {
            return;
        }
        let _ = is_narrow.try_write().map(|mut current| *current = is_below);
    }
}

pub fn use_is_narrow(breakpoint_rem: f64) -> NarrowBox {
    let number = use_hook(next_element_number);
    let is_mounted = use_signal(|| false);
    let is_narrow = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None));
    let narrow = NarrowBox {
        number,
        breakpoint_rem,
        is_mounted,
        is_narrow,
        script,
    };
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            narrow.open();
        }
    });
    use_drop(move || narrow.close());
    narrow
}

async fn listen(narrow: NarrowBox, mut script: Eval) {
    loop {
        let received = script.recv::<Resize>().await;
        match received {
            Ok(resize) => narrow.receive(resize),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn next_element_number() -> u64 {
    NEXT_ELEMENT.fetch_add(1, Ordering::Relaxed)
}
