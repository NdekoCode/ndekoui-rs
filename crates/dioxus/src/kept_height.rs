use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;

const SCRIPT: &str = include_str!("kept_height.js");
const MARK_SLOT: &str = "__MARK__";
const CLOSE: &str = "close";

static NEXT_BOX: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct KeptBox {
    number: u64,
    is_mounted: Signal<bool>,
    script: CopyValue<Option<Eval>>,
}

impl KeptBox {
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
}

pub fn use_kept_height() -> KeptBox {
    let number = use_hook(next_box_number);
    let is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None));
    let kept = KeptBox {
        number,
        is_mounted,
        script,
    };
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            kept.open();
        }
    });
    use_drop(move || kept.close());
    kept
}

fn next_box_number() -> u64 {
    NEXT_BOX.fetch_add(1, Ordering::Relaxed)
}
