//! When a card turns into another view, the control a person just used is
//! gone and focus would fall to the page. If focus was inside the card, it
//! goes to the last element marked `data-hand-off` once the new view is in
//! place; a demonstration never had focus there, so it never moves it.
//! Scripts read and move the focus in the page, since Dioxus desktop and
//! mobile run Rust outside the webview.

use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

/// Where the scripts take the mark of the card's root.
const MARK_SLOT: &str = "__MARK__";

/// Notes on the root whether it holds the focus now. Scripts and page
/// changes run in the order they are sent, so this reads the focus before
/// the view changes.
const MARK_FOCUS: &str = r#"
const root = document.querySelector(`[data-ndekoui-hand-off="__MARK__"]`);
if (root) {
  root.__ndekouiHandOff = root.contains(document.activeElement);
}
"#;

/// Focuses the last hand-off stop of the root, when it held the focus.
const HAND_OFF: &str = r#"
const root = document.querySelector(`[data-ndekoui-hand-off="__MARK__"]`);
if (!root || !root.__ndekouiHandOff) {
  return;
}
root.__ndekouiHandOff = false;
const stops = root.querySelectorAll("[data-hand-off]");
stops[stops.length - 1]?.focus();
"#;

/// The card's root and the mark that asks for a hand-off. Give the root
/// `mark()` as its `data-ndekoui-hand-off` attribute, and its `onmounted`
/// event.
#[derive(Clone, Copy, PartialEq)]
pub struct FocusHandOff {
    mark: Signal<String>,
    is_mounted: Signal<bool>,
}

impl FocusHandOff {
    /// The root's `data-ndekoui-hand-off` attribute, once it has mounted,
    /// so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let mark = (self.mark)();
        Some(mark)
    }

    /// Give it the root's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Call it before the view changes: the next view takes the focus only
    /// when the card holds it now.
    pub fn mark_if_focus_inside(&self) {
        let mark = self.mark.peek().clone();
        let script = MARK_FOCUS.replace(MARK_SLOT, &mark);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }
}

fn hand_off(mark: &str) {
    let script = HAND_OFF.replace(MARK_SLOT, mark);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// Hands the focus to the new view each time `phase` changes, when the
/// card held it before.
pub fn use_focus_hand_off(phase: String) -> FocusHandOff {
    let id = use_id();
    let mark = use_signal(|| id);
    let is_mounted = use_signal(|| false);
    // Effects run after the new view is drawn, and never on the server.
    use_effect(use_reactive!(|phase| {
        let _changed = phase;
        let current = mark.peek().clone();
        hand_off(&current);
    }));
    FocusHandOff { mark, is_mounted }
}
