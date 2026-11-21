//! A list that keeps its newest content in view, for Dioxus, as
//! use-stick-to-bottom 1.1.6 holds ndekoui's chat container to its bottom.
//!
//! A script follows the list in the page, since Dioxus desktop and mobile
//! run Rust outside the webview: it reads the element that scrolls, its
//! scroll and wheel events and its content's height, plays each scroll to
//! the bottom one animation frame at a time, as `stick_to_bottom` in
//! `ndekoui-core` decides them, and sends back what the list shows. The
//! element that scrolls and the content carry their marks once they have
//! mounted, so the server render has none.
//!
//! ```ignore
//! let stick = use_stick_to_bottom(behaviours);
//! rsx! {
//!     div {
//!         "data-ndekoui-stick": stick.scroll_mark(),
//!         onmounted: move |event| stick.on_mounted(event),
//!         div { "data-ndekoui-stick-content": stick.content_mark(), {children} }
//!     }
//! }
//! ```
//!
//! Ported from `use-stick-to-bottom` 1.1.6, MIT License, Copyright (c)
//! 2024 - present StackBlitz. THIRD_PARTY_NOTICES.md holds the full notice.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
pub use ndekoui_core::stick_to_bottom::{ScrollBehaviour, ScrollSpring, StickBehaviours};
use serde::{Deserialize, Serialize};

/// The script that follows the list in the page.
const SCRIPT: &str = include_str!("stick_to_bottom.js");
/// Where the script takes the mark of the list it follows.
const MARK_SLOT: &str = "__MARK__";
/// How the script names a scroll that jumps.
const INSTANT: &str = "instant";

/// The number of the next list, for its marks.
static NEXT_STICK: AtomicU64 = AtomicU64::new(0);

/// A list that sticks to its bottom: give the element that scrolls
/// `scroll_mark()` and its `onmounted` event, and the content inside it
/// `content_mark()`, then read `is_at_bottom()`.
#[derive(Clone, Copy, PartialEq)]
pub struct StickToBottom {
    number: u64,
    is_mounted: Signal<bool>,
    at_bottom: Signal<bool>,
    near_bottom: Signal<bool>,
    escaped: Signal<bool>,
    behaviours: CopyValue<StickBehaviours>,
    script: CopyValue<Option<Eval>>,
}

/// A behaviour as the script reads it: `"instant"`, or a spring.
#[derive(Serialize)]
#[serde(untagged)]
enum PageBehaviour {
    Instant(&'static str),
    Spring {
        damping: f64,
        stiffness: f64,
        mass: f64,
    },
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageMessage {
    Options {
        initial: PageBehaviour,
        resize: PageBehaviour,
    },
    Scroll {
        behaviour: PageBehaviour,
    },
    Stop,
    Close,
}

/// What the list shows, as the script sends it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShownMessage {
    at_bottom: bool,
    near_bottom: bool,
    escaped: bool,
}

impl StickToBottom {
    /// The value of the `data-ndekoui-stick` attribute of the element that
    /// scrolls, once it has mounted, so the server render matches React's.
    pub fn scroll_mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

    /// The value of the `data-ndekoui-stick-content` attribute of the
    /// content, once the element that scrolls has mounted.
    pub fn content_mark(&self) -> Option<String> {
        mark_once_mounted(self.number, self.is_mounted)
    }

    /// Give it the `onmounted` event of the element that scrolls.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Whether the list shows its bottom: it holds to it, or it is near it,
    /// as use-stick-to-bottom's `isAtBottom`. It follows as it changes.
    pub fn is_at_bottom(&self) -> bool {
        let at_bottom = self.at_bottom;
        at_bottom()
    }

    /// Whether the list was near its bottom at its last scroll or resize.
    pub fn is_near_bottom(&self) -> bool {
        let near_bottom = self.near_bottom;
        near_bottom()
    }

    /// Whether the reader scrolled away from the bottom.
    pub fn escaped_from_lock(&self) -> bool {
        let escaped = self.escaped;
        escaped()
    }

    /// Springs down to the bottom and holds to it again, as
    /// `scrollToBottom()`.
    pub fn scroll_to_bottom(&self) {
        self.scroll_to_bottom_with(ScrollBehaviour::SMOOTH);
    }

    /// Scrolls down to the bottom with `behaviour` and holds to it again,
    /// as `scrollToBottom(animation)`.
    pub fn scroll_to_bottom_with(&self, behaviour: ScrollBehaviour) {
        let behaviour = page_behaviour_of(behaviour);
        let message = PageMessage::Scroll { behaviour };
        self.send(&message);
    }

    /// Lets go of the bottom, as `stopScroll`.
    pub fn stop_scroll(&self) {
        self.send(&PageMessage::Stop);
    }

    /// Starts the script, once the elements carry their marks.
    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let mark = self.number.to_string();
        let source = SCRIPT.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let behaviours = *self.behaviours.peek();
        let opening = options_message_of(behaviours);
        let _ = script.send(opening);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    fn send_options(self, behaviours: StickBehaviours) {
        let message = options_message_of(behaviours);
        self.send(&message);
    }

    fn send(self, message: &PageMessage) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }

    fn close(self) {
        self.send(&PageMessage::Close);
    }

    fn receive(self, message: ShownMessage) {
        set_if_changed(self.at_bottom, message.at_bottom);
        set_if_changed(self.near_bottom, message.near_bottom);
        set_if_changed(self.escaped, message.escaped);
    }
}

/// Keeps the element that carries `scroll_mark()` at its bottom while its
/// content grows, as use-stick-to-bottom's `useStickToBottom`, until the
/// reader scrolls away. `behaviours` says how the list follows its content.
pub fn use_stick_to_bottom(behaviours: StickBehaviours) -> StickToBottom {
    let number = use_hook(next_stick_number);
    let is_mounted = use_signal(|| false);
    let at_bottom = use_signal(|| true);
    let near_bottom = use_signal(|| false);
    let escaped = use_signal(|| false);
    let mut latest = use_hook(|| CopyValue::new(behaviours));
    latest.set(behaviours);
    let script = use_hook(|| CopyValue::new(None));
    let stick = StickToBottom {
        number,
        is_mounted,
        at_bottom,
        near_bottom,
        escaped,
        behaviours: latest,
        script,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            stick.open();
        }
    });
    let follow = use_reactive((&behaviours,), move |(behaviours,)| {
        stick.send_options(behaviours);
    });
    use_effect(follow);
    use_drop(move || stick.close());
    stick
}

/// Reads the script's messages for as long as the list lives.
async fn listen(stick: StickToBottom, mut script: Eval) {
    loop {
        let received = script.recv::<ShownMessage>().await;
        match received {
            Ok(message) => stick.receive(message),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn page_behaviour_of(behaviour: ScrollBehaviour) -> PageBehaviour {
    match behaviour {
        ScrollBehaviour::Instant => PageBehaviour::Instant(INSTANT),
        ScrollBehaviour::Spring(spring) => PageBehaviour::Spring {
            damping: spring.damping,
            stiffness: spring.stiffness,
            mass: spring.mass,
        },
    }
}

fn options_message_of(behaviours: StickBehaviours) -> PageMessage {
    let initial = page_behaviour_of(behaviours.initial);
    let resize = page_behaviour_of(behaviours.resize);
    PageMessage::Options { initial, resize }
}

fn set_if_changed(signal: Signal<bool>, value: bool) {
    let mut signal = signal;
    let current = signal.try_peek().map(|current| *current);
    let is_same = current == Ok(value);
    if is_same {
        return;
    }
    let _ = signal.try_write().map(|mut current| *current = value);
}

fn mark_once_mounted(number: u64, is_mounted: Signal<bool>) -> Option<String> {
    let has_mounted = is_mounted();
    if !has_mounted {
        return None;
    }
    let value = number.to_string();
    Some(value)
}

fn next_stick_number() -> u64 {
    NEXT_STICK.fetch_add(1, Ordering::Relaxed)
}
