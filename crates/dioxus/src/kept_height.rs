//! The height a looping piece keeps, for Dioxus, as ndekoui's
//! `useKeptHeight`: the box keeps, as its minimum height, the tallest
//! height it reached at its current width. A change of width starts the
//! measure again.
//!
//! A script follows the box in the page, since Dioxus desktop and mobile
//! run Rust outside the webview: a `ResizeObserver` reads the box each time
//! it changes, as `kept_height` in `ndekoui-core` decides. The box carries
//! its mark once it has mounted, so the server render has none.
//!
//! ```ignore
//! let kept = use_kept_height();
//! rsx! {
//!     div {
//!         "data-ndekoui-kept-height": kept.mark(),
//!         onmounted: move |event| kept.on_mounted(event),
//!         {children}
//!     }
//! }
//! ```

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;

/// The script that follows the box in the page.
const SCRIPT: &str = include_str!("kept_height.js");
/// Where the script takes the mark of the box it follows.
const MARK_SLOT: &str = "__MARK__";
/// What tells the script the box goes away.
const CLOSE: &str = "close";

/// The number of the next box, for its mark.
static NEXT_BOX: AtomicU64 = AtomicU64::new(0);

/// A box that keeps its tallest height: give it `mark()` as its
/// `data-ndekoui-kept-height` attribute, and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
pub struct KeptBox {
    number: u64,
    is_mounted: Signal<bool>,
    script: CopyValue<Option<Eval>>,
}

impl KeptBox {
    /// The value of the box's `data-ndekoui-kept-height` attribute, once it
    /// has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the box's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Starts the script, once the box carries its mark.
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
    }

    /// Stops the script, which gives the box its own height back.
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
}

/// Keeps the box that carries `mark()` at the tallest height it reached at
/// its current width, as ndekoui's `useKeptHeight`, so what sits under a
/// piece that plays in a loop stays in place. The box can only grow, once;
/// a change of width starts the measure again. When the component goes
/// away, the box gets its own height back. Nothing runs on the server.
pub fn use_kept_height() -> KeptBox {
    let number = use_hook(next_box_number);
    let is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None));
    let kept = KeptBox {
        number,
        is_mounted,
        script,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            kept.open();
        }
    });
    use_drop(move || kept.close());
    kept
}

fn next_box_number() -> u64 {
    NEXT_BOX.fetch_add(1, Ordering::Relaxed)
}
