use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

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
    static IS_LISTENING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn listen_for_changes() {
    let is_listening = IS_LISTENING.get();
    if is_listening {
        return;
    }
    IS_LISTENING.set(true);
    let _ = document::eval(CHANGE_CLOCK);
}

const MARK_SLOT: &str = "__MARK__";
const PROPERTIES_SLOT: &str = "__PROPERTIES__";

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

static NEXT_MOVES: AtomicU64 = AtomicU64::new(0);

pub fn use_moves_mark() -> String {
    use_hook(|| {
        let number = NEXT_MOVES.fetch_add(1, Ordering::Relaxed);
        number.to_string()
    })
}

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

pub(super) fn js_list(properties: &[&str]) -> String {
    let mut quoted = Vec::new();
    for property in properties {
        let item = format!("\"{property}\"");
        quoted.push(item);
    }
    let joined = quoted.join(",");
    format!("[{joined}]")
}
