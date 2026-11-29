//! Files a reader drags over the whole page or picks with the browser's file
//! picker, for ndekoui's chat-file-upload.
//!
//! A script in the page follows the window's drag events, since Dioxus
//! desktop and mobile run Rust outside the webview, and sends each step of
//! a drag of files here. A drop hands its files to the upload's file input,
//! which gets them as a pick: its `onchange` reads them all.
//!
//! ```ignore
//! let file_drop = use_window_file_drop(disabled);
//!
//! rsx! {
//!     input {
//!         r#type: "file",
//!         "data-ndekoui-file-input": file_drop.input_mark(),
//!         onmounted: move |event| file_drop.on_mounted(event),
//!         onchange: move |event: FormEvent| {
//!             let files = event.files();
//!             file_drop.clear_input();
//!         },
//!     }
//! }
//! ```

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
pub use ndekoui_core::file_drop::{DragState, DragStep};
use serde::Deserialize;

pub use dioxus::html::FileData;
pub use ndekoui_core::file_drop::added_files;

/// The script that follows the window's drag events.
const SCRIPT: &str = include_str!("file_drop.js");
/// Clicks the input, which opens the browser's file picker.
const CLICK_SCRIPT: &str =
    r#"document.querySelector('[data-ndekoui-file-input="__MARK__"]')?.click();"#;
/// Empties the input, so picking the same file again adds it again.
const CLEAR_SCRIPT: &str = r#"const input = document.querySelector('[data-ndekoui-file-input="__MARK__"]');
if (input) {
  input.value = "";
}"#;
/// Where the scripts take the mark of the input.
const MARK_SLOT: &str = "__MARK__";
/// What Rust tells the script when the page stops following drags.
const CLOSE: &str = "close";

/// The number of the next upload, for the mark of its input.
static NEXT_DROP: AtomicU64 = AtomicU64::new(0);

/// A step of a drag of files, as the script sends it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum PageStep {
    Enter,
    Leave,
    Drop,
}

fn drag_step_of(step: PageStep) -> DragStep {
    match step {
        PageStep::Enter => DragStep::Enter,
        PageStep::Leave => DragStep::Leave,
        PageStep::Drop => DragStep::Drop,
    }
}

/// The drags of files over the page, for one upload: give its file input
/// `input_mark()` and its `onmounted` event, then read `is_dragging()`.
#[derive(Clone, Copy)]
pub struct FileDrop {
    number: u64,
    is_mounted: Signal<bool>,
    is_dragging: Signal<bool>,
    state: CopyValue<DragState>,
    script: CopyValue<Option<Eval>>,
}

impl FileDrop {
    /// The value of the `data-ndekoui-file-input` attribute of the file
    /// input, once it has mounted, so the server render matches React's.
    pub fn input_mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the `onmounted` event of the file input.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Whether files are over the page.
    pub fn is_dragging(&self) -> bool {
        (self.is_dragging)()
    }

    /// Opens the browser's file picker, as a click on the input.
    pub fn open_picker(&self) {
        self.run_on_input(CLICK_SCRIPT);
    }

    /// Empties the input once its files are read, so picking the same file
    /// again adds it again.
    pub fn clear_input(&self) {
        self.run_on_input(CLEAR_SCRIPT);
    }

    fn run_on_input(self, script: &str) {
        let Some(mark) = self.input_mark() else {
            return;
        };
        let source = script.replace(MARK_SLOT, &mark);
        let _ = document::eval(&source);
    }

    /// Starts following the window's drag events.
    fn open(self) {
        let Some(mark) = self.input_mark() else {
            return;
        };
        let source = SCRIPT.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self, script));
    }

    fn running_script(self) -> Option<Eval> {
        let script = self.script.try_peek().ok()?;
        *script
    }

    /// Stops following them; the count of the drag starts over.
    fn close(self) {
        let Some(script) = self.running_script() else {
            return;
        };
        let _ = script.send(CLOSE);
        let mut stored = self.script;
        let _ = stored.try_write().map(|mut running| *running = None);
        let current = self.state.try_peek().map(|state| *state);
        let Ok(current) = current else {
            return;
        };
        let stopped = current.stopped();
        let mut state = self.state;
        let _ = state.try_write().map(|mut kept| *kept = stopped);
    }

    fn apply(self, step: DragStep) {
        let current = *self.state.peek();
        let next = current.after(step);
        let mut state = self.state;
        state.set(next);
        let is_dragging = next.is_dragging();
        let was_dragging = *self.is_dragging.peek();
        if is_dragging == was_dragging {
            return;
        }
        let mut shown = self.is_dragging;
        shown.set(is_dragging);
    }
}

/// Follows drags of files over the whole window while `disabled` is false,
/// as ndekoui's upload does. A drag that carries no files, such as dragged
/// text, is left alone.
pub fn use_window_file_drop(disabled: bool) -> FileDrop {
    let number = use_hook(next_drop_number);
    let is_mounted = use_signal(|| false);
    let is_dragging = use_signal(|| false);
    let state = use_hook(|| CopyValue::new(DragState::default()));
    let script = use_hook(|| CopyValue::new(None));
    let file_drop = FileDrop {
        number,
        is_mounted,
        is_dragging,
        state,
        script,
    };
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&disabled,), move |(disabled,)| {
        let has_mounted = is_mounted();
        file_drop.close();
        let is_following = has_mounted && !disabled;
        if is_following {
            file_drop.open();
        }
    });
    use_effect(follow);
    use_drop(move || file_drop.close());
    file_drop
}

/// Reads the script's steps for as long as it follows the window.
async fn listen(file_drop: FileDrop, mut script: Eval) {
    loop {
        let received = script.recv::<PageStep>().await;
        match received {
            Ok(step) => file_drop.apply(drag_step_of(step)),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn next_drop_number() -> u64 {
    NEXT_DROP.fetch_add(1, Ordering::Relaxed)
}
