//! React Aria's live announcer: two visually hidden logs at the start of
//! the page's body, one assertive and one polite, where a message is added
//! for screen readers to read and removed a while later. The first message
//! makes the logs and waits a tenth of a second, so screen readers notice
//! them before it arrives. A page script, started at the first message,
//! keeps the logs, since Dioxus desktop and mobile run Rust outside the
//! webview.
//!
//! ```ignore
//! use ndekoui_dioxus::live_announcer::{announce, Politeness, DEFAULT_TIMEOUT_MS};
//!
//! announce("December 2026", Politeness::Assertive, DEFAULT_TIMEOUT_MS);
//! ```
//!
//! [`clear_announcer`] empties a log, as a new value replaces the last one.
//!
//! Ported from `react-aria` 3.53.1 (`LiveAnnouncer`), Apache License 2.0,
//! Copyright 2019 Adobe.

use std::cell::RefCell;

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::Serialize;

/// How long a message stays in its log, in milliseconds.
pub const DEFAULT_TIMEOUT_MS: u64 = 7000;

/// The page side: the logs, made at the first message, with React Aria's
/// style in its order.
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

/// How urgently a message is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Politeness {
    /// Read at once, interrupting.
    Assertive,
    /// Read when the reader is idle.
    Polite,
}

/// One message for the logs.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Message<'a> {
    clear: bool,
    message: &'a str,
    politeness: Politeness,
    timeout_ms: u64,
}

thread_local! {
    /// The page script, once the first message started it.
    static ANNOUNCER: RefCell<Option<Eval>> = const { RefCell::new(None) };
}

/// The page script, started at the first call.
fn announcer() -> Eval {
    let existing = ANNOUNCER.with_borrow(|announcer| *announcer);
    if let Some(existing) = existing {
        return existing;
    }
    let started = document::eval(SCRIPT);
    ANNOUNCER.with_borrow_mut(|announcer| *announcer = Some(started));
    started
}

/// Reads `message` to screen reader users, as React Aria's `announce`.
/// Call it from an event handler or an effect, never while rendering on
/// the server.
pub fn announce(message: &str, politeness: Politeness, timeout_ms: u64) {
    let page = announcer();
    let _ = page.send(Message {
        clear: false,
        message,
        politeness,
        timeout_ms,
    });
}

/// Takes every message out of the log of `politeness`, as React Aria's
/// `clearAnnouncer`. It does nothing before the first message made the
/// logs.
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
