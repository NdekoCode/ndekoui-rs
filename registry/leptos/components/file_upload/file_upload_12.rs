use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CircleAlertIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon, HeadphonesIcon,
    ImageIcon, Trash2Icon, UploadIcon, VideoIcon, XIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn file_icon_of(kind: FileKind) -> AnyView {
    match kind {
        FileKind::Document => view! { <FileTextIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Archive => view! { <FileArchiveIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Spreadsheet => view! { <FileSpreadsheetIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Video => view! { <VideoIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Audio => view! { <HeadphonesIcon class=FILE_ICON_CLASS /> }.into_any(),
        FileKind::Other => view! { <FileIcon class=FILE_ICON_CLASS /> }.into_any(),
    }
}

fn background_of(url: &str) -> String {
    format!("background-image:url({url})")
}

/// The top of a tile: the picture of a picked image, a tinted mark for a
/// stored one, or the icon of any other file.
fn file_preview_of(media_type: &str, name: &str, local_preview: Option<String>) -> AnyView {
    let is_image = media_type.starts_with("image/");
    if !is_image {
        let kind = kind_of(media_type, name);
        return view! {
            <div
                class="bg-foreground/[0.04] flex aspect-square items-center justify-center rounded-t-[inherit]"
                aria-hidden="true"
            >
                {file_icon_of(kind)}
            </div>
        }
        .into_any();
    }
    let label = name.to_string();
    if let Some(url) = local_preview {
        let style = background_of(&url);
        return view! {
            <div
                role="img"
                aria-label=label
                class="aspect-square rounded-t-[inherit] bg-cover bg-center"
                style=style
            />
        }
        .into_any();
    }
    view! {
        <div
            role="img"
            aria-label=label
            class="bg-primary/15 flex aspect-square items-center justify-center rounded-t-[inherit]"
        >
            <ImageIcon class="text-primary-ink/70 size-5" />
        </div>
    }
    .into_any()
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

/// One file of the grid, scaling in and out.
#[component]
fn FileTile(
    file: FileRow,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let FileRow {
        id,
        name,
        size,
        media_type,
        local_preview,
    } = file;
    let preview = file_preview_of(&media_type, &name, local_preview);
    let size_text = format_bytes(size, SIZE_DECIMALS);
    let remove_label = format!("Remove {name}");
    let remove = move |_| on_remove.run(id.clone());
    view! {
        <div class=FILE_CARD style=move || presence.style() node_ref=presence.node()>
            {preview}
            <Button
                size=ButtonSize::Icon
                on_click=remove
                attr:aria-label=remove_label
                class="border-background absolute -end-2 -top-2 size-6 border-2 ring-0"
            >
                <XIcon class="size-3.5" />
            </Button>
            <div class="flex min-w-0 flex-col gap-0.5 p-3">
                <p class="truncate text-[13px] font-medium">{name}</p>
                <p class="text-muted-foreground truncate text-xs tabular-nums">{size_text}</p>
            </div>
        </div>
    }
}

/// The grid of the files kept, made when it shows, so its first tiles do
/// not enter. The tiles slide to close the gap a removed one leaves.
#[component]
fn FileGrid(
    #[prop(into)] files: Signal<Vec<FileRow>>,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let drawn = RwSignal::new(files.get_untracked());
    // Effects run after mount, and never on the server. The tiles are
    // measured before the page shows the new grid, then slide there.
    Effect::new(move |_| {
        let next = files.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(LAYOUT_TRANSITION, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |file: &FileRow| file.id.clone(),
        PresenceMode::PopLayout,
    );
    view! {
        <div class="grid grid-cols-2 gap-4 md:grid-cols-3" node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <FileTile
                    file=row.item
                    presence=row.presence
                    motion=motion
                    on_remove=on_remove
                />
            </For>
        </div>
    }
}

/// A drop zone that fills with a grid of file tiles, images shown, the
/// other tiles sliding into a removed one's place.
#[component]
pub fn FileUpload12() -> impl IntoView {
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
    let motion = Signal::derive(move || tile_variants_of(should_reduce_motion.get()));
    let rows = Signal::derive(move || files.with(|files| rows_of(files)));
    let count = move || files.with(Vec::len);
    let has_files = move || count() > 0;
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
                                    on_click=move |_| actions.clear_files()
                                >
                                    <Trash2Icon class="-ms-0.5 size-3.5 opacity-60" />
                                    "Remove all"
                                </Button>
                            </div>
                        </div>
                        <FileGrid files=rows motion=motion on_remove=remove />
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
