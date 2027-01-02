use std::sync::atomic::{AtomicU64, Ordering};

use gpui::KeyDownEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;

static NEXT_FIELD: AtomicU64 = AtomicU64::new(0);

fn next_field_number() -> u64 {
    NEXT_FIELD.fetch_add(1, Ordering::Relaxed)
}

/// A field as tall as its text, up to a height.
#[derive(Clone, Copy, PartialEq)]
pub struct Autosize {
    number: u64,
    max_height: f64,
}

impl Autosize {
    pub fn data_name(&self) -> String {
        format!("autosize={}", self.number)
    }
    pub fn grows_to(&self) -> f64 {
        self.max_height
    }
    pub fn selector(&self) -> String {
        format!("[data-autosize=\"{}\"]", self.number)
    }
}

#[track_caller]
pub fn use_autosize(window: &mut Window, cx: &mut App, _value: &str, max_height: f64) -> Autosize {
    let number = use_hook(window, cx, next_field_number);
    Autosize { number, max_height }
}

pub fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(&event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}
