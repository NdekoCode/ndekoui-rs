use leptos::html::Tr;
use leptos::prelude::*;
use leptos::tachys::html::node_ref::node_ref;
use ndekoui_leptos::icons::{
    CircleAlertIcon, DownloadIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon,
    HeadphonesIcon, ImageIcon, Trash2Icon, UploadCloudIcon, UploadIcon, VideoIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};

use crate::components::hooks::use_file_upload::{
    FileMetadata, FileUploadOptions, FileWithPreview, UploadedFile, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

const MAX_SIZE: u64 = 10 * 1024 * 1024;

const MAX_FILES: usize = 10;

const SIZE_DECIMALS: i32 = 2;

const DOCUMENT_EXTENSIONS: [&str; 3] = [".pdf", ".doc", ".docx"];

const ARCHIVE_EXTENSIONS: [&str; 2] = [".zip", ".rar"];

const SPREADSHEET_EXTENSIONS: [&str; 2] = [".xls", ".xlsx"];

const FILE_ICON_CLASS: &str = "text-muted-foreground size-4";

const DROP_ZONE: &str = "flex min-h-56 flex-col items-center justify-center rounded-xl p-4 data-files:hidden group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

const COUNT: &str = "keycap-3d inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums text-muted-foreground";

const ROW_ACTION: &str = "text-muted-foreground hover:text-foreground";

const TABLE_FRAME: &str = "bg-card hairline-ring ring-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const ROW_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: ENTER_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

/// What a row of the table shows of its file.
#[derive(Clone, Debug, PartialEq)]
struct FileRow {
    id: String,
    name: String,
    size: u64,
    media_type: String,
    /// The page's own URL of a picked file, to download it again.
    local_url: Option<String>,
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

/// The extension in capitals, or `Unknown` for a name without one.
fn type_label_of(name: &str) -> String {
    let Some((_, extension)) = name.rsplit_once('.') else {
        return "Unknown".to_string();
    };
    extension.to_uppercase()
}

fn local_url_of(file: &FileWithPreview) -> Option<String> {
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
        local_url: local_url_of(file),
    }
}

fn rows_of(files: &[FileWithPreview]) -> Vec<FileRow> {
    files.iter().map(row_of).collect()
}

/// A link that downloads a picked file again; a stored file has none.
#[component]
fn DownloadAction(url: Option<String>, name: String) -> impl IntoView {
    let Some(url) = url else {
        return ().into_any();
    };
    let label = format!("Download {name}");
    view! {
        <Button
            size=ButtonSize::Icon
            variant=ButtonVariant::Ghost
            class=ROW_ACTION
            attr:aria-label=label
            href=url
            attr:download=name
        >
            <DownloadIcon />
        </Button>
    }
    .into_any()
}

/// One file of the table, fading in and out.
#[component]
fn FileTableRow(
    file: FileRow,
    presence: PresenceRow,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, ROW_VARIANTS);
    let row_node = node_ref::<Tr, _>(presence.node());
    let FileRow {
        id,
        name,
        size,
        media_type,
        local_url,
    } = file;
    let kind = kind_of(&media_type, &name);
    let type_label = type_label_of(&name);
    let size_text = format_bytes(size, SIZE_DECIMALS);
    let remove_label = format!("Remove {name}");
    let shown_name = name.clone();
    let remove = move |_| on_remove.run(id.clone());
    view! {
        <TableRow {..row_node} attr:style=move || presence.style()>
            <TableCell class="max-w-48 py-2 font-medium">
                <span class="flex items-center gap-2">
                    <span class="shrink-0" aria-hidden="true">
                        {file_icon_of(kind)}
                    </span>
                    <span class="truncate">{shown_name}</span>
                </span>
            </TableCell>
            <TableCell class="text-muted-foreground py-2">{type_label}</TableCell>
            <TableCell class="text-muted-foreground py-2 text-right tabular-nums">
                {size_text}
            </TableCell>
            <TableCell class="py-2 text-right whitespace-nowrap">
                <DownloadAction url=local_url name=name />
                <Button
                    size=ButtonSize::Icon
                    variant=ButtonVariant::Ghost
                    class=ROW_ACTION
                    attr:aria-label=remove_label
                    on_click=remove
                >
                    <Trash2Icon />
                </Button>
            </TableCell>
        </TableRow>
    }
}

/// The table of the files kept, made when it shows, so its first rows do
/// not enter.
#[component]
fn FileTable(
    #[prop(into)] files: Signal<Vec<FileRow>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let rows = use_presence_list(files, |file: &FileRow| file.id.clone(), PresenceMode::Sync);
    view! {
        <Table>
            <TableHeader>
                <TableRow class="hover:bg-transparent">
                    <TableHead class="h-9">"Name"</TableHead>
                    <TableHead class="h-9">"Type"</TableHead>
                    <TableHead class="h-9 text-right">"Size"</TableHead>
                    <TableHead class="h-9 w-0 text-right">
                        <span class="sr-only">"Actions"</span>
                    </TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <FileTableRow file=row.item presence=row.presence on_remove=on_remove />
                </For>
            </TableBody>
        </Table>
    }
}

/// A drop zone that gives way to a table of its files, each with its type,
/// its size and its actions.
#[component]
pub fn FileUpload11() -> impl IntoView {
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
                <div class="flex flex-col items-center justify-center text-center">
                    <div class=ICON_TILE aria-hidden="true">
                        <FileIcon class="size-4" />
                    </div>
                    <p class="mb-1 text-[13px] font-medium">"Upload files"</p>
                    <p class="text-muted-foreground text-xs tabular-nums">
                        "Max " {MAX_FILES} " files · Up to " {max_size_text}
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
            </div>
            <Show when=has_files>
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
                            <UploadCloudIcon class="-ms-0.5 size-3.5 opacity-60" />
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
                <div class=TABLE_FRAME>
                    <FileTable files=rows on_remove=remove />
                </div>
            </Show>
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
