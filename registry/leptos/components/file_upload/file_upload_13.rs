use leptos::prelude::*;
use leptos::web_sys::js_sys::Math;
use ndekoui_leptos::icons::{
    CircleAlertIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon, HeadphonesIcon,
    ImageIcon, Trash2Icon, UploadIcon, VideoIcon, XIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_file_upload::{
    FileMetadata, FileUploadOptions, FileWithPreview, format_bytes, use_file_upload,
};
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::Progress;

const MAX_SIZE: u64 = 5 * 1024 * 1024;

const MAX_FILES: usize = 6;

const SIZE_DECIMALS: i32 = 2;

const FIRST_CHUNK_DELAY_MS: u64 = 100;

const MIN_CHUNK_BYTES: u64 = 2000;

const CHUNK_BYTES_SPREAD: f64 = 300000.0;

const MIN_CHUNK_DELAY_MS: u64 = 50;

const CHUNK_DELAY_SPREAD_MS: f64 = 450.0;

const CONGESTION_CHANCE: f64 = 0.05;

const CONGESTION_DELAY_MS: u64 = 500;

const FILLED_BAR_PAUSE_MS: u64 = 500;

const DOCUMENT_EXTENSIONS: [&str; 3] = [".pdf", ".doc", ".docx"];

const ARCHIVE_EXTENSIONS: [&str; 2] = [".zip", ".rar"];

const SPREADSHEET_EXTENSIONS: [&str; 2] = [".xls", ".xlsx"];

const FILE_ICON_CLASS: &str = "size-4";

const DROP_ZONE: &str = "relative flex min-h-52 flex-col items-center overflow-hidden rounded-xl p-4 not-data-files:justify-center group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

const ROW_ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const FILE_ROW: &str = "bg-foreground/[0.04] flex flex-col rounded-xl p-2 pe-3";

const COUNT: &str = "keycap-3d inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums text-muted-foreground";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const ITEM_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const ITEM_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ITEM_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: ITEM_HIDDEN,
    transition: ENTER_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ENTER_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

/// What a row of the list shows of its file.
#[derive(Clone, Debug, PartialEq)]
struct FileRow {
    id: String,
    name: String,
    size: u64,
    media_type: String,
}

/// How far the upload of a picked file has gone.
#[derive(Clone, Debug, PartialEq)]
struct UploadProgress {
    file_id: String,
    progress: u32,
    completed: bool,
}

/// The bytes an upload has sent, and the last share it reported.
#[derive(Clone, Copy, Default)]
struct SentBytes {
    uploaded: u64,
    last_reported: u32,
}

/// One simulated upload of a file, sent chunk by chunk. It stops on its
/// own once the file's progress is gone, as when the file is removed.
#[derive(Clone)]
struct UploadRun {
    file_id: String,
    total_bytes: u64,
    uploads: RwSignal<Vec<UploadProgress>>,
    timeouts: Timeouts,
}

#[derive(Clone, Copy)]
enum FileKind {
    Document,
    Archive,
    Spreadsheet,
    Video,
    Audio,
    Image,
    Other,
}

fn stored_file(name: &str, size: u64, media_type: &str, id: &str) -> FileMetadata {
    FileMetadata {
        name: name.to_string(),
        size,
        media_type: media_type.to_string(),
        url: String::new(),
        id: id.to_string(),
    }
}

fn initial_files() -> Vec<FileMetadata> {
    vec![
        stored_file("q3-roadmap.zip", 252873, "application/zip", "q3-roadmap"),
        stored_file("cover-draft.png", 1528737, "image/png", "cover-draft"),
        stored_file("standup-notes.mp3", 1528737, "audio/mpeg", "standup-notes"),
    ]
}

fn item_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ITEM_VARIANTS
}

fn presence_of(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some("true");
    }
    None
}

fn has_extension(name: &str, extensions: &[&str]) -> bool {
    extensions.iter().any(|extension| name.ends_with(extension))
}

fn is_document(media_type: &str, name: &str) -> bool {
    let is_document_type = media_type.contains("pdf") || media_type.contains("word");
    let has_document_extension = has_extension(name, &DOCUMENT_EXTENSIONS);
    is_document_type || has_document_extension
}

fn is_archive(media_type: &str, name: &str) -> bool {
    let is_archive_type = media_type.contains("zip") || media_type.contains("archive");
    let has_archive_extension = has_extension(name, &ARCHIVE_EXTENSIONS);
    is_archive_type || has_archive_extension
}

fn is_spreadsheet(media_type: &str, name: &str) -> bool {
    let is_spreadsheet_type = media_type.contains("excel") || media_type.contains("xlsx");
    let has_spreadsheet_extension = has_extension(name, &SPREADSHEET_EXTENSIONS);
    is_spreadsheet_type || has_spreadsheet_extension
}

fn kind_of(media_type: &str, name: &str) -> FileKind {
    let name = name.to_lowercase();
    if is_document(media_type, &name) {
        return FileKind::Document;
    }
    if is_archive(media_type, &name) {
        return FileKind::Archive;
    }
    if is_spreadsheet(media_type, &name) {
        return FileKind::Spreadsheet;
    }
    if media_type.starts_with("video/") {
        return FileKind::Video;
    }
    if media_type.starts_with("audio/") {
        return FileKind::Audio;
    }
    if media_type.starts_with("image/") {
        return FileKind::Image;
    }
    FileKind::Other
}

fn file_icon_of(kind: FileKind) -> AnyView {
    match kind {
        FileKind::Document => view! { <FileTextIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Archive => view! { <FileArchiveIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Spreadsheet => view! { <FileSpreadsheetIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Video => view! { <VideoIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Audio => view! { <HeadphonesIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Image => view! { <ImageIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Other => view! { <FileIcon class=FILE_ICON_CLASS /> }.into_any(),
    }
}

fn row_of(file: &FileWithPreview) -> FileRow {
    FileRow {
        id: file.id.clone(),
        name: file.file.name(),
        size: file.file.size(),
        media_type: file.file.media_type(),
    }
}

fn rows_of(files: &[FileWithPreview]) -> Vec<FileRow> {
    files.iter().map(row_of).collect()
}

fn started_upload(file: &FileWithPreview) -> UploadProgress {
    UploadProgress {
        file_id: file.id.clone(),
        progress: 0,
        completed: false,
    }
}

fn progress_of(items: &[UploadProgress], file_id: &str) -> Option<UploadProgress> {
    let found = items.iter().find(|item| item.file_id == file_id);
    found.cloned()
}

fn has_upload(items: &[UploadProgress], file_id: &str) -> bool {
    items.iter().any(|item| item.file_id == file_id)
}

fn is_uploading_of(file_progress: Option<&UploadProgress>) -> bool {
    let Some(file_progress) = file_progress else {
        return false;
    };
    !file_progress.completed
}

fn percent_of(file_progress: Option<&UploadProgress>) -> u32 {
    let Some(file_progress) = file_progress else {
        return 0;
    };
    file_progress.progress
}

fn with_progress(items: &mut [UploadProgress], file_id: &str, progress: u32) {
    for item in items.iter_mut() {
        let is_target = item.file_id == file_id;
        if is_target {
            item.progress = progress;
        }
    }
}

fn with_completed(items: &mut [UploadProgress], file_id: &str) {
    for item in items.iter_mut() {
        let is_target = item.file_id == file_id;
        if is_target {
            item.completed = true;
        }
    }
}

/// The wait before the next chunk, now and then slowed by congestion.
fn next_chunk_delay() -> u64 {
    let spread = Math::random() * CHUNK_DELAY_SPREAD_MS;
    let delay = spread.floor() as u64;
    let is_congested = Math::random() < CONGESTION_CHANCE;
    if is_congested {
        return MIN_CHUNK_DELAY_MS + delay + CONGESTION_DELAY_MS;
    }
    MIN_CHUNK_DELAY_MS + delay
}

impl UploadRun {
    fn is_cancelled(&self) -> bool {
        let is_running = self
            .uploads
            .with_untracked(|items| has_upload(items, &self.file_id));
        !is_running
    }

    fn report(&self, progress: u32) {
        self.uploads
            .update(|items| with_progress(items, &self.file_id, progress));
    }

    fn complete(&self) {
        self.uploads
            .update(|items| with_completed(items, &self.file_id));
    }
}

/// Sends one chunk of a random size, reports the new share, then waits
/// for the next chunk or, once every byte is sent, for the full bar.
fn send_chunk(run: UploadRun, sent: SentBytes) {
    if run.is_cancelled() {
        return;
    }
    let spread = Math::random() * CHUNK_BYTES_SPREAD;
    let chunk_size = spread.floor() as u64;
    let sent_bytes = sent.uploaded + MIN_CHUNK_BYTES + chunk_size;
    let uploaded = run.total_bytes.min(sent_bytes);
    let sent_share = uploaded as f64 / run.total_bytes as f64;
    let progress = (sent_share * 100.0).floor() as u32;
    let mut last_reported = sent.last_reported;
    if progress > last_reported {
        last_reported = progress;
        run.report(progress);
    }
    let next = SentBytes {
        uploaded,
        last_reported,
    };
    let timeouts = run.timeouts;
    let has_more = uploaded < run.total_bytes;
    if has_more {
        let delay = next_chunk_delay();
        timeouts.schedule(move || send_chunk(run, next), delay);
        return;
    }
    timeouts.schedule(move || run.complete(), FILLED_BAR_PAUSE_MS);
}

/// One file of the list with the bar of its upload, each opening and
/// closing in place.
#[component]
fn UploadRow(
    file: FileRow,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    uploads: RwSignal<Vec<UploadProgress>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let FileRow {
        id,
        name,
        size,
        media_type,
    } = file;
    let watched_id = id.clone();
    let file_progress = Memo::new(move |_| uploads.with(|items| progress_of(items, &watched_id)));
    let is_uploading =
        Signal::derive(move || file_progress.with(|found| is_uploading_of(found.as_ref())));
    let progress = Signal::derive(move || file_progress.with(|found| percent_of(found.as_ref())));
    let progress_value = Signal::derive(move || f64::from(progress.get()));
    let bar = use_presence(is_uploading, motion);
    let kind = kind_of(&media_type, &name);
    let size_text = format_bytes(size, SIZE_DECIMALS);
    let remove_label = format!("Remove {name}");
    let uploading_label = StoredValue::new(format!("Uploading {name}"));
    let remove = move |_| on_remove.run(id.clone());
    view! {
        <div
            class="-mx-1 overflow-hidden px-1 py-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div data-uploading=move || presence_of(is_uploading.get()) class=FILE_ROW>
                <div class="flex items-center justify-between gap-2">
                    <div class="flex items-center gap-3 overflow-hidden transition-opacity duration-300 in-data-uploading:opacity-50">
                        <div class=ROW_ICON_TILE aria-hidden="true">
                            {file_icon_of(kind)}
                        </div>
                        <div class="flex min-w-0 flex-col gap-0.5">
                            <p class="truncate text-[13px] font-medium">{name}</p>
                            <p class="text-muted-foreground text-xs tabular-nums">{size_text}</p>
                        </div>
                    </div>
                    <Button
                        size=ButtonSize::Icon
                        variant=ButtonVariant::Ghost
                        class="text-muted-foreground hover:text-foreground -me-2"
                        on_click=remove
                        attr:aria-label=remove_label
                    >
                        <XIcon />
                    </Button>
                </div>
                <Show when=move || bar.is_mounted()>
                    <div class="overflow-hidden" style=move || bar.style() node_ref=bar.node()>
                        <Progress
                            value=progress_value
                            attr:aria-label=uploading_label.get_value()
                            class="flex-row-reverse items-center gap-2 pt-2"
                        >
                            <span
                                class="text-muted-foreground w-10 shrink-0 text-right text-xs tabular-nums"
                                aria-hidden="true"
                            >
                                {move || progress.get()}
                                "%"
                            </span>
                        </Progress>
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// The files kept, made when the list shows, so its first rows do not
/// enter.
#[component]
fn UploadList(
    #[prop(into)] files: Signal<Vec<FileRow>>,
    motion: Signal<PresenceMotion>,
    uploads: RwSignal<Vec<UploadProgress>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let rows = use_presence_list(files, |file: &FileRow| file.id.clone(), PresenceMode::Sync);
    view! {
        <div class="-my-1 flex w-full flex-col">
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <UploadRow
                    file=row.item
                    presence=row.presence
                    motion=motion
                    uploads=uploads
                    on_remove=on_remove
                />
            </For>
        </div>
    }
}

/// A drop zone whose new files upload with a progress bar each, dimmed
/// until they are sent.
#[component]
pub fn FileUpload13() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || item_variants_of(should_reduce_motion.get()));
    let uploads = RwSignal::new(Vec::<UploadProgress>::new());
    let timeouts = use_timeouts();
    let start_uploads = Callback::new(move |added: Vec<FileWithPreview>| {
        let new_items: Vec<UploadProgress> = added.iter().map(started_upload).collect();
        uploads.update(|current| current.extend(new_items));
        for file in &added {
            let run = UploadRun {
                file_id: file.id.clone(),
                total_bytes: file.file.size(),
                uploads,
                timeouts,
            };
            let first = SentBytes::default();
            timeouts.schedule(move || send_chunk(run, first), FIRST_CHUNK_DELAY_MS);
        }
    });
    let options = FileUploadOptions {
        multiple: true,
        max_files: Some(MAX_FILES),
        max_size: Some(MAX_SIZE),
        initial_files: initial_files(),
        on_files_added: Some(start_uploads),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let errors = upload.errors;
    let is_dragging = upload.is_dragging;
    let rows = Signal::derive(move || files.with(|files| rows_of(files)));
    let count = move || files.with(Vec::len);
    let has_files = move || count() > 0;
    let first_error = move || errors.with(|errors| errors.first().cloned());
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    let remove_upload = Callback::new(move |file_id: String| {
        uploads.update(|current| current.retain(|item| item.file_id != file_id));
        actions.remove_file(&file_id);
    });
    let remove_all_uploads = move |_| {
        timeouts.clear_all();
        uploads.set(Vec::new());
        actions.clear_files();
    };
    view! {
        <div class="flex w-full flex-col gap-2">
            <div
                on:dragenter=move |event| actions.handle_drag_enter(&event)
                on:dragleave=move |event| actions.handle_drag_leave(&event)
                on:dragover=move |event| actions.handle_drag_over(&event)
                on:drop=move |event| actions.handle_drop(&event)
                data-dragging=move || presence_of(is_dragging.get())
                data-files=move || presence_of(has_files())
                class=DROP_ZONE
            >
                <input
                    type="file"
                    accept=actions.accept()
                    multiple=actions.multiple()
                    node_ref=actions.input_ref()
                    on:change=move |event| actions.handle_file_change(&event)
                    class="sr-only"
                    aria-label="Upload files"
                />
                <Show when=has_files>
                    <div class="flex w-full flex-col gap-3">
                        <div class="flex items-center justify-between gap-2">
                            <h3 class="flex items-center gap-2 text-[13px] font-medium">
                                "Files" <span class=COUNT>{count}</span>
                            </h3>
                            <div class="flex gap-2">
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on_click=move |_| actions.open_file_dialog()
                                >
                                    <UploadIcon class="-ms-0.5 size-3.5 opacity-60" />
                                    "Add files"
                                </Button>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on_click=remove_all_uploads
                                >
                                    <Trash2Icon class="-ms-0.5 size-3.5 opacity-60" />
                                    "Remove all"
                                </Button>
                            </div>
                        </div>
                        <UploadList
                            files=rows
                            motion=motion
                            uploads=uploads
                            on_remove=remove_upload
                        />
                    </div>
                </Show>
                <Show when=move || !has_files()>
                    <div class="flex flex-col items-center justify-center px-4 py-3 text-center">
                        <div class=ICON_TILE aria-hidden="true">
                            <ImageIcon class="size-4" />
                        </div>
                        <p class="mb-1 text-[13px] font-medium">"Drop your files here"</p>
                        <p class="text-muted-foreground text-xs tabular-nums">
                            "Max " {MAX_FILES} " files · Up to " {max_size_text.clone()}
                        </p>
                        <Button
                            variant=ButtonVariant::Outline
                            class="mt-4"
                            on_click=move |_| actions.open_file_dialog()
                        >
                            <UploadIcon class="-ms-1 opacity-60" />
                            "Select files"
                        </Button>
                    </div>
                </Show>
            </div>
            {move || {
                first_error()
                    .map(|error| {
                        view! {
                            <p
                                role="alert"
                                class="text-destructive-ink flex items-center gap-1.5 text-xs"
                            >
                                <CircleAlertIcon class="size-3.5 shrink-0" />
                                <span>{error}</span>
                            </p>
                        }
                    })
            }}
        </div>
    }
}
