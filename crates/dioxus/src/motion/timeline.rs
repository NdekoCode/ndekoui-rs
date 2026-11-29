//! The page's change clock for Dioxus. Motion asks for its animations as
//! soon as React has drawn the change, which takes it a few milliseconds
//! after a click, while Rust may take longer to reach the part that moves.
//! So a move is dated from the moment its change began: the input event
//! that started it, or the end of the move it follows, until the page
//! draws its next frame. The clock lives in the page, as a script, since
//! Dioxus desktop and mobile run Rust outside the webview.

use std::cell::Cell;

use dioxus::prelude::*;

/// Puts the change clock on the page once, as `window.__ndekouiChangeClock`:
/// `mark()` notes that a change begins now, and `start()` gives the moment
/// a move asked for now starts from, which is when its change began, or now
/// when no change is pending or it began more than 40ms ago, as motion
/// starts an animation asked for more than 40ms before it could run. Each
/// input event of the page marks a change, and the page's next frame
/// forgets it. Scripts that date moves begin with it.
pub(super) const CHANGE_CLOCK: &str = r#"
const MAX_START_DELAY_MS = 40;
const CHANGE_EVENTS = [
  "pointerdown",
  "pointerup",
  "pointerover",
  "pointerout",
  "click",
  "keydown",
  "keyup",
  "input",
  "change",
  "focusin",
  "focusout",
];
function createChangeClock() {
  const clock = { change: null, next: 0 };
  clock.mark = () => {
    const number = clock.next;
    clock.next += 1;
    const beganAt = performance.now();
    clock.change = { number, beganAt };
    requestAnimationFrame(() => {
      const isSame = clock.change?.number === number;
      if (isSame) {
        clock.change = null;
      }
    });
  };
  clock.start = () => {
    const now = performance.now();
    const change = clock.change;
    if (!change) {
      return now;
    }
    const delay = now - change.beganAt;
    const isTooLate = delay > MAX_START_DELAY_MS;
    if (isTooLate) {
      return now;
    }
    return change.beganAt;
  };
  const options = { capture: true, passive: true };
  for (const name of CHANGE_EVENTS) {
    window.addEventListener(name, clock.mark, options);
  }
  return clock;
}
const hasClock = Boolean(window.__ndekouiChangeClock);
if (!hasClock) {
  window.__ndekouiChangeClock = createChangeClock();
}
const clock = window.__ndekouiChangeClock;
"#;

thread_local! {
    /// Whether this thread has put the change clock on its page.
    static IS_LISTENING: Cell<bool> = const { Cell::new(false) };
}

/// Puts the change clock on the page, once, so the input events before the
/// first move are marked too. Call it from an effect.
pub(super) fn listen_for_changes() {
    let is_listening = IS_LISTENING.get();
    if is_listening {
        return;
    }
    IS_LISTENING.set(true);
    let _ = document::eval(CHANGE_CLOCK);
}

/// CSS property names as a JavaScript list, such as
/// `["transform","filter"]`.
pub(super) fn js_list(properties: &[&str]) -> String {
    let mut quoted = Vec::new();
    for property in properties {
        let item = format!("\"{property}\"");
        quoted.push(item);
    }
    let joined = quoted.join(",");
    format!("[{joined}]")
}
