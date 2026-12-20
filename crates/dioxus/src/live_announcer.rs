use std::cell::RefCell;

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::Serialize;

pub const DEFAULT_TIMEOUT_MS: u64 = 7000;

const SCRIPT: &str = r#"
const firstMessageDelayMs = 100;
const hiddenStyle = [
  ["border", "0"],
  ["clip", "rect(0 0 0 0)"],
  ["clip-path", "inset(50%)"],
  ["height", "1px"],
  ["margin", "-1px"],
  ["overflow", "hidden"],
  ["padding", "0"],
  ["position", "absolute"],
  ["width", "1px"],
  ["white-space", "nowrap"],
];
const createLog = (politeness) => {
  const log = document.createElement("div");
  log.setAttribute("role", "log");
  log.setAttribute("aria-live", politeness);
  log.setAttribute("aria-relevant", "additions");
  return log;
};
const node = document.createElement("div");
node.setAttribute("data-live-announcer", "true");
for (const [property, value] of hiddenStyle) {
  node.style.setProperty(property, value);
}
const logs = { assertive: createLog("assertive"), polite: createLog("polite") };
node.appendChild(logs.assertive);
node.appendChild(logs.polite);
document.body.prepend(node);
const announce = ({ clear, message, politeness, timeoutMs }) => {
  if (clear) {
    logs[politeness].innerHTML = "";
    return;
  }
  const entry = document.createElement("div");
  entry.textContent = message;
  logs[politeness].appendChild(entry);
  if (message === "") {
    return;
  }
  setTimeout(() => entry.remove(), timeoutMs);
};
const first = await dioxus.recv();
setTimeout(() => {
  if (node.isConnected) {
    announce(first);
  }
}, firstMessageDelayMs);
for (;;) {
  announce(await dioxus.recv());
}
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Politeness {
    Assertive,
    Polite,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Message<'a> {
    clear: bool,
    message: &'a str,
    politeness: Politeness,
    timeout_ms: u64,
}

thread_local! {
    static ANNOUNCER: RefCell<Option<Eval>> = const { RefCell::new(None) };
}

fn announcer() -> Eval {
    let existing = ANNOUNCER.with_borrow(|announcer| *announcer);
    if let Some(existing) = existing {
        return existing;
    }
    let started = document::eval(SCRIPT);
    ANNOUNCER.with_borrow_mut(|announcer| *announcer = Some(started));
    started
}

pub fn announce(message: &str, politeness: Politeness, timeout_ms: u64) {
    let page = announcer();
    let _ = page.send(Message {
        clear: false,
        message,
        politeness,
        timeout_ms,
    });
}

pub fn clear_announcer(politeness: Politeness) {
    let existing = ANNOUNCER.with_borrow(|announcer| *announcer);
    let Some(page) = existing else {
        return;
    };
    let _ = page.send(Message {
        clear: true,
        message: "",
        politeness,
        timeout_ms: 0,
    });
}
