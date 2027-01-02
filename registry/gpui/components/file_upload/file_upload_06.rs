use gpui::Role;
use ndekoui_gpui::icons::{CircleAlertIcon, ImageIcon, UploadIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileMetadata, FileUploadOptions, FileWithPreview, UploadedFile, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MAX_SIZE: u64 = 5 * 1024 * 1024;

const MAX_FILES: usize = 6;

const SIZE_DECIMALS: i32 = 2;

const ACCEPTED_TYPES: &str = "image/svg+xml,image/png,image/jpeg,image/jpg,image/gif";

fn drop_zone_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .min_h(rems(13.0))
        .flex_col()
        .items_center()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_4()
        .group("group")
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong)
        .unless_data("files", |look| look.justify_center())
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("dragging", |look| {
            look.scale(1.01)
                .border_color(theme().primary.opacity(0.5))
                .bg(theme().primary.opacity(0.04))
        })
        .motion_reduce(|look| look.when_data("dragging", |look| look.scale(1.0)))
}

fn icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .mb_3()
        .flex()
        .size_10()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_data("group", "dragging", |look| look.translate_y(rems(-0.125)))
        .motion_reduce(|look| {
            look.group_data("group", "dragging", |look| look.translate_y(px(0.0)))
        })
}

fn count_look() -> Look {
    Look::new()
        .keycap_3d()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .px_1()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().muted_foreground)
}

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

fn background_of(url: &str) -> Look {
    Look::new().picture(url)
}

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

fn layout_of(tiles: &[Tile]) -> String {
    let ids: Vec<&str> = tiles.iter().map(|tile| tile.id.as_str()).collect();
    ids.join("\n")
}

pub struct FileUpload06 {
    key: Key,
}

component!(FileUpload06);
ndekoui_gpui::default_new!(FileUpload06);

#[allow(dead_code)]
impl FileUpload06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            max_size: Some(MAX_SIZE),
            multiple: true,
            max_files: Some(MAX_FILES),
            initial_files: initial_files(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let files = upload.files.read();
        let errors = upload.errors.read();
        let is_dragging = upload.is_dragging;
        let file_count = files.len();
        let has_files = file_count > 0;
        let is_full = file_count >= MAX_FILES;
        let first_error = errors.first().cloned();
        let tiles = tiles_of(&files);
        let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
        div()
            .look(Look::new().flex().w_full().flex_col().gap_2())
            .child(
                actions.drop_area(
                    div()
                        .look(drop_zone_look())
                        .data("dragging", presence_of(is_dragging()).is_some())
                        .data("dragging=true", presence_of(is_dragging()).is_some())
                        .data("files", presence_of(has_files).is_some())
                        .map(|parent| {
                            if has_files {
                                return parent.child(
                                    div()
                                        .look(Look::new().flex().w_full().flex_col().gap_3())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_2(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .items_center()
                                                                .gap_2()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child("Uploaded files")
                                                        .child(
                                                            div()
                                                                .look(count_look())
                                                                .child(file_count.to_string()),
                                                        ),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Outline)
                                                        .size(ButtonSize::Sm)
                                                        .on_click({
                                                            let actions = actions.clone();
                                                            move |_| actions.open_file_dialog()
                                                        })
                                                        .disabled(is_full)
                                                        .child(
                                                            UploadIcon::new().look(
                                                                Look::new()
                                                                    .ml_neg_0p5()
                                                                    .size_3p5()
                                                                    .opacity(0.6),
                                                            ),
                                                        )
                                                        .child("Add more"),
                                                ),
                                        )
                                        .child(
                                            TileGrid::new(tiles).on_remove(move |id: String| {
                                                actions.remove_file(&id)
                                            }),
                                        ),
                                );
                            }
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .px_4()
                                            .py_3()
                                            .text_center(),
                                    )
                                    .child(
                                        div()
                                            .look(icon_tile_look())
                                            .data("aria-hidden", true)
                                            .child(ImageIcon::new().look(Look::new().size_4())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mb_1()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Drop your images here"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!(
                                                "SVG, PNG, JPG or GIF (max. {max_size_text})"
                                            )),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().mt_4())
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| actions.open_file_dialog())
                                            .child(
                                                UploadIcon::new()
                                                    .look(Look::new().ml_neg_1().opacity(0.6)),
                                            )
                                            .child("Select images"),
                                    ),
                            )
                        }),
                ),
            )
            .when_some(first_error, |parent, error| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .role(Role::Alert)
                        .child(CircleAlertIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                        .child(div().child(error)),
                )
            })
    }
}

struct TileGrid {
    key: Key,
    tiles: Vec<Tile>,
    on_remove: EventHandler<String>,
}

component!(TileGrid);

impl TileGrid {
    #[track_caller]
    pub fn new(tiles: Vec<Tile>) -> Self {
        Self {
            key: Key::here(),
            tiles,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for TileGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tiles, on_remove, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let tile_motion = tile_variants_of(reduce);
        let layout = layout_of(&tiles);
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &LAYOUT_TRANSITION, reduce);
        let rows = use_presence_list(
            window,
            cx,
            &tiles,
            |tile: &Tile| tile.id.clone(),
            PresenceMode::PopLayout,
        );
        let tile_rows = rows.rows();
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .md(|look| look.grid_cols(3)),
            )
            .children(tile_rows.into_iter().map(|row| {
                TileRow::new(row.item, row.presence, tile_motion)
                    .key(row.key.clone())
                    .on_remove({
                        let on_remove = on_remove.clone();
                        move |event| on_remove.call(event)
                    })
            }))
    }
}

struct TileRow {
    key: Key,
    tile: Tile,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(TileRow);

impl TileRow {
    #[track_caller]
    pub fn new(tile: Tile, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            tile,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for TileRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tile,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let removed = tile.id.clone();
        let name = tile.name.clone();
        div()
            .look(cn([
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .relative()
                    .aspect_square()
                    .rounded(theme().radius_lg),
                presence.look(),
            ]))
            .child(Thumbnail::new(tile))
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .border_color(theme().background)
                            .absolute()
                            .right_neg_2()
                            .top_neg_2()
                            .size_6()
                            .border_2()
                            .ring_width(px(0.0)),
                    )
                    .size(ButtonSize::Icon)
                    .on_click(move |_| on_remove.call(removed.clone()))
                    .aria_label(format!("Remove {name}"))
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
            .carried(presence)
    }
}

struct Thumbnail {
    key: Key,
    tile: Tile,
}

component!(Thumbnail);

impl Thumbnail {
    #[track_caller]
    pub fn new(tile: Tile) -> Self {
        Self {
            key: Key::here(),
            tile,
        }
    }
}

impl RenderOnce for Thumbnail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tile, .. } = self;

        let Some(url) = tile.preview else {
            return div()
                .look(
                    Look::new()
                        .bg(theme().primary.opacity(0.15))
                        .flex()
                        .size_full()
                        .items_center()
                        .justify_center()
                        .rounded_inherit(),
                )
                .role(Role::Image)
                .aria_label(tile.name.clone())
                .child(
                    ImageIcon::new().look(
                        Look::new()
                            .text_color(theme().primary_ink.opacity(0.7))
                            .size_5(),
                    ),
                )
                .into_any_element();
        };
        div()
            .look(cn([
                Look::new()
                    .size_full()
                    .rounded_inherit()
                    .object_fit(ObjectFit::Cover),
                background_of(&url),
            ]))
            .role(Role::Image)
            .aria_label(tile.name.clone())
            .into_any_element()
    }
}
