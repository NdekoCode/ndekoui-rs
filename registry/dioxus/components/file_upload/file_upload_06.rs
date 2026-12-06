use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleAlertIcon, ImageIcon, UploadIcon, XIcon};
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

/// The order of the tiles, which the grid's slide follows.
fn layout_of(tiles: &[Tile]) -> String {
    let ids: Vec<&str> = tiles.iter().map(|tile| tile.id.as_str()).collect();
    ids.join("\n")
}

/// A drop zone that fills with a grid of image tiles, each removable, the
/// others gliding to close the gap.
#[component]
pub fn FileUpload06() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        max_size: Some(MAX_SIZE),
        multiple: true,
        max_files: Some(MAX_FILES),
        initial_files: initial_files(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files.read();
    let errors = upload.errors.read();
    let is_dragging = upload.is_dragging;
    let file_count = files.len();
    let has_files = file_count > 0;
    let is_full = file_count >= MAX_FILES;
    let first_error = errors.first().cloned();
    let tiles = tiles_of(&files);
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
                    aria_label: "Upload image files",
                }
                if has_files {
                    div { class: "flex w-full flex-col gap-3",
                        div { class: "flex items-center justify-between gap-2",
                            h3 { class: "flex items-center gap-2 text-[13px] font-medium",
                                "Uploaded files"
                                span { class: COUNT, "{file_count}" }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| actions.open_file_dialog(),
                                disabled: is_full,
                                UploadIcon { class: "-ms-0.5 size-3.5 opacity-60" }
                                "Add more"
                            }
                        }
                        TileGrid {
                            tiles,
                            on_remove: move |id: String| actions.remove_file(&id),
                        }
                    }
                } else {
                    div { class: "flex flex-col items-center justify-center px-4 py-3 text-center",
                        div { class: ICON_TILE, aria_hidden: "true",
                            ImageIcon { class: "size-4" }
                        }
                        p { class: "mb-1 text-[13px] font-medium", "Drop your images here" }
                        p { class: "text-muted-foreground text-xs",
                            "SVG, PNG, JPG or GIF (max. {max_size_text})"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            class: "mt-4",
                            onclick: move |_| actions.open_file_dialog(),
                            UploadIcon { class: "-ms-1 opacity-60" }
                            "Select images"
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

/// The grid of tiles. Its rows start at rest each time it appears, as the
/// list is made again with the grid.
#[component]
fn TileGrid(tiles: Vec<Tile>, on_remove: EventHandler<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let tile_motion = tile_variants_of(reduce);
    let layout = layout_of(&tiles);
    let slide = use_layout_slide();
    // Measures the tiles before the grid below changes the page.
    slide.follow(&layout, &LAYOUT_TRANSITION, reduce);
    let rows = use_presence_list(
        &tiles,
        |tile: &Tile| tile.id.clone(),
        PresenceMode::PopLayout,
    );
    let tile_rows = rows.rows();
    rsx! {
        div {
            class: "grid grid-cols-2 gap-4 md:grid-cols-3",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in tile_rows {
                TileRow {
                    key: "{row.key}",
                    tile: row.item,
                    presence: row.presence,
                    motion: tile_motion,
                    on_remove,
                }
            }
        }
    }
}

/// One image tile with its remove badge, entering and leaving its place.
#[component]
fn TileRow(
    tile: Tile,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let removed = tile.id.clone();
    let name = tile.name.clone();
    rsx! {
        div {
            class: "bg-foreground/[0.04] relative aspect-square rounded-lg",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Thumbnail { tile }
            Button {
                size: ButtonSize::Icon,
                onclick: move |_| on_remove.call(removed.clone()),
                aria_label: "Remove {name}",
                class: "border-background absolute -end-2 -top-2 size-6 border-2 ring-0",
                XIcon { class: "size-3.5" }
            }
        }
    }
}

/// The picked image, or an image glyph for a stored file.
#[component]
fn Thumbnail(tile: Tile) -> Element {
    let Some(url) = tile.preview else {
        return rsx! {
            div {
                role: "img",
                aria_label: tile.name,
                class: "bg-primary/15 flex size-full items-center justify-center rounded-[inherit]",
                ImageIcon { class: "text-primary-ink/70 size-5" }
            }
        };
    };
    rsx! {
        div {
            role: "img",
            aria_label: tile.name,
            class: "size-full rounded-[inherit] bg-cover bg-center",
            style: background_of(&url),
        }
    }
}
