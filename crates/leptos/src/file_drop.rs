//! Files a reader drags over the whole page or picks with the browser's file
//! picker, for ndekoui's chat-file-upload: the window's drag events follow a
//! drag of files, and a drop or a pick gives its files.

use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::file_drop::{DragState, DragStep};
use web_sys::{DragEvent, Event, EventTarget, FileList, HtmlInputElement};

use crate::listener::{BUBBLE, Listener};

pub use ndekoui_core::file_drop::added_files;
pub use web_sys::File;

/// The type a drag lists when it carries files.
const FILES_TYPE: &str = "Files";

const DRAG_ENTER: &str = "dragenter";

const DRAG_LEAVE: &str = "dragleave";

const DRAG_OVER: &str = "dragover";

const DROP: &str = "drop";

/// Whether a drag carries files, as the browser lists `Files` among its
/// types.
fn carries_files(event: &DragEvent) -> bool {
    let Some(transfer) = event.data_transfer() else {
        return false;
    };
    let types = transfer.types();
    let files_type = JsValue::from_str(FILES_TYPE);
    types.includes(&files_type, 0)
}

/// The drag event of `event` when it carries files.
fn files_drag_of(event: &Event) -> Option<&DragEvent> {
    let drag = event.dyn_ref::<DragEvent>()?;
    let has_files = carries_files(drag);
    has_files.then_some(drag)
}

/// The files of a list, in order.
fn files_of(list: &FileList) -> Vec<File> {
    let count = list.length();
    let mut files = Vec::new();
    for index in 0..count {
        if let Some(file) = list.get(index) {
            files.push(file);
        }
    }
    files
}

fn dropped_files(event: &DragEvent) -> Vec<File> {
    let transfer = event.data_transfer();
    let list = transfer.and_then(|transfer| transfer.files());
    let Some(list) = list else {
        return Vec::new();
    };
    files_of(&list)
}

/// The files the reader picked in the file input of a `change` event. Once
/// read, the input is emptied, so picking the same file again adds it
/// again.
pub fn take_picked_files(event: &Event) -> Vec<File> {
    let target = event.target();
    let input = target.and_then(|target| target.dyn_into::<HtmlInputElement>().ok());
    let Some(input) = input else {
        return Vec::new();
    };
    let list = input.files();
    let files = list.map(|list| files_of(&list)).unwrap_or_default();
    let has_files = !files.is_empty();
    if has_files {
        input.set_value("");
    }
    files
}

/// A drag of files followed on the window.
#[derive(Clone, Copy)]
struct WindowDrag {
    state: StoredValue<DragState>,
    is_dragging: RwSignal<bool>,
    on_drop: Callback<Vec<File>>,
}

impl WindowDrag {
    fn apply(self, step: DragStep) {
        let current = self.state.get_value();
        let next = current.after(step);
        self.state.set_value(next);
        self.show(next);
    }

    fn stop(self) {
        let current = self.state.get_value();
        let next = current.stopped();
        self.state.set_value(next);
    }

    fn show(self, state: DragState) {
        let is_dragging = state.is_dragging();
        let was_dragging = self.is_dragging.get_untracked();
        if is_dragging == was_dragging {
            return;
        }
        self.is_dragging.set(is_dragging);
    }

    fn enter(self, event: &Event) {
        let Some(drag) = files_drag_of(event) else {
            return;
        };
        drag.prevent_default();
        self.apply(DragStep::Enter);
    }

    fn leave(self, event: &Event) {
        let drag = files_drag_of(event);
        if drag.is_none() {
            return;
        }
        self.apply(DragStep::Leave);
    }

    /// Lets the page take the drop, which a page refuses by default.
    fn hold(event: &Event) {
        let Some(drag) = files_drag_of(event) else {
            return;
        };
        drag.prevent_default();
    }

    fn drop_files(self, event: &Event) {
        let Some(drag) = files_drag_of(event) else {
            return;
        };
        drag.prevent_default();
        self.apply(DragStep::Drop);
        let files = dropped_files(drag);
        if files.is_empty() {
            return;
        }
        self.on_drop.run(files);
    }

    fn attach(self) -> Vec<Listener> {
        let window: EventTarget = window().into();
        vec![
            Listener::new(&window, DRAG_ENTER, BUBBLE, move |event| self.enter(&event)),
            Listener::new(&window, DRAG_LEAVE, BUBBLE, move |event| self.leave(&event)),
            Listener::new(&window, DRAG_OVER, BUBBLE, move |event| Self::hold(&event)),
            Listener::new(&window, DROP, BUBBLE, move |event| self.drop_files(&event)),
        ]
    }
}

/// Follows drags of files over the whole window while `disabled` is false,
/// as ndekoui's upload does, and says whether files are over the page.
/// `on_drop` gets the files of each drop. A drag that carries no files,
/// such as dragged text, is left alone.
pub fn use_window_file_drop(disabled: Signal<bool>, on_drop: Callback<Vec<File>>) -> Signal<bool> {
    let state = StoredValue::new(DragState::default());
    let is_dragging = RwSignal::new(false);
    let drag = WindowDrag {
        state,
        is_dragging,
        on_drop,
    };
    let listeners = StoredValue::new_local(Vec::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_disabled = disabled.get();
        let was_following = listeners.with_value(|current: &Vec<Listener>| !current.is_empty());
        listeners.update_value(Vec::clear);
        if was_following {
            drag.stop();
        }
        if is_disabled {
            return;
        }
        let attached = drag.attach();
        listeners.set_value(attached);
    });
    on_cleanup(move || {
        let _ = listeners.try_update_value(Vec::clear);
    });
    is_dragging.into()
}
