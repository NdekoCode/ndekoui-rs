//! React Aria's live announcer: two visually hidden logs at the start of
//! the page's body, one assertive and one polite, where a message is added
//! for screen readers to read and removed a while later. The first message
//! makes the logs and waits a tenth of a second, so screen readers notice
//! them before it arrives.
//!
//! ```ignore
//! use ndekoui_leptos::live_announcer::{announce, Politeness, DEFAULT_TIMEOUT_MS};
//!
//! announce("December 2026", Politeness::Assertive, DEFAULT_TIMEOUT_MS);
//! ```
//!
//! [`clear_announcer`] empties a log, as a new value replaces the last one.
//!
//! Ported from `react-aria` 3.53.1 (`LiveAnnouncer`), Apache License 2.0,
//! Copyright 2019 Adobe. THIRD_PARTY_NOTICES.md holds the notice.

use std::cell::RefCell;
use std::time::Duration;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// How long a message stays in its log, in milliseconds.
pub const DEFAULT_TIMEOUT_MS: u64 = 7000;

/// How long the first message waits for the new logs, in milliseconds.
const FIRST_MESSAGE_DELAY_MS: u64 = 100;

/// The hidden logs' style, in React Aria's order.
const HIDDEN_STYLE: [(&str, &str); 10] = [
    ("border", "0"),
    ("clip", "rect(0 0 0 0)"),
    ("clip-path", "inset(50%)"),
    ("height", "1px"),
    ("margin", "-1px"),
    ("overflow", "hidden"),
    ("padding", "0"),
    ("position", "absolute"),
    ("width", "1px"),
    ("white-space", "nowrap"),
];

/// How urgently a message is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Politeness {
    /// Read at once, interrupting.
    Assertive,
    /// Read when the reader is idle.
    Polite,
}

/// The announcer's logs.
struct Announcer {
    node: HtmlElement,
    assertive_log: Element,
    polite_log: Element,
}

thread_local! {
    static ANNOUNCER: RefCell<Option<Announcer>> = const { RefCell::new(None) };
}

/// A log for `politeness`.
fn create_log(document: &web_sys::Document, politeness: &str) -> Option<Element> {
    let log = document.create_element("div").ok()?;
    let _ = log.set_attribute("role", "log");
    let _ = log.set_attribute("aria-live", politeness);
    let _ = log.set_attribute("aria-relevant", "additions");
    Some(log)
}

/// Makes the logs and puts them at the start of the body.
fn create_announcer() -> Option<Announcer> {
    let document = document();
    let node = document.create_element("div").ok()?;
    let node: HtmlElement = node.dyn_into().ok()?;
    let _ = node.set_attribute("data-live-announcer", "true");
    let style = node.style();
    for (property, value) in HIDDEN_STYLE {
        let _ = style.set_property(property, value);
    }
    let assertive_log = create_log(&document, "assertive")?;
    let _ = node.append_child(&assertive_log);
    let polite_log = create_log(&document, "polite")?;
    let _ = node.append_child(&polite_log);
    let body = document.body()?;
    let _ = body.prepend_with_node_1(&node);
    Some(Announcer {
        node,
        assertive_log,
        polite_log,
    })
}

impl Announcer {
    /// The log of `politeness`.
    fn log(&self, politeness: Politeness) -> &Element {
        match politeness {
            Politeness::Assertive => &self.assertive_log,
            Politeness::Polite => &self.polite_log,
        }
    }

    /// Empties the log of `politeness`.
    fn clear(&self, politeness: Politeness) {
        let log = self.log(politeness);
        log.set_inner_html("");
    }

    /// Adds `message` to its log and takes it out after `timeout_ms`.
    fn announce(&self, message: &str, politeness: Politeness, timeout_ms: u64) {
        let Ok(entry) = document().create_element("div") else {
            return;
        };
        entry.set_text_content(Some(message));
        let log = self.log(politeness);
        let _ = log.append_child(&entry);
        let is_empty = message.is_empty();
        if is_empty {
            return;
        }
        set_timeout(move || entry.remove(), Duration::from_millis(timeout_ms));
    }
}

/// Reads `message` to screen reader users, as React Aria's `announce`.
pub fn announce(message: &str, politeness: Politeness, timeout_ms: u64) {
    let is_new = ANNOUNCER.with_borrow_mut(|announcer| {
        if announcer.is_some() {
            return false;
        }
        *announcer = create_announcer();
        true
    });
    if !is_new {
        ANNOUNCER.with_borrow(|announcer| {
            if let Some(announcer) = announcer {
                announcer.announce(message, politeness, timeout_ms);
            }
        });
        return;
    }
    let message = message.to_string();
    let first_message = move || {
        ANNOUNCER.with_borrow(|announcer| {
            let Some(announcer) = announcer else {
                return;
            };
            let is_attached = announcer.node.is_connected();
            if is_attached {
                announcer.announce(&message, politeness, timeout_ms);
            }
        });
    };
    set_timeout(first_message, Duration::from_millis(FIRST_MESSAGE_DELAY_MS));
}

/// Takes every message out of the log of `politeness`, as React Aria's
/// `clearAnnouncer`. It does nothing before the first message made the
/// logs.
pub fn clear_announcer(politeness: Politeness) {
    ANNOUNCER.with_borrow(|announcer| {
        if let Some(announcer) = announcer {
            announcer.clear(politeness);
        }
    });
}
