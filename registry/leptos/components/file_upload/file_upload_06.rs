use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleAlertIcon, ImageIcon, UploadIcon, XIcon};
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

const ACCEPTED_TYPES: &str = "image/svg+xml,image/png,image/jpeg,image/jpg,image/gif";

const DROP_ZONE: &str = "relative flex min-h-52 flex-col items-center overflow-hidden rounded-xl p-4 not-data-files:justify-center group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

const COUNT: &str = "keycap-3d inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums text-muted-foreground";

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

/// What a tile shows of a file.
#[derive(Clone, PartialEq)]
struct Tile {
    id: String,
    name: String,
    preview: Option<String>,
}

fn initial_files() -> Vec<FileMetadata> {
    vec![
        stored_file("cover-draft.png", 1528737, "image/png", "cover-draft"),
        stored_file("team-offsite.jpg", 2345678, "image/jpeg", "team-offsite"),
        stored_file("product-shot.jpg", 1874211, "image/jpeg", "product-shot"),
        stored_file("office-plan.png", 982344, "image/png", "office-plan"),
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

fn tile_of(file: &FileWithPreview) -> Tile {
    Tile {
        id: file.id.clone(),
        name: file.file.name(),
        preview: local_preview_of(file),
    }
}

fn tiles_of(files: &[FileWithPreview]) -> Vec<Tile> {
    files.iter().map(tile_of).collect()
}

/// A drop zone that fills with a grid of image tiles, each removable, the
/// others gliding to close the gap.
#[component]
pub fn FileUpload06() -> impl IntoView {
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
    let file_count = move || files.with(|files| files.len());
    let has_files = move || file_count() > 0;
    let is_full = Signal::derive(move || file_count() >= MAX_FILES);
    let first_error = move || errors.with(|errors| errors.first().cloned());
    let tiles = Signal::derive(move || files.with(|files| tiles_of(files)));
    let remove_file = Callback::new(move |id: String| actions.remove_file(&id));
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    let empty_state = move || {
        let max_size_text = max_size_text.clone();
        view! {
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
        }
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
                    aria-label="Upload image files"
                />
                <Show when=has_files fallback=empty_state>
                    <div class="flex w-full flex-col gap-3">
                        <div class="flex items-center justify-between gap-2">
                            <h3 class="flex items-center gap-2 text-[13px] font-medium">
                                "Uploaded files" <span class=COUNT>{file_count}</span>
                            </h3>
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=move |_| actions.open_file_dialog()
                                disabled=is_full
                            >
                                <UploadIcon class="-ms-0.5 size-3.5 opacity-60" />
                                "Add more"
                            </Button>
                        </div>
                        <TileGrid tiles=tiles on_remove=remove_file />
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

/// The grid of tiles. Its rows start at rest each time it appears, as the
/// list is made again with the grid.
#[component]
fn TileGrid(tiles: Signal<Vec<Tile>>, on_remove: Callback<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let tile_motion = Signal::derive(move || tile_variants_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(tiles.get_untracked());
    // Effects run after mount, and never on the server. The tiles are
    // measured before the page shows the new grid, then glide there.
    Effect::new(move |_| {
        let next = tiles.get();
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
        |tile: &Tile| tile.id.clone(),
        PresenceMode::PopLayout,
    );
    view! {
        <div class="grid grid-cols-2 gap-4 md:grid-cols-3" node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <TileRow tile=row.item presence=row.presence motion=tile_motion on_remove=on_remove />
            </For>
        </div>
    }
}

/// One image tile with its remove badge, entering and leaving its place.
#[component]
fn TileRow(
    tile: Tile,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove {}", tile.name);
    let removed = tile.id.clone();
    let remove = move |_| on_remove.run(removed.clone());
    view! {
        <div
            class="bg-foreground/[0.04] relative aspect-square rounded-lg"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <Thumbnail tile=tile />
            <Button
                size=ButtonSize::Icon
                on_click=remove
                attr:aria-label=remove_label
                class="border-background absolute -end-2 -top-2 size-6 border-2 ring-0"
            >
                <XIcon class="size-3.5" />
            </Button>
        </div>
    }
}

/// The picked image, or an image glyph for a stored file.
#[component]
fn Thumbnail(tile: Tile) -> impl IntoView {
    let Some(url) = tile.preview else {
        return view! {
            <div
                role="img"
                aria-label=tile.name
                class="bg-primary/15 flex size-full items-center justify-center rounded-[inherit]"
            >
                <ImageIcon class="text-primary-ink/70 size-5" />
            </div>
        }
        .into_any();
    };
    let style = background_of(&url);
    view! {
        <div
            role="img"
            aria-label=tile.name
            class="size-full rounded-[inherit] bg-cover bg-center"
            style=style
        />
    }
    .into_any()
}
