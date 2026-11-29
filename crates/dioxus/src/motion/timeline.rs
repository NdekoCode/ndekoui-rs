//! The page's change clock for Dioxus. Motion asks for its animations as
//! soon as React has drawn the change, which takes it a few milliseconds
//! after a click, while Rust may take longer to reach the part that moves.
//! So a move is dated from the moment its change began: the input event
//! that started it, or the end of the move it follows, until the page
//! draws its next frame. The clock lives in the page, as a script, since
//! Dioxus desktop and mobile run Rust outside the webview.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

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

/// Where the script takes the mark of the element it dates.
const MARK_SLOT: &str = "__MARK__";
/// Where the script takes the properties it dates, as a list.
const PROPERTIES_SLOT: &str = "__PROPERTIES__";

/// Gives the element marked `__MARK__` the look it receives, after the page
/// has computed its current look, then dates the CSS transitions this
/// starts on `__PROPERTIES__` from the moment their change began, and
/// answers how long ago that was, in milliseconds. It follows the change
/// clock's script.
const DATE_LOOK: &str = r#"
const look = await dioxus.recv();
let elapsed = 0;
const selector = `[data-ndekoui-moves="__MARK__"]`;
const element = document.querySelector(selector);
const properties = __PROPERTIES__;
if (element) {
  element.getBoundingClientRect();
  const start = clock.start();
  element.setAttribute("style", look);
  const canList = Boolean(element.getAnimations);
  if (canList) {
    for (const animation of element.getAnimations()) {
      const isMoving = properties.includes(animation.transitionProperty);
      if (isMoving) {
        animation.startTime = start;
      }
    }
  }
  elapsed = performance.now() - start;
}
return elapsed;
"#;

/// The number of the next element marked for `date_look_from_change`.
static NEXT_MOVES: AtomicU64 = AtomicU64::new(0);

/// A mark for an element whose look `date_look_from_change` sets: write
/// `"data-ndekoui-moves": mark` on the element once it has mounted, so the
/// server render matches React's.
pub fn use_moves_mark() -> String {
    use_hook(|| {
        let number = NEXT_MOVES.fetch_add(1, Ordering::Relaxed);
        number.to_string()
    })
}

/// Gives the element marked `mark` its `look`, then dates the CSS
/// transitions this starts on `properties` from the moment their change
/// began, as motion dates its animations, so the first frame the page
/// draws shows them under way. Render the same look afterwards, so the
/// element keeps it. Gives how long ago the change began, in milliseconds,
/// so a wait for the end of the moves can be shortened by it. The first
/// call also puts the change clock on the page. A renderer without scripts
/// gives the element nothing, and the render brings the look.
pub async fn date_look_from_change(mark: &str, look: &str, properties: &[&str]) -> f64 {
    IS_LISTENING.set(true);
    let list = js_list(properties);
    let script = DATE_LOOK.replace(MARK_SLOT, mark);
    let script = script.replace(PROPERTIES_SLOT, &list);
    let script = format!("{CHANGE_CLOCK}{script}");
    let dating = document::eval(&script);
    let _ = dating.send(look);
    let answer = dating.join::<f64>().await;
    answer.unwrap_or_default()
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
