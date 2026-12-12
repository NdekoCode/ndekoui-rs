use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleAlertIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon, HeadphonesIcon,
    ImageIcon, Trash2Icon, UploadIcon, VideoIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_file_upload::{
    FileMetadata, FileUploadOptions, FileWithPreview, UploadedFile, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MAX_SIZE: u64 = 5 * 1024 * 1024;

const MAX_FILES: usize = 6;

const SIZE_DECIMALS: i32 = 2;

const DOCUMENT_EXTENSIONS: [&str; 3] = [".pdf", ".doc", ".docx"];

const ARCHIVE_EXTENSIONS: [&str; 2] = [".zip", ".rar"];

const SPREADSHEET_EXTENSIONS: [&str; 2] = [".xls", ".xlsx"];

const FILE_ICON_CLASS: &str = "text-muted-foreground size-5";

const DROP_ZONE: &str = "relative flex min-h-52 flex-col items-center overflow-hidden rounded-xl p-4 not-data-files:justify-center group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

const COUNT: &str = "keycap-3d inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums text-muted-foreground";

const FILE_CARD: &str = "bg-card hairline-ring ring-border relative flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const LAYOUT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const TILE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const TILE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: TILE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: TILE_HIDDEN,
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

/// What a tile of the grid shows of its file.
#[derive(Clone, Debug, PartialEq)]
struct FileRow {
    id: String,
    name: String,
    size: u64,
    media_type: String,
    /// The page's own URL of a picked file, to show it.
    local_preview: Option<String>,
}

#[derive(Clone, Copy)]
enum FileKind {
    Document,
    Archive,
    Spreadsheet,
    Video,
    Audio,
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

fn tile_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TILE_VARIANTS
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
    FileKind::Other
}

fn file_icon_of(kind: FileKind) -> Element {
    match kind {
        FileKind::Document => rsx! {
            FileTextIcon { class: FILE_ICON_CLASS }
        },
        FileKind::Archive => rsx! {
            FileArchiveIcon { class: FILE_ICON_CLASS }
        },
        FileKind::Spreadsheet => rsx! {
            FileSpreadsheetIcon { class: FILE_ICON_CLASS }
        },
        FileKind::Video => rsx! {
            VideoIcon { class: FILE_ICON_CLASS }
        },
        FileKind::Audio => rsx! {
            HeadphonesIcon { class: FILE_ICON_CLASS }
        },
        FileKind::Other => rsx! {
            FileIcon { class: FILE_ICON_CLASS }
        },
    }
}

fn background_of(url: &str) -> String {
    format!("background-image:url({url})")
}

/// The top of a tile: the picture of a picked image, a tinted mark for a
/// stored one, or the icon of any other file.
fn file_preview_of(media_type: &str, name: &str, local_preview: Option<String>) -> Element {
    let is_image = media_type.starts_with("image/");
    if !is_image {
        let kind = kind_of(media_type, name);
        return rsx! {
            div {
                class: "bg-foreground/[0.04] flex aspect-square items-center justify-center rounded-t-[inherit]",
                aria_hidden: "true",
                {file_icon_of(kind)}
            }
        };
    }
    if let Some(url) = local_preview {
        return rsx! {
            div {
                role: "img",
                aria_label: name,
                class: "aspect-square rounded-t-[inherit] bg-cover bg-center",
                style: background_of(&url),
            }
        };
    }
    rsx! {
        div {
            role: "img",
            aria_label: name,
            class: "bg-primary/15 flex aspect-square items-center justify-center rounded-t-[inherit]",
            ImageIcon { class: "text-primary-ink/70 size-5" }
        }
    }
}

fn local_preview_of(file: &FileWithPreview) -> Option<String> {
    let UploadedFile::Picked(_) = &file.file else {
        return None;
    };
    file.preview.clone()
}

fn row_of(file: &FileWithPreview) -> FileRow {
    FileRow {
        id: file.id.clone(),
        name: file.file.name(),
        size: file.file.size(),
        media_type: file.file.media_type(),
        local_preview: local_preview_of(file),
    }
}

fn rows_of(files: &[FileWithPreview]) -> Vec<FileRow> {
    files.iter().map(row_of).collect()
}

/// The ids of the files in order, which the grid's layout follows.
fn layout_of(files: &[FileRow]) -> String {
    let ids: Vec<&str> = files.iter().map(|file| file.id.as_str()).collect();
    ids.join("\n")
}

/// One file of the grid, scaling in and out.
#[component]
fn FileTile(
    file: FileRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let preview = file_preview_of(&file.media_type, &file.name, file.local_preview.clone());
    let size_text = format_bytes(file.size, SIZE_DECIMALS);
    let remove_label = format!("Remove {}", file.name);
    let removed_id = file.id.clone();
    rsx! {
        div {
            class: FILE_CARD,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {preview}
            Button {
                size: ButtonSize::Icon,
                onclick: move |_| on_remove.call(removed_id.clone()),
                aria_label: remove_label,
                class: "border-background absolute -end-2 -top-2 size-6 border-2 ring-0",
                XIcon { class: "size-3.5" }
            }
            div { class: "flex min-w-0 flex-col gap-0.5 p-3",
                p { class: "truncate text-[13px] font-medium", "{file.name}" }
                p { class: "text-muted-foreground truncate text-xs tabular-nums",
                    "{size_text}"
                }
            }
        }
    }
}

/// The grid of the files kept, made when it shows, so its first tiles do
/// not enter. The tiles slide to close the gap a removed one leaves.
#[component]
fn FileGrid(
    files: Vec<FileRow>,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let layout = layout_of(&files);
    // Measures the tiles before the grid below changes the page.
    slide.follow(&layout, &LAYOUT_TRANSITION, should_reduce_motion());
    let list = use_presence_list(
        &files,
        |file: &FileRow| file.id.clone(),
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    rsx! {
        div {
            class: "grid grid-cols-2 gap-4 md:grid-cols-3",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                FileTile {
                    key: "{row.key}",
                    file: row.item,
                    presence: row.presence,
                    motion,
                    on_remove,
                }
            }
        }
    }
}

/// A drop zone that fills with a grid of file tiles, images shown, the
/// other tiles sliding into a removed one's place.
#[component]
pub fn FileUpload12() -> Element {
    let options = FileUploadOptions {
        multiple: true,
        max_files: Some(MAX_FILES),
        max_size: Some(MAX_SIZE),
        initial_files: initial_files(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = tile_variants_of(should_reduce_motion());
    let rows = rows_of(&upload.files.read());
    let errors = upload.errors.read();
    let is_dragging = upload.is_dragging;
    let count = rows.len();
    let has_files = count > 0;
    let first_error = errors.first().cloned();
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    rsx! {
        div { class: "flex w-full flex-col gap-2",
            div {
                ondragenter: move |event| actions.handle_drag_enter(event),
                ondragleave: move |event| actions.handle_drag_leave(event),
                ondragover: move |event| actions.handle_drag_over(event),
                ondrop: move |event| actions.handle_drop(event),
                "data-dragging": presence_of(is_dragging()),
                "data-files": presence_of(has_files),
                class: DROP_ZONE,
                input {
                    r#type: "file",
                    accept: actions.accept(),
                    multiple: actions.multiple(),
                    "data-ndekoui-upload-input": actions.input_mark(),
                    onmounted: move |event| actions.on_input_mounted(event),
                    onchange: move |event| actions.handle_file_change(event),
                    class: "sr-only",
                    aria_label: "Upload files",
                }
                if has_files {
                    div { class: "flex w-full flex-col gap-3",
                        div { class: "flex items-center justify-between gap-2",
                            h3 { class: "flex items-center gap-2 text-[13px] font-medium",
                                "Files"
                                span { class: COUNT, "{count}" }
                            }
                            div { class: "flex gap-2",
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| actions.open_file_dialog(),
                                    UploadIcon { class: "-ms-0.5 size-3.5 opacity-60" }
                                    "Add files"
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| actions.clear_files(),
                                    Trash2Icon { class: "-ms-0.5 size-3.5 opacity-60" }
                                    "Remove all"
                                }
                            }
                        }
                        FileGrid {
                            files: rows,
                            motion,
                            on_remove: move |id: String| actions.remove_file(&id),
                        }
                    }
                } else {
                    div { class: "flex flex-col items-center justify-center px-4 py-3 text-center",
                        div { class: ICON_TILE, aria_hidden: "true",
                            ImageIcon { class: "size-4" }
                        }
                        p { class: "mb-1 text-[13px] font-medium", "Drop your files here" }
                        p { class: "text-muted-foreground text-xs tabular-nums",
                            "Max {MAX_FILES} files · Up to {max_size_text}"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            class: "mt-4",
                            onclick: move |_| actions.open_file_dialog(),
                            UploadIcon { class: "-ms-1 opacity-60" }
                            "Select files"
                        }
                    }
                }
            }
            if let Some(error) = first_error {
                p {
                    role: "alert",
                    class: "text-destructive-ink flex items-center gap-1.5 text-xs",
                    CircleAlertIcon { class: "size-3.5 shrink-0" }
                    span { "{error}" }
                }
            }
        }
    }
}
