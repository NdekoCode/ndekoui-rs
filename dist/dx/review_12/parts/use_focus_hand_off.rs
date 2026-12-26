use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

const MARK_SLOT: &str = "__MARK__";

const MARK_FOCUS: &str = r#"
const root = document.querySelector(`[data-ndekoui-hand-off="__MARK__"]`);
if (root) {
  root.__ndekouiHandOff = root.contains(document.activeElement);
}
"#;

const HAND_OFF: &str = r#"
const root = document.querySelector(`[data-ndekoui-hand-off="__MARK__"]`);
if (!root || !root.__ndekouiHandOff) {
  return;
}
root.__ndekouiHandOff = false;
const stops = root.querySelectorAll("[data-hand-off]");
stops[stops.length - 1]?.focus();
"#;

#[derive(Clone, Copy, PartialEq)]
pub struct FocusHandOff {
    mark: Signal<String>,
    is_mounted: Signal<bool>,
}

impl FocusHandOff {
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

    pub fn mark_if_focus_inside(&self) {
        let mark = self.mark.peek().clone();
        let script = MARK_FOCUS.replace(MARK_SLOT, &mark);
        let _ = document::eval(&script);
    }
}

fn hand_off(mark: &str) {
    let script = HAND_OFF.replace(MARK_SLOT, mark);
    let _ = document::eval(&script);
}

pub fn use_focus_hand_off(phase: String) -> FocusHandOff {
    let id = use_id();
    let mark = use_signal(|| id);
    let is_mounted = use_signal(|| false);
    use_effect(use_reactive!(|phase| {
        let _changed = phase;
        let current = mark.peek().clone();
        hand_off(&current);
    }));
    FocusHandOff { mark, is_mounted }
}
