use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleAlertIcon, ImageIcon, UploadIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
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

const ACCEPTED_TYPES: &str = "image/svg+xml,image/png,image/jpeg,image/jpg,image/gif";

const DROP_ZONE: &str = "relative flex min-h-52 flex-col items-center justify-center overflow-hidden rounded-xl p-4 group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

const FILE_ROW: &str = "bg-card hairline-ring ring-border flex items-center justify-between gap-2 rounded-xl p-2 pe-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

/// What a row shows of a file.
#[derive(Clone, PartialEq)]
struct FileRow {
    id: String,
    name: String,
    size: u64,
    preview: Option<String>,
}

fn initial_files() -> Vec<FileMetadata> {
    vec![
        stored_file("cover-draft.png", 1528737, "image/png", "cover-draft"),
        stored_file("team-offsite.jpg", 2345678, "image/jpeg", "team-offsite"),
        stored_file("product-shot.jpg", 3456789, "image/jpeg", "product-shot"),
    ]
}

fn stored_file(name: &str, size: u64, media_type: &str, id: &str) -> FileMetadata {
    FileMetadata {
        name: name.to_owned(),
        size,
        media_type: media_type.to_owned(),
        url: String::new(),
        id: id.to_owned(),
    }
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

fn background_of(url: &str) -> String {
    format!("background-image:url({url})")
}

/// The preview of a file the reader picked; a stored file shows a glyph.
fn local_preview_of(file: &FileWithPreview) -> Option<String> {
    let UploadedFile::Picked(_) = &file.file else {
        return None;
    };
    let preview = file.preview.clone()?;
    if preview.is_empty() {
        return None;
    }
    Some(preview)
}

fn row_of(file: &FileWithPreview) -> FileRow {
    FileRow {
        id: file.id.clone(),
        name: file.file.name(),
        size: file.file.size(),
        preview: local_preview_of(file),
    }
}

fn rows_of(files: &[FileWithPreview]) -> Vec<FileRow> {
    files.iter().map(row_of).collect()
}

/// A drop zone with a list of image files under it, each row opening and
/// closing its height as it comes and goes.
#[component]
pub fn FileUpload07() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        max_size: Some(MAX_SIZE),
        multiple: true,
        max_files: Some(MAX_FILES),
        initial_files: initial_files(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let errors = upload.errors;
    let is_dragging = upload.is_dragging;
    let should_reduce_motion = use_prefers_reduced_motion();
    let item_motion = Signal::derive(move || item_variants_of(should_reduce_motion.get()));
    let has_several_files = move || files.with(|files| files.len() > 1);
    let first_error = move || errors.with(|errors| errors.first().cloned());
    let file_rows = Signal::derive(move || files.with(|files| rows_of(files)));
    let rows = use_presence_list(
        file_rows,
        |row: &FileRow| row.id.clone(),
        PresenceMode::Sync,
    );
    let remove_file = Callback::new(move |id: String| actions.remove_file(&id));
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    view! {
        <div class="flex w-full flex-col gap-2">
            <div
                on:dragenter=move |event| actions.handle_drag_enter(&event)
                on:dragleave=move |event| actions.handle_drag_leave(&event)
                on:dragover=move |event| actions.handle_drag_over(&event)
                on:drop=move |event| actions.handle_drop(&event)
                data-dragging=move || presence_of(is_dragging.get())
                class=DROP_ZONE
            >
                <input
                    type="file"
                    accept=actions.accept()
                    multiple=actions.multiple()
                    node_ref=actions.input_ref()
                    on:change=move |event| actions.handle_file_change(&event)
                    class="sr-only"
                    aria-label="Upload image files"
                />
                <div class="flex flex-col items-center justify-center px-4 py-3 text-center">
                    <div class=ICON_TILE aria-hidden="true">
                        <ImageIcon class="size-4" />
                    </div>
                    <p class="mb-1 text-[13px] font-medium">"Drop your images here"</p>
                    <p class="text-muted-foreground text-xs">
                        "SVG, PNG, JPG or GIF (max. " {max_size_text} ")"
                    </p>
                    <Button
                        variant=ButtonVariant::Outline
                        class="mt-4"
                        on_click=move |_| actions.open_file_dialog()
                    >
                        <UploadIcon class="-ms-1 opacity-60" />
                        "Select images"
                    </Button>
                </div>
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
            <div class="-my-1 flex flex-col">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <FileItem
                        file=row.item
                        presence=row.presence
                        motion=item_motion
                        on_remove=remove_file
                    />
                </For>
            </div>
            <Show when=has_several_files>
                <div>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=move |_| actions.clear_files()
                    >
                        "Remove all files"
                    </Button>
                </div>
            </Show>
        </div>
    }
}

/// One file of the list, opening its height as it comes and closing it as
/// it goes.
#[component]
fn FileItem(
    file: FileRow,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove {}", file.name);
    let size_text = format_bytes(file.size, SIZE_DECIMALS);
    let name = file.name.clone();
    let removed = file.id.clone();
    let remove = move |_| on_remove.run(removed.clone());
    view! {
        <div
            class="-mx-1 overflow-hidden px-1 py-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class=FILE_ROW>
                <div class="flex items-center gap-3 overflow-hidden">
                    <Thumbnail file=file />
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
        </div>
    }
}

/// The picked image, or an image glyph for a stored file.
#[component]
fn Thumbnail(file: FileRow) -> impl IntoView {
    let Some(url) = file.preview else {
        return view! {
            <div
                role="img"
                aria-label=file.name
                class="bg-primary/15 flex size-10 shrink-0 items-center justify-center rounded-lg"
            >
                <ImageIcon class="text-primary-ink/70 size-4" />
            </div>
        }
        .into_any();
    };
    let style = background_of(&url);
    view! {
        <div
            role="img"
            aria-label=file.name
            class="size-10 shrink-0 rounded-lg bg-cover bg-center"
            style=style
        />
    }
    .into_any()
}
