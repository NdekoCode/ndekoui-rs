//! Files dropped anywhere on the window, or picked in the panel of the system.

use std::path::{Path, PathBuf};

use gpui::{ExternalPaths, PathPromptOptions};
pub use ndekoui_core::file_drop::*;

use crate::file_upload::{ANY_TYPE, FileFacts, is_accepted};
use crate::layer::{above_the_page_at, floating};
use crate::prelude::*;

const CATCHER_LAYER: usize = 50;

/// A path tells no media type: these are the ones of the usual endings.
fn media_type_of(extension: &str) -> Option<&'static str> {
    let media_type = match extension {
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "gif" => "image/gif",
        "heic" => "image/heic",
        "ico" => "image/x-icon",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "tif" | "tiff" => "image/tiff",
        "webp" => "image/webp",
        "csv" => "text/csv",
        "html" => "text/html",
        "md" => "text/markdown",
        "txt" => "text/plain",
        "xml" => "text/xml",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "mov" => "video/quicktime",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "m4a" => "audio/mp4",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        _ => return None,
    };
    Some(media_type)
}

/// A file of the machine, dropped or picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileData {
    path: PathBuf,
    size: u64,
}

impl FileData {
    /// `None` for a folder, or for a file that cannot be read.
    pub fn read(path: PathBuf) -> Option<Self> {
        let metadata = std::fs::metadata(&path).ok()?;
        let is_file = metadata.is_file();
        let size = metadata.len();
        is_file.then_some(Self { path, size })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> String {
        let name = self.path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    pub fn content_type(&self) -> Option<String> {
        let extension = self.path.extension()?;
        let extension = extension.to_string_lossy().to_lowercase();
        media_type_of(&extension).map(str::to_string)
    }

    /// Empty when the ending of the file tells nothing.
    pub fn media_type(&self) -> String {
        self.content_type().unwrap_or_default()
    }

    pub fn facts(&self) -> FileFacts {
        FileFacts::new(self.name(), self.size, self.media_type())
    }

    pub async fn read_bytes(&self) -> std::io::Result<Vec<u8>> {
        std::fs::read(&self.path)
    }
}

/// The files among these paths, without the folders.
pub fn files_of(paths: &[PathBuf]) -> Vec<FileData> {
    let files = paths.iter().cloned().map(FileData::read);
    files.flatten().collect()
}

#[derive(Clone, Copy)]
pub struct FileDrop {
    has_files_over: Signal<bool>,
    asks_for_files: Signal<bool>,
    disabled: bool,
}

impl FileDrop {
    pub fn is_dragging(&self) -> bool {
        self.has_files_over.get() && !self.disabled
    }

    pub fn open_picker(&self) {
        self.asks_for_files.set(true);
    }

    fn drag_over(self) {
        let is_known = *self.has_files_over.peek();
        if !is_known {
            self.has_files_over.set(true);
        }
    }
}

/// The files reach the `FileInput` that carries this.
#[track_caller]
pub fn use_window_file_drop(window: &mut Window, cx: &mut App, disabled: bool) -> FileDrop {
    let has_files_over = use_signal(window, cx, || false);
    let asks_for_files = use_signal(window, cx, || false);
    let has_lost_files = *has_files_over.peek() && !cx.has_active_drag();
    if has_lost_files {
        has_files_over.set(false);
    }
    FileDrop {
        has_files_over,
        asks_for_files,
        disabled,
    }
}

/// The hidden `input` of type `file`: it draws nothing, and hands the files dropped on the window
/// and those picked.
pub struct FileInput {
    key: Key,
    file_drop: FileDrop,
    multiple: bool,
    accept: Option<SharedString>,
    on_change: Option<Callback<Vec<FileData>>>,
}

component!(FileInput);

impl FileInput {
    #[track_caller]
    pub fn new(file_drop: FileDrop) -> Self {
        Self {
            key: Key::here(),
            file_drop,
            multiple: false,
            accept: None,
            on_change: None,
        }
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// The types to pick. As on the web, a drop can bring any file.
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Vec<FileData>) + 'static) -> Self {
        self.on_change = Some(Callback::new(on_change));
        self
    }
}

fn hand_files(files: Vec<FileData>, on_change: Option<&Callback<Vec<FileData>>>) {
    if files.is_empty() {
        return;
    }
    if let Some(on_change) = on_change {
        on_change.call(files);
    }
}

/// The panel of the system cannot leave out the other types itself.
fn pick_files(
    multiple: bool,
    accept: Option<SharedString>,
    on_change: Option<Callback<Vec<FileData>>>,
    cx: &mut App,
) {
    let picked = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple,
        prompt: None,
    });
    spawn(async move {
        let Ok(Ok(Some(paths))) = picked.await else {
            return;
        };
        let accept = accept.as_deref().unwrap_or(ANY_TYPE);
        let mut files = files_of(&paths);
        files.retain(|file| is_accepted(accept, &file.facts()));
        hand_files(files, on_change.as_ref());
    });
}

impl RenderOnce for FileInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let file_drop = self.file_drop;
        let on_change = self.on_change;
        if file_drop.asks_for_files.get() {
            file_drop.asks_for_files.set(false);
            pick_files(self.multiple, self.accept, on_change.clone(), cx);
        }
        if file_drop.disabled {
            // The zone around dims itself when it hears it.
            let told = div().look(Look::new().absolute()).data("disabled", true);
            return floating(Some(told.into_any_element()));
        }
        if !file_drop.is_dragging() {
            let watcher = div()
                .absolute()
                .on_drag_move::<ExternalPaths>(move |_, _, _| file_drop.drag_over());
            return floating(Some(watcher.into_any_element()));
        }
        let catcher =
            div()
                .id("catcher")
                .size_full()
                .on_drop(move |dropped: &ExternalPaths, _, _| {
                    file_drop.has_files_over.set(false);
                    hand_files(files_of(dropped.paths()), on_change.as_ref());
                });
        floating(Some(above_the_page_at(catcher, CATCHER_LAYER, window)))
    }
}
