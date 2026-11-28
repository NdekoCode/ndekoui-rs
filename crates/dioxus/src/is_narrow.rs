//! Whether an element is narrower than a breakpoint, for Dioxus, as
//! ndekoui's `useIsNarrow`.
//!
//! The layout folds with container variants in CSS. This tells the code
//! the same thing, for what CSS cannot do: mount one copy of a panel, or
//! make the page behind an open sheet inert.
//!
//! A script follows the element in the page, since Dioxus desktop and
//! mobile run Rust outside the webview: a `ResizeObserver` sends each
//! content width with the root font size, and `is_narrow` in
//! `ndekoui-core` decides. The element carries its mark once it has
//! mounted, so the server render has none.
//!
//! ```ignore
//! let shell = use_is_narrow(48.0);
//! rsx! {
//!     div {
//!         "data-ndekoui-narrow": shell.mark(),
//!         onmounted: move |event| shell.on_mounted(event),
//!         if shell.is_narrow() { "narrow" }
//!     }
//! }
//! ```

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::is_narrow::is_narrow_at;
use serde::Deserialize;

/// The script that follows the element in the page.
const SCRIPT: &str = include_str!("is_narrow.js");
/// Where the script takes the mark of the element it follows.
const MARK_SLOT: &str = "__MARK__";
/// What tells the script the element goes away.
const CLOSE: &str = "close";

/// The number of the next element, for its mark.
static NEXT_ELEMENT: AtomicU64 = AtomicU64::new(0);

/// A resize the script read.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Resize {
    width: f64,
    root_font_size: f64,
}

/// An element that knows whether it is narrow: give it `mark()` as its
/// `data-ndekoui-narrow` attribute, and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
pub struct NarrowBox {
    number: u64,
    breakpoint_rem: f64,
    is_mounted: Signal<bool>,
    is_narrow: Signal<bool>,
    script: CopyValue<Option<Eval>>,
}

impl NarrowBox {
    /// The value of the element's `data-ndekoui-narrow` attribute, once it
    /// has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// True while the element's content box is below the breakpoint; false
    /// until it first resizes, and on the server.
    pub fn is_narrow(&self) -> bool {
        (self.is_narrow)()
    }

    /// Starts the script, once the element carries its mark.
    fn open(self) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let mark = self.number.to_string();
        let source = SCRIPT.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    /// Stops the script.
    fn close(self) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(CLOSE);
    }

    fn receive(self, resize: Resize) {
        let is_below = is_narrow_at(resize.width, self.breakpoint_rem, resize.root_font_size);
        let mut is_narrow = self.is_narrow;
        let current = is_narrow.try_peek().map(|current| *current);
        let is_same = current == Ok(is_below);
        if is_same {
            return;
        }
        let _ = is_narrow.try_write().map(|mut current| *current = is_below);
    }
}

/// Whether the element that carries `mark()` is narrower than
/// `breakpoint_rem`, as ndekoui's `useIsNarrow`: false until the element
/// first resizes, then true while its content box is below the
/// breakpoint. Nothing runs on the server.
pub fn use_is_narrow(breakpoint_rem: f64) -> NarrowBox {
    let number = use_hook(next_element_number);
    let is_mounted = use_signal(|| false);
    let is_narrow = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None));
    let narrow = NarrowBox {
        number,
        breakpoint_rem,
        is_mounted,
        is_narrow,
        script,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            narrow.open();
        }
    });
    use_drop(move || narrow.close());
    narrow
}

/// Reads the script's resizes for as long as the element lives.
async fn listen(narrow: NarrowBox, mut script: Eval) {
    loop {
        let received = script.recv::<Resize>().await;
        match received {
            Ok(resize) => narrow.receive(resize),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn next_element_number() -> u64 {
    NEXT_ELEMENT.fetch_add(1, Ordering::Relaxed)
}
