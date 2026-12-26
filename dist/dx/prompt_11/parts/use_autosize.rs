#![allow(dead_code, reason = "each item uses only some of the helpers")]

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

const MARK_SLOT: &str = "__MARK__";

const MAX_SLOT: &str = "__MAX__";

const FIT_SCRIPT: &str = r#"
const field = document.querySelector('[data-ndekoui-autosize="__MARK__"]');
if (!field) {
  return;
}
const maxHeight = __MAX__;
function fit() {
  field.style.height = 'auto';
  const height = Math.min(field.scrollHeight, maxHeight);
  field.style.height = `${height}px`;
}
fit();
if (field.ndekouiWidthWatch) {
  return;
}
let lastWidth = field.offsetWidth;
const watch = new ResizeObserver(() => {
  const width = field.offsetWidth;
  if (width === lastWidth) {
    return;
  }
  lastWidth = width;
  fit();
});
watch.observe(field);
field.ndekouiWidthWatch = watch;
"#;

static NEXT_FIELD: AtomicU64 = AtomicU64::new(0);

fn next_field_number() -> u64 {
    NEXT_FIELD.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq)]
pub struct Autosize {
    number: u64,
    is_mounted: Signal<bool>,
}

impl Autosize {
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn selector(&self) -> String {
        format!("[data-ndekoui-autosize=\"{}\"]", self.number)
    }
}

pub fn use_autosize(value: &str, max_height: f64) -> Autosize {
    let number = use_hook(next_field_number);
    let is_mounted = use_signal(|| false);
    let autosize = Autosize { number, is_mounted };
    let text = value.to_string();
    let fit = use_reactive((&text,), move |(_text,)| {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let mark = number.to_string();
        let limit = max_height.to_string();
        let marked = FIT_SCRIPT.replace(MARK_SLOT, &mark);
        let script = marked.replace(MAX_SLOT, &limit);
        document::eval(&script);
    });
    use_effect(fit);
    autosize
}

pub fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}
