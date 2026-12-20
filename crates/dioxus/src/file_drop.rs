use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
pub use ndekoui_core::file_drop::{DragState, DragStep};
use serde::Deserialize;

pub use dioxus::html::FileData;
pub use ndekoui_core::file_drop::added_files;

const SCRIPT: &str = include_str!("file_drop.js");
const CLICK_SCRIPT: &str =
    r#"document.querySelector('[data-ndekoui-file-input="__MARK__"]')?.click();"#;
const CLEAR_SCRIPT: &str = r#"const input = document.querySelector('[data-ndekoui-file-input="__MARK__"]');
if (input) {
  input.value = "";
}"#;
const MARK_SLOT: &str = "__MARK__";
const CLOSE: &str = "close";

static NEXT_DROP: AtomicU64 = AtomicU64::new(0);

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

#[derive(Clone, Copy)]
pub struct FileDrop {
    number: u64,
    is_mounted: Signal<bool>,
    is_dragging: Signal<bool>,
    state: CopyValue<DragState>,
    script: CopyValue<Option<Eval>>,
}

impl FileDrop {
    pub fn input_mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn is_dragging(&self) -> bool {
        (self.is_dragging)()
    }

    pub fn open_picker(&self) {
        self.run_on_input(CLICK_SCRIPT);
    }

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
