//! Files a reader picks or drops on a zone, as ndekoui's `useFileUpload`:
//! the files kept with their previews, the errors of the ones refused, and
//! the handlers for the zone and its file input.
//!
//! The previews and the input are reached through small page scripts,
//! since Dioxus desktop and mobile run Rust outside the webview. A picked
//! file's preview arrives once its bytes are read, a moment after the file.
//!
//! ```ignore
//! let (upload, actions) = use_file_upload(FileUploadOptions::default());
//! rsx! {
//!     div {
//!         ondragenter: move |event| actions.handle_drag_enter(event),
//!         ondragleave: move |event| actions.handle_drag_leave(event),
//!         ondragover: move |event| actions.handle_drag_over(event),
//!         ondrop: move |event| actions.handle_drop(event),
//!         input {
//!             r#type: "file",
//!             class: "sr-only",
//!             accept: actions.accept(),
//!             multiple: actions.multiple(),
//!             "data-ndekoui-upload-input": actions.input_mark(),
//!             onmounted: move |event| actions.on_input_mounted(event),
//!             onchange: move |event| actions.handle_file_change(event),
//!         }
//!     }
//! }
//! ```

#![allow(dead_code, reason = "a project calls it where it draws an upload")]

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::html::HasFileData;
use dioxus::prelude::*;
use ndekoui_dioxus::file_drop::{DragState, DragStep, FileData};
use ndekoui_dioxus::file_upload::{self, FileFacts, UploadRules, plan_added};

const IMAGE_FAMILY: &str = "image/";

const MARK_SLOT: &str = "__MARK__";

const CLICK_INPUT: &str =
    r#"document.querySelector('[data-ndekoui-upload-input="__MARK__"]')?.click();"#;

const EMPTY_INPUT: &str = r#"const input = document.querySelector('[data-ndekoui-upload-input="__MARK__"]');
if (input) {
  input.value = "";
}"#;

const IS_INPUT_DISABLED: &str = r#"const input = document.querySelector('[data-ndekoui-upload-input="__MARK__"]');
return Boolean(input && input.disabled);"#;

const MAKE_PREVIEW: &str = r#"const [bytes, type] = await dioxus.recv();
const blob = new Blob([new Uint8Array(bytes)], { type });
return URL.createObjectURL(blob);"#;

const REVOKE_PREVIEW: &str = r#"const url = await dioxus.recv();
URL.revokeObjectURL(url);"#;

/// The number of the next upload, for the mark of its input.
static NEXT_UPLOAD_NUMBER: AtomicU64 = AtomicU64::new(1);

/// The number of the next picked file, for its id.
static NEXT_FILE_NUMBER: AtomicU64 = AtomicU64::new(1);

fn next_upload_number() -> u64 {
    NEXT_UPLOAD_NUMBER.fetch_add(1, Ordering::Relaxed)
}

/// `formatBytes`: the size in the largest unit that keeps it at one or
/// more, with at most `decimals` decimals, such as `1.5KB`.
pub fn format_bytes(bytes: u64, decimals: i32) -> String {
    file_upload::format_bytes(bytes, decimals)
}

/// A file the upload starts with, already stored somewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMetadata {
    pub name: String,
    pub size: u64,
    /// The media type, React's `type`.
    pub media_type: String,
    pub url: String,
    pub id: String,
}

/// A file of the upload: one the reader picked or dropped, or one it
/// started with.
#[derive(Clone)]
pub enum UploadedFile {
    Picked(FileData),
    Stored(FileMetadata),
}

impl UploadedFile {
    pub fn name(&self) -> String {
        match self {
            Self::Picked(file) => file.name(),
            Self::Stored(metadata) => metadata.name.clone(),
        }
    }

    pub fn size(&self) -> u64 {
        match self {
            Self::Picked(file) => file.size(),
            Self::Stored(metadata) => metadata.size,
        }
    }

    pub fn media_type(&self) -> String {
        match self {
            Self::Picked(file) => file.content_type().unwrap_or_default(),
            Self::Stored(metadata) => metadata.media_type.clone(),
        }
    }

    fn facts(&self) -> FileFacts {
        FileFacts::new(self.name(), self.size(), self.media_type())
    }

    /// Whether its preview is a URL this upload made and must revoke.
    fn owns_image_preview(&self) -> bool {
        let Self::Picked(_) = self else {
            return false;
        };
        let media_type = self.media_type();
        media_type.starts_with(IMAGE_FAMILY)
    }
}

/// A file with its id and, for a picked file, a `blob:` URL to show it.
#[derive(Clone)]
pub struct FileWithPreview {
    pub file: UploadedFile,
    pub id: String,
    pub preview: Option<String>,
}

impl FileWithPreview {
    fn revoke_preview(&self) {
        let owns_preview = self.file.owns_image_preview();
        if !owns_preview {
            return;
        }
        let Some(preview) = self.preview.clone() else {
            return;
        };
        let script = document::eval(REVOKE_PREVIEW);
        let _ = script.send(preview);
    }
}

/// What the upload takes and whom it tells.
#[derive(Clone)]
pub struct FileUploadOptions {
    /// The most files a multiple upload holds; none by default.
    pub max_files: Option<usize>,
    /// The largest file in bytes; none by default.
    pub max_size: Option<u64>,
    /// The input's `accept`, `*` by default.
    pub accept: String,
    pub multiple: bool,
    pub initial_files: Vec<FileMetadata>,
    pub on_files_change: Option<Callback<Vec<FileWithPreview>>>,
    pub on_files_added: Option<Callback<Vec<FileWithPreview>>>,
}

impl Default for FileUploadOptions {
    fn default() -> Self {
        let rules = UploadRules::default();
        Self {
            max_files: rules.max_files,
            max_size: rules.max_size,
            accept: rules.accept,
            multiple: rules.multiple,
            initial_files: Vec::new(),
            on_files_change: None,
            on_files_added: None,
        }
    }
}

/// The files kept, whether files are over the zone, and the errors of the
/// last addition.
#[derive(Clone, Copy)]
pub struct FileUploadState {
    pub files: ReadSignal<Vec<FileWithPreview>>,
    pub is_dragging: ReadSignal<bool>,
    pub errors: ReadSignal<Vec<String>>,
}

/// The handlers of the upload.
#[derive(Clone, Copy)]
pub struct FileUploadActions {
    files: Signal<Vec<FileWithPreview>>,
    is_dragging: Signal<bool>,
    errors: Signal<Vec<String>>,
    drag: CopyValue<DragState>,
    rules: CopyValue<UploadRules>,
    on_files_change: Option<Callback<Vec<FileWithPreview>>>,
    on_files_added: Option<Callback<Vec<FileWithPreview>>>,
    number: u64,
    is_input_mounted: Signal<bool>,
}

fn unique_id_of(name: &str) -> String {
    let number = NEXT_FILE_NUMBER.fetch_add(1, Ordering::Relaxed);
    format!("{name}-{number}")
}

fn picked(file: FileData) -> FileWithPreview {
    let name = file.name();
    let id = unique_id_of(&name);
    FileWithPreview {
        file: UploadedFile::Picked(file),
        id,
        preview: None,
    }
}

fn stored(metadata: FileMetadata) -> FileWithPreview {
    let id = metadata.id.clone();
    let preview = Some(metadata.url.clone());
    FileWithPreview {
        file: UploadedFile::Stored(metadata),
        id,
        preview,
    }
}

fn facts_of_kept(files: &[FileWithPreview]) -> Vec<FileFacts> {
    files.iter().map(|kept| kept.file.facts()).collect()
}

fn facts_of_file(file: &FileData) -> FileFacts {
    let media_type = file.content_type().unwrap_or_default();
    FileFacts::new(file.name(), file.size(), media_type)
}

fn revoke_all(files: &[FileWithPreview]) {
    for file in files {
        file.revoke_preview();
    }
}

/// Makes a `blob:` URL for the bytes of `file` in the page.
async fn preview_of(file: FileData) -> Option<String> {
    let bytes = file.read_bytes().await.ok()?;
    let media_type = file.content_type().unwrap_or_default();
    let script = document::eval(MAKE_PREVIEW);
    let message = (bytes.to_vec(), media_type);
    script.send(message).ok()?;
    script.join::<String>().await.ok()
}

impl FileUploadActions {
    fn tell_change(self, files: &[FileWithPreview]) {
        let Some(on_files_change) = self.on_files_change else {
            return;
        };
        on_files_change.call(files.to_vec());
    }

    fn run_on_input(self, script: &str) -> Option<document::Eval> {
        let mark = self.input_mark()?;
        let source = script.replace(MARK_SLOT, &mark);
        let eval = document::eval(&source);
        Some(eval)
    }

    fn empty_input(self) {
        let _ = self.run_on_input(EMPTY_INPUT);
    }

    /// Fills the preview of the picked file `id` once its bytes are read,
    /// or revokes it when the file went meanwhile.
    fn fill_preview(self, id: String, file: FileData) {
        let mut files = self.files;
        spawn(async move {
            let Some(url) = preview_of(file).await else {
                return;
            };
            let mut kept = files.write();
            let entry = kept.iter_mut().find(|kept_file| kept_file.id == id);
            let Some(entry) = entry else {
                drop(kept);
                let script = document::eval(REVOKE_PREVIEW);
                let _ = script.send(url);
                return;
            };
            entry.preview = Some(url);
        });
    }

    fn fill_previews(self, taken: &[FileWithPreview]) {
        for added in taken {
            let UploadedFile::Picked(file) = &added.file else {
                continue;
            };
            self.fill_preview(added.id.clone(), file.clone());
        }
    }

    /// Adds the files that pass the rules and shows the errors of the
    /// others. A single upload replaces its file.
    pub fn add_files(self, added: Vec<FileData>) {
        if added.is_empty() {
            return;
        }
        let mut errors = self.errors;
        let mut files = self.files;
        errors.set(Vec::new());
        let rules = self.rules.cloned();
        let existing = facts_of_kept(&files.peek());
        let added_facts: Vec<FileFacts> = added.iter().map(facts_of_file).collect();
        let plan = plan_added(&existing, &added_facts, &rules);
        if plan.clears_first {
            self.clear_files();
        }
        if plan.is_refused {
            errors.set(plan.errors);
            return;
        }
        let taken: Vec<FileWithPreview> = plan
            .taken
            .iter()
            .map(|position| picked(added[*position].clone()))
            .collect();
        let has_taken = !taken.is_empty();
        let has_errors = !plan.errors.is_empty();
        if has_taken {
            if let Some(on_files_added) = self.on_files_added {
                on_files_added.call(taken.clone());
            }
            self.fill_previews(&taken);
            let mut next_files = taken;
            if rules.multiple {
                let mut kept = files.peek().clone();
                kept.append(&mut next_files);
                next_files = kept;
            }
            self.tell_change(&next_files);
            files.set(next_files);
            errors.set(plan.errors);
        } else if has_errors {
            errors.set(plan.errors);
        }
        self.empty_input();
    }

    /// Removes the file `id`, revoking the preview it made for an image.
    pub fn remove_file(self, id: &str) {
        let mut files_signal = self.files;
        let mut errors = self.errors;
        let mut files = files_signal.peek().clone();
        let removed = files.iter().find(|file| file.id == id);
        if let Some(removed) = removed {
            removed.revoke_preview();
        }
        files.retain(|file| file.id != id);
        self.tell_change(&files);
        files_signal.set(files);
        errors.set(Vec::new());
    }

    /// Removes every file and error, and empties the input.
    pub fn clear_files(self) {
        let mut files = self.files;
        let mut errors = self.errors;
        revoke_all(&files.peek());
        self.empty_input();
        self.tell_change(&[]);
        files.set(Vec::new());
        errors.set(Vec::new());
    }

    pub fn clear_errors(self) {
        let mut errors = self.errors;
        errors.set(Vec::new());
    }

    fn follow_drag(self, step: DragStep) {
        let mut drag = self.drag;
        let mut is_dragging = self.is_dragging;
        let current = *drag.peek();
        let next = current.after(step);
        drag.set(next);
        let is_over = next.is_dragging();
        is_dragging.set(is_over);
    }

    pub fn handle_drag_enter(self, event: DragEvent) {
        event.prevent_default();
        event.stop_propagation();
        self.follow_drag(DragStep::Enter);
    }

    /// Files leave the zone once every element they entered in it is left,
    /// as React keeps them while the pointer only moves onto a child.
    pub fn handle_drag_leave(self, event: DragEvent) {
        event.prevent_default();
        event.stop_propagation();
        self.follow_drag(DragStep::Leave);
    }

    pub fn handle_drag_over(self, event: DragEvent) {
        event.prevent_default();
        event.stop_propagation();
    }

    /// Adds the dropped files, the first alone for a single upload, unless
    /// the input is disabled.
    pub fn handle_drop(self, event: DragEvent) {
        event.prevent_default();
        event.stop_propagation();
        self.follow_drag(DragStep::Drop);
        let mut dropped = event.files();
        if dropped.is_empty() {
            return;
        }
        let is_multiple = self.rules.read().multiple;
        if !is_multiple {
            dropped.truncate(1);
        }
        let Some(asking) = self.run_on_input(IS_INPUT_DISABLED) else {
            self.add_files(dropped);
            return;
        };
        spawn(async move {
            let answer = asking.join::<bool>().await;
            let is_disabled = answer.unwrap_or(false);
            if is_disabled {
                return;
            }
            self.add_files(dropped);
        });
    }

    /// Adds the files picked in the input.
    pub fn handle_file_change(self, event: FormEvent) {
        let picked_files = event.files();
        if picked_files.is_empty() {
            return;
        }
        self.add_files(picked_files);
    }

    /// Opens the browser's file picker.
    pub fn open_file_dialog(self) {
        let _ = self.run_on_input(CLICK_INPUT);
    }

    /// The value of the file input's `data-ndekoui-upload-input`, once it
    /// has mounted, so the server render has none.
    pub fn input_mark(self) -> Option<String> {
        let has_mounted = (self.is_input_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the file input's `onmounted` event.
    pub fn on_input_mounted(self, _event: MountedEvent) {
        let mut is_input_mounted = self.is_input_mounted;
        is_input_mounted.set(true);
    }

    /// The file input's `accept`.
    pub fn accept(self) -> String {
        self.rules.read().accept.clone()
    }

    /// The file input's `multiple`.
    pub fn multiple(self) -> bool {
        self.rules.read().multiple
    }
}

/// The state of an upload and its handlers, as `useFileUpload` returns
/// them. Previews of picked images are revoked when their file goes. It
/// is a hook: the options are read on the first render.
pub fn use_file_upload(options: FileUploadOptions) -> (FileUploadState, FileUploadActions) {
    let rules = UploadRules {
        max_files: options.max_files,
        max_size: options.max_size,
        accept: options.accept,
        multiple: options.multiple,
    };
    let initial_files: Vec<FileWithPreview> =
        options.initial_files.into_iter().map(stored).collect();
    let files = use_signal(|| initial_files);
    let is_dragging = use_signal(|| false);
    let errors = use_signal(Vec::new);
    let drag = use_hook(|| CopyValue::new(DragState::default()));
    let stored_rules = use_hook(|| CopyValue::new(rules));
    let number = use_hook(next_upload_number);
    let is_input_mounted = use_signal(|| false);
    let actions = FileUploadActions {
        files,
        is_dragging,
        errors,
        drag,
        rules: stored_rules,
        on_files_change: options.on_files_change,
        on_files_added: options.on_files_added,
        number,
        is_input_mounted,
    };
    let state = FileUploadState {
        files: files.into(),
        is_dragging: is_dragging.into(),
        errors: errors.into(),
    };
    (state, actions)
}
