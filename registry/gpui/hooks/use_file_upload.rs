#![allow(dead_code, reason = "a project calls it where it draws an upload")]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{AsyncApp, DragMoveEvent, ExternalPaths, PathPromptOptions};
use ndekoui_gpui::file_upload::{self, FileFacts, UploadRules, plan_added};
use ndekoui_gpui::prelude::*;

const IMAGE_FAMILY: &str = "image/";

/// A path tells no media type: these are the ones of the usual endings.
const MEDIA_TYPES: [(&str, &str); 26] = [
    ("avif", "image/avif"),
    ("bmp", "image/bmp"),
    ("csv", "text/csv"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    ("gif", "image/gif"),
    ("html", "text/html"),
    ("jpeg", "image/jpeg"),
    ("jpg", "image/jpeg"),
    ("json", "application/json"),
    ("m4a", "audio/mp4"),
    ("md", "text/markdown"),
    ("mov", "video/quicktime"),
    ("mp3", "audio/mpeg"),
    ("mp4", "video/mp4"),
    ("pdf", "application/pdf"),
    ("png", "image/png"),
    (
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
    ("svg", "image/svg+xml"),
    ("tiff", "image/tiff"),
    ("txt", "text/plain"),
    ("wav", "audio/wav"),
    ("webm", "video/webm"),
    ("webp", "image/webp"),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    ("xml", "text/xml"),
    ("zip", "application/zip"),
];

static NEXT_FILE_NUMBER: AtomicU64 = AtomicU64::new(1);

pub fn format_bytes(bytes: u64, decimals: i32) -> String {
    file_upload::format_bytes(bytes, decimals)
}

fn media_type_of(path: &Path) -> String {
    let extension = path.extension().unwrap_or_default();
    let extension = extension.to_string_lossy().to_lowercase();
    let known = MEDIA_TYPES.iter().find(|(ending, _)| *ending == extension);
    known.map_or_else(String::new, |(_, media_type)| media_type.to_string())
}

/// A file of the machine, picked or dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileData {
    path: PathBuf,
    size: u64,
}

impl FileData {
    fn read(path: PathBuf) -> Option<Self> {
        let metadata = std::fs::metadata(&path).ok()?;
        let is_file = metadata.is_file();
        is_file.then(|| Self {
            path,
            size: metadata.len(),
        })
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

    pub fn media_type(&self) -> String {
        media_type_of(&self.path)
    }

    fn facts(&self) -> FileFacts {
        FileFacts::new(self.name(), self.size, self.media_type())
    }
}

fn files_of(paths: &[PathBuf]) -> Vec<FileData> {
    let files = paths.iter().cloned().map(FileData::read);
    files.flatten().collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMetadata {
    pub name: String,
    pub size: u64,
    pub media_type: String,
    pub url: String,
    pub id: String,
}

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
            Self::Picked(file) => file.media_type(),
            Self::Stored(metadata) => metadata.media_type.clone(),
        }
    }

    fn facts(&self) -> FileFacts {
        FileFacts::new(self.name(), self.size(), self.media_type())
    }
}

/// The preview of a picked image is its path on the machine.
#[derive(Clone)]
pub struct FileWithPreview {
    pub file: UploadedFile,
    pub id: String,
    pub preview: Option<String>,
}

#[derive(Clone)]
pub struct FileUploadOptions {
    pub max_files: Option<usize>,
    pub max_size: Option<u64>,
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

#[derive(Clone, Copy)]
pub struct FileUploadState {
    pub files: ReadSignal<Vec<FileWithPreview>>,
    pub is_dragging: ReadSignal<bool>,
    pub errors: ReadSignal<Vec<String>>,
}

struct Listeners {
    on_files_change: Option<Callback<Vec<FileWithPreview>>>,
    on_files_added: Option<Callback<Vec<FileWithPreview>>>,
}

#[derive(Clone, Copy)]
pub struct FileUploadActions {
    files: Signal<Vec<FileWithPreview>>,
    is_dragging: Signal<bool>,
    errors: Signal<Vec<String>>,
    rules: CopyValue<UploadRules>,
    listeners: CopyValue<Listeners>,
    app: CopyValue<AsyncApp>,
}

fn unique_id_of(name: &str) -> String {
    let number = NEXT_FILE_NUMBER.fetch_add(1, Ordering::Relaxed);
    format!("{name}-{number}")
}

fn preview_of(file: &FileData) -> Option<String> {
    let is_image = file.media_type().starts_with(IMAGE_FAMILY);
    if !is_image {
        return None;
    }
    let path = file.path.to_string_lossy();
    Some(path.into_owned())
}

fn picked(file: FileData) -> FileWithPreview {
    FileWithPreview {
        id: unique_id_of(&file.name()),
        preview: preview_of(&file),
        file: UploadedFile::Picked(file),
    }
}

fn stored(metadata: FileMetadata) -> FileWithPreview {
    FileWithPreview {
        id: metadata.id.clone(),
        preview: Some(metadata.url.clone()),
        file: UploadedFile::Stored(metadata),
    }
}

impl FileUploadActions {
    fn tell_change(self, files: &[FileWithPreview]) {
        let listener = self
            .listeners
            .with(|listeners| listeners.on_files_change.clone());
        if let Some(on_files_change) = listener {
            on_files_change.call(files.to_vec());
        }
    }

    fn tell_added(self, files: &[FileWithPreview]) {
        let listener = self
            .listeners
            .with(|listeners| listeners.on_files_added.clone());
        if let Some(on_files_added) = listener {
            on_files_added.call(files.to_vec());
        }
    }

    pub fn add_files(self, added: Vec<FileData>) {
        if added.is_empty() {
            return;
        }
        self.errors.set(Vec::new());
        let rules = self.rules.cloned();
        let kept = self.files.cloned();
        let existing: Vec<FileFacts> = kept.iter().map(|kept| kept.file.facts()).collect();
        let added_facts: Vec<FileFacts> = added.iter().map(FileData::facts).collect();
        let plan = plan_added(&existing, &added_facts, &rules);
        if plan.clears_first {
            self.clear_files();
        }
        if plan.is_refused {
            self.errors.set(plan.errors);
            return;
        }
        let taken: Vec<FileWithPreview> = plan
            .taken
            .iter()
            .map(|position| picked(added[*position].clone()))
            .collect();
        self.errors.set(plan.errors);
        if taken.is_empty() {
            return;
        }
        self.tell_added(&taken);
        let mut next_files = self.files.cloned();
        next_files.extend(taken);
        self.tell_change(&next_files);
        self.files.set(next_files);
    }

    pub fn remove_file(self, id: &str) {
        let mut files = self.files.cloned();
        files.retain(|file| file.id != id);
        self.tell_change(&files);
        self.files.set(files);
        self.errors.set(Vec::new());
    }

    pub fn clear_files(self) {
        self.tell_change(&[]);
        self.files.set(Vec::new());
        self.errors.set(Vec::new());
    }

    pub fn clear_errors(self) {
        self.errors.set(Vec::new());
    }

    fn drag_over(self, is_over: bool) {
        let is_same = *self.is_dragging.peek() == is_over;
        if !is_same {
            self.is_dragging.set(is_over);
        }
    }

    fn drop_paths(self, paths: &[PathBuf]) {
        self.drag_over(false);
        let mut dropped = files_of(paths);
        let is_multiple = self.multiple();
        if !is_multiple {
            dropped.truncate(1);
        }
        self.add_files(dropped);
    }

    /// Lets files be dropped on an element. A disabled upload leaves it out.
    pub fn drop_area<E: InteractiveElement>(self, element: E) -> E {
        element
            .on_drag_move(move |event: &DragMoveEvent<ExternalPaths>, _, _| {
                let is_over = event.bounds.contains(&event.event.position);
                self.drag_over(is_over);
            })
            .on_drop(move |paths: &ExternalPaths, _, _| self.drop_paths(paths.paths()))
    }

    /// Opens the file picker of the system.
    pub fn open_file_dialog(self) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: self.multiple(),
            prompt: None,
        };
        let app = self.app.cloned();
        spawn(async move {
            let answer = app.update(|cx| cx.prompt_for_paths(options));
            let Ok(Ok(Some(paths))) = answer.await else {
                return;
            };
            self.add_files(files_of(&paths));
        });
    }

    pub fn accept(self) -> String {
        self.rules.read().accept.clone()
    }

    pub fn multiple(self) -> bool {
        self.rules.read().multiple
    }
}

#[track_caller]
pub fn use_file_upload(
    window: &mut Window,
    cx: &mut App,
    options: FileUploadOptions,
) -> (FileUploadState, FileUploadActions) {
    let rules = UploadRules {
        max_files: options.max_files,
        max_size: options.max_size,
        accept: options.accept,
        multiple: options.multiple,
    };
    let initial_files = options.initial_files;
    let app = cx.to_async();
    let actions = use_hook(window, cx, || FileUploadActions {
        files: Signal::new(initial_files.into_iter().map(stored).collect()),
        is_dragging: Signal::new(false),
        errors: Signal::new(Vec::new()),
        rules: CopyValue::new(rules),
        listeners: CopyValue::new(Listeners {
            on_files_change: None,
            on_files_added: None,
        }),
        app: CopyValue::new(app),
    });
    actions.listeners.set(Listeners {
        on_files_change: options.on_files_change,
        on_files_added: options.on_files_added,
    });
    let has_left_window = !cx.has_active_drag();
    if has_left_window {
        actions.drag_over(false);
    }
    let state = FileUploadState {
        files: actions.files,
        is_dragging: actions.is_dragging,
        errors: actions.errors,
    };
    (state, actions)
}
