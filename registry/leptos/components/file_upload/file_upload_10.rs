use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CircleAlertIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon, HeadphonesIcon,
    ImageIcon, Trash2Icon, UploadIcon, VideoIcon, XIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_file_upload::{
    FileMetadata, FileUploadOptions, FileWithPreview, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MAX_SIZE: u64 = 10 * 1024 * 1024;

const MAX_FILES: usize = 10;

const SIZE_DECIMALS: i32 = 2;

const DOCUMENT_EXTENSIONS: [&str; 3] = [".pdf", ".doc", ".docx"];

const ARCHIVE_EXTENSIONS: [&str; 2] = [".zip", ".rar"];

const SPREADSHEET_EXTENSIONS: [&str; 2] = [".xls", ".xlsx"];

const FILE_ICON_CLASS: &str = "size-4";

const DROP_ZONE: &str = "flex min-h-56 flex-col items-center rounded-xl p-4 not-data-files:justify-center group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

const ROW_ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const FILE_ROW: &str =
    "bg-foreground/[0.04] flex items-center justify-between gap-2 rounded-xl p-2 pe-3";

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
        stored_file(
            "brand-guidelines.pdf",
            528737,
            "application/pdf",
            "brand-guidelines",
        ),
        stored_file("q3-roadmap.zip", 252873, "application/zip", "q3-roadmap"),
        stored_file(
            "budget-2027.xlsx",
            352873,
            "application/xlsx",
            "budget-2027",
        ),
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

/// One file of the list, opening and closing in place.
#[component]
fn FileListRow(
    file: FileRow,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let kind = kind_of(&file.media_type, &file.name);
    let size_text = format_bytes(file.size, SIZE_DECIMALS);
    let remove_label = format!("Remove {}", file.name);
    let removed_id = file.id;
    let remove = move |_| on_remove.run(removed_id.clone());
    view! {
        <div
            class="-mx-1 overflow-hidden px-1 py-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class=FILE_ROW>
                <div class="flex items-center gap-3 overflow-hidden">
                    <div class=ROW_ICON_TILE aria-hidden="true">
                        {file_icon_of(kind)}
                    </div>
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <p class="truncate text-[13px] font-medium">{file.name}</p>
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
        </div>
    }
}

/// The files kept, made when the list shows, so its first rows do not
/// enter.
#[component]
fn FileList(
    #[prop(into)] files: Signal<Vec<FileRow>>,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let rows = use_presence_list(files, |file: &FileRow| file.id.clone(), PresenceMode::Sync);
    view! {
        <div class="-my-1 flex w-full flex-col">
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <FileListRow
                    file=row.item
                    presence=row.presence
                    motion=motion
                    on_remove=on_remove
                />
            </For>
        </div>
    }
}

/// A drop zone that lists its files, each row opening and closing in place.
#[component]
pub fn FileUpload10() -> impl IntoView {
    let options = FileUploadOptions {
        multiple: true,
        max_files: Some(MAX_FILES),
        max_size: Some(MAX_SIZE),
        initial_files: initial_files(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let errors = upload.errors;
    let is_dragging = upload.is_dragging;
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || item_variants_of(should_reduce_motion.get()));
    let rows = Signal::derive(move || files.with(|files| rows_of(files)));
    let count = move || files.with(Vec::len);
    let has_files = move || count() > 0;
    let can_add_more = move || count() < MAX_FILES;
    let first_error = move || errors.with(|errors| errors.first().cloned());
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    let remove = Callback::new(move |id: String| actions.remove_file(&id));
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
                                "Uploaded files" <span class=COUNT>{count}</span>
                            </h3>
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=move |_| actions.clear_files()
                            >
                                <Trash2Icon class="-ms-0.5 size-3.5 opacity-60" />
                                "Remove all"
                            </Button>
                        </div>
                        <FileList files=rows motion=motion on_remove=remove />
                        <Show when=can_add_more>
                            <Button
                                variant=ButtonVariant::Outline
                                class="mt-1 w-full"
                                on_click=move |_| actions.open_file_dialog()
                            >
                                <UploadIcon class="-ms-1 opacity-60" />
                                "Add more"
                            </Button>
                        </Show>
                    </div>
                </Show>
                <Show when=move || !has_files()>
                    <div class="flex flex-col items-center justify-center text-center">
                        <div class=ICON_TILE aria-hidden="true">
                            <FileIcon class="size-4" />
                        </div>
                        <p class="mb-1 text-[13px] font-medium">"Upload files"</p>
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
