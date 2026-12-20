//! The width of an element as it resizes, as the review group's
//! `useContainerWidth`. A piece in a narrow column of a wide window
//! switches layout by the room it has, which the viewport cannot tell.
//!
//! A script follows the element in the page, since Dioxus desktop and
//! mobile run Rust outside the webview: a `ResizeObserver` sends each
//! content width. The element carries its mark once it has mounted, so the
//! server render has none.

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

/// Where the script takes the mark of the element.
const MARK_SLOT: &str = "__MARK__";

const CLOSE: &str = "close";

const WATCH_WIDTH: &str = r#"
const element = document.querySelector(`[data-ndekoui-width="__MARK__"]`);
if (!element) {
  return;
}
const observer = new ResizeObserver(([entry]) => {
  const box = entry.contentBoxSize[0];
  dioxus.send(box.inlineSize);
});
observer.observe(element);
while (true) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
}
observer.disconnect();
"#;

/// The measured element: give it `mark()` as its `data-ndekoui-width`
/// attribute, and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
pub struct WidthBox {
    mark: Signal<String>,
    is_mounted: Signal<bool>,
    width: Signal<f64>,
}

impl WidthBox {
    /// The element's `data-ndekoui-width` attribute, once it has mounted.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let mark = (self.mark)();
        Some(mark)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// The width: the fallback until it is measured, as on the server.
    pub fn width(&self) -> f64 {
        (self.width)()
    }
}

/// The width of the marked element: `fallback` until it is measured, then
/// its width each time it resizes.
pub fn use_container_width(fallback: f64) -> WidthBox {
    let id = use_id();
    let mark = use_signal(|| id);
    let is_mounted = use_signal(|| false);
    let width = use_signal(|| fallback);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let is_open = script.peek().is_some();
        if is_open {
            return;
        }
        let current = mark.peek().clone();
        let source = WATCH_WIDTH.replace(MARK_SLOT, &current);
        let opened = document::eval(&source);
        let mut stored = script;
        stored.set(Some(opened));
        spawn(listen(width, opened));
    });
    use_drop(move || close(script));
    WidthBox {
        mark,
        is_mounted,
        width,
    }
}

fn close(script: CopyValue<Option<Eval>>) {
    let stored = script.try_peek();
    let Ok(stored) = stored else {
        return;
    };
    let Some(opened) = *stored else {
        return;
    };
    let _ = opened.send(CLOSE);
}

/// Reads the script's widths for as long as the element lives.
async fn listen(width: Signal<f64>, mut script: Eval) {
    let mut width = width;
    loop {
        let received = script.recv::<f64>().await;
        match received {
            Ok(next) => {
                let _ = width.try_write().map(|mut current| *current = next);
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}
