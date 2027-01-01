#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::path::{Path, PathBuf};

use gpui::{ExternalPaths, PathPromptOptions, Point, Role, anchored, deferred};
use ndekoui_gpui::file_drop::added_files;
use ndekoui_gpui::file_upload::{ANY_TYPE, FileFacts, is_accepted};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

const EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.15, EASE);

const EXIT: Transition = Transition::tween(0.1, EASE);

const SETTLE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    ..Target::NONE
};

const SETTLE_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SETTLE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SETTLE_HIDDEN,
    animate: SETTLE_SHOWN,
    exit: SETTLE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const CATCHER_LAYER: usize = 50;

const CONTENT_LAYER: usize = 51;

fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SETTLE_PRESENCE
}

fn content_look() -> Look {
    Look::new()
        .flex()
        .w(vw(100.0))
        .h(vh(100.0))
        .items_center()
        .justify_center()
        .p_6()
        .bg(theme().background.opacity(0.85))
        .pointer_events_none()
}

fn media_type_of(extension: &str) -> Option<&'static str> {
    let media_type = match extension {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "heic" => "image/heic",
        "tif" | "tiff" => "image/tiff",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "json" => "application/json",
        "zip" => "application/zip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "txt" => "text/plain",
        "md" => "text/markdown",
        "csv" => "text/csv",
        "html" => "text/html",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        _ => return None,
    };
    Some(media_type)
}

/// A file the person dropped or chose.
#[derive(Clone, Debug, PartialEq, Eq)]
ndekoui_gpui::default_new!(FileUpload);
pub struct FileData {
    path: PathBuf,
}

impl From<PathBuf> for FileData {
    fn from(path: PathBuf) -> Self {
        Self { path }
    }
}

impl FileData {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> String {
        let name = self.path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    pub fn size(&self) -> u64 {
        let facts = std::fs::metadata(&self.path);
        facts.map(|facts| facts.len()).unwrap_or_default()
    }

    pub fn content_type(&self) -> Option<String> {
        let extension = self.path.extension()?;
        let extension = extension.to_string_lossy().to_lowercase();
        media_type_of(&extension).map(str::to_string)
    }

    pub async fn read_bytes(&self) -> std::io::Result<Vec<u8>> {
        std::fs::read(&self.path)
    }

    fn facts(&self) -> FileFacts {
        let media_type = self.content_type().unwrap_or_default();
        FileFacts::new(self.name(), self.size(), media_type)
    }
}

fn files_of(paths: &[PathBuf]) -> Vec<FileData> {
    paths.iter().cloned().map(FileData::from).collect()
}

#[derive(Clone, Copy)]
pub struct FileUploadContext {
    is_dragging: bool,
    asks_for_files: Signal<bool>,
    multiple: bool,
    disabled: bool,
}

impl FileUploadContext {
    pub fn is_dragging(&self) -> bool {
        self.is_dragging
    }

    pub fn open_picker(&self) {
        self.asks_for_files.set(true);
    }

    pub fn multiple(&self) -> bool {
        self.multiple
    }

    pub fn disabled(&self) -> bool {
        self.disabled
    }
}

pub fn use_file_upload(window: &mut Window, cx: &mut App) -> FileUploadContext {
    try_use_context::<FileUploadContext>(window, cx)
        .expect("use_file_upload must be used within a FileUpload")
}

pub struct FileUpload {
    key: Key,
    on_files_added: Option<Callback<Vec<FileData>>>,
ndekoui_gpui::default_new!(FileUploadTrigger);
    multiple: bool,
    accept: Option<SharedString>,
    disabled: bool,
    children: Vec<AnyElement>,
}

component!(FileUpload);

impl FileUpload {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_files_added: None,
            multiple: true,
            accept: None,
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn on_files_added(mut self, on_files_added: impl Fn(Vec<FileData>) + 'static) -> Self {
        self.on_files_added = Some(Callback::new(on_files_added));
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for FileUpload {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Asks for files with the panel of the system, which cannot leave out the other types itself.
fn pick_files(
    multiple: bool,
    accept: Option<SharedString>,
    on_files_added: Option<Callback<Vec<FileData>>>,
    cx: &mut App,
) {
ndekoui_gpui::default_new!(FileUploadContent);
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
        hand_files(files, multiple, &on_files_added);
    });
}

fn hand_files(
    files: Vec<FileData>,
    multiple: bool,
    on_files_added: &Option<Callback<Vec<FileData>>>,
) {
    if files.is_empty() {
        return;
    }
    let added = added_files(files, multiple);
    if let Some(on_files_added) = on_files_added {
        on_files_added.call(added);
    }
}

fn over_window(content: impl IntoElement, layer: usize) -> impl IntoElement {
    let corner = Point::default();
    let placed = anchored().position(corner).child(content);
    deferred(placed).with_priority(layer)
}

impl RenderOnce for FileUpload {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_files_over = use_signal(window, cx, || false);
        let asks_for_files = use_signal(window, cx, || false);
        let multiple = self.multiple;
        let disabled = self.disabled;
        let on_files_added = self.on_files_added;
        let has_lost_files = has_files_over.get() && !cx.has_active_drag();
        if has_lost_files {
            has_files_over.set(false);
        }
        if asks_for_files.get() {
            asks_for_files.set(false);
            pick_files(multiple, self.accept, on_files_added.clone(), cx);
        }
        let is_dragging = has_files_over.get() && !disabled;
        let watcher = div()
            .absolute()
            .on_drag_move::<ExternalPaths>(move |_, _, _| {
                let is_known = *has_files_over.peek();
                if !is_known {
                    has_files_over.set(true);
                }
            });
        let catcher = is_dragging.then(|| {
            let catcher = div().id("catcher").w(vw(100.0)).h(vh(100.0)).on_drop(
                move |dropped: &ExternalPaths, _, _| {
                    has_files_over.set(false);
                    let files = files_of(dropped.paths());
                    hand_files(files, multiple, &on_files_added);
                },
            );
            over_window(catcher, CATCHER_LAYER)
        });
        let context = FileUploadContext {
            is_dragging,
            asks_for_files,
            multiple,
            disabled,
        };
        let content = div()
            .flex()
            .flex_col()
            .children(self.children)
            .child(watcher)
            .children(catcher);
        provide(context, content)
    }
}

pub struct FileUploadTrigger {
    key: Key,
    look: Look,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

component!(FileUploadTrigger);

impl FileUploadTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            aria_label: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

impl ParentElement for FileUploadTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FileUploadTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let upload = use_file_upload(window, cx);
        let is_enabled = !upload.disabled();
        div()
            .id("trigger")
            .role(Role::Button)
            .when_some(self.aria_label, |trigger, label| trigger.aria_label(label))
            .when(is_enabled, |trigger| {
                trigger
                    .tab_index(0)
                    .on_click(move |_, _, _| upload.open_picker())
            })
            .look(self.look)
            .data("disabled", upload.disabled())
            .children(self.children)
    }
}

pub struct FileUploadContent {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(FileUploadContent);

impl FileUploadContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for FileUploadContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FileUploadContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let upload = use_file_upload(window, cx);
        let motion = presence_of(use_prefers_reduced_motion(cx));
        let presence = use_presence(window, cx, upload.is_dragging(), motion);
        if !presence.is_mounted() {
            return div().into_any_element();
        }
        let content = div()
            .look(cn([content_look(), self.look, presence.look()]))
            .children(self.children);
        over_window(content, CONTENT_LAYER).into_any_element()
    }
}
