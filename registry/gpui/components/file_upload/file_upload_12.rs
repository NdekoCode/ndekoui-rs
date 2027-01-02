use gpui::Role;
use ndekoui_gpui::icons::{
    CircleAlertIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon, HeadphonesIcon,
    ImageIcon, Trash2Icon, UploadIcon, VideoIcon, XIcon,
};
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

const DOCUMENT_EXTENSIONS: [&str; 3] = [".pdf", ".doc", ".docx"];

const ARCHIVE_EXTENSIONS: [&str; 2] = [".zip", ".rar"];

const SPREADSHEET_EXTENSIONS: [&str; 2] = [".xls", ".xlsx"];

fn file_icon_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_5()
}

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

fn file_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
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

#[derive(Clone, Debug, PartialEq)]
struct FileRow {
    id: String,
    name: String,
    size: u64,
    media_type: String,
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

fn file_icon_of(kind: FileKind) -> AnyElement {
    match kind {
        FileKind::Document => FileTextIcon::new()
            .look(file_icon_look())
            .into_any_element(),
        FileKind::Archive => FileArchiveIcon::new()
            .look(file_icon_look())
            .into_any_element(),
        FileKind::Spreadsheet => FileSpreadsheetIcon::new()
            .look(file_icon_look())
            .into_any_element(),
        FileKind::Video => VideoIcon::new().look(file_icon_look()).into_any_element(),
        FileKind::Audio => HeadphonesIcon::new()
            .look(file_icon_look())
            .into_any_element(),
        FileKind::Other => FileIcon::new().look(file_icon_look()).into_any_element(),
    }
}

fn background_of(url: &str) -> Look {
    Look::new().picture(url)
}

fn file_preview_of(media_type: &str, name: &str, local_preview: Option<String>) -> AnyElement {
    let is_image = media_type.starts_with("image/");
    if !is_image {
        let kind = kind_of(media_type, name);
        return div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .aspect_square()
                    .items_center()
                    .justify_center()
                    .rounded_t_inherit(),
            )
            .data("aria-hidden", true)
            .child(file_icon_of(kind))
            .into_any_element();
    }
    if let Some(url) = local_preview {
        return div()
            .look(cn([
                Look::new()
                    .aspect_square()
                    .rounded_t_inherit()
                    .object_fit(ObjectFit::Cover),
                background_of(&url),
            ]))
            .role(Role::Image)
            .aria_label(name.to_string())
            .into_any_element();
    }
    div()
        .look(
            Look::new()
                .bg(theme().primary.opacity(0.15))
                .flex()
                .aspect_square()
                .items_center()
                .justify_center()
                .rounded_t_inherit(),
        )
        .role(Role::Image)
        .aria_label(name.to_string())
        .child(
            ImageIcon::new().look(
                Look::new()
                    .text_color(theme().primary_ink.opacity(0.7))
                    .size_5(),
            ),
        )
        .into_any_element()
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

fn layout_of(files: &[FileRow]) -> String {
    let ids: Vec<&str> = files.iter().map(|file| file.id.as_str()).collect();
    ids.join("\n")
}

struct FileTile {
    key: Key,
    file: FileRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(FileTile);

impl FileTile {
    #[track_caller]
    pub fn new(file: FileRow, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            file,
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

impl RenderOnce for FileTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let preview = file_preview_of(&file.media_type, &file.name, file.local_preview.clone());
        let size_text = format_bytes(file.size, SIZE_DECIMALS);
        let remove_label = format!("Remove {}", file.name);
        let removed_id = file.id.clone();
        div()
            .look(cn([file_card_look(), presence.look()]))
            .child(preview)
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
                    .on_click(move |_| on_remove.call(removed_id.clone()))
                    .aria_label(remove_label)
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5().p_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(file.name.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(size_text),
                    ),
            )
            .carried(presence)
    }
}

struct FileGrid {
    key: Key,
    files: Vec<FileRow>,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(FileGrid);

impl FileGrid {
    #[track_caller]
    pub fn new(files: Vec<FileRow>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            files,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            files,
            motion,
            on_remove,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&files);
        slide.follow(&layout, &LAYOUT_TRANSITION, should_reduce_motion());
        let list = use_presence_list(
            window,
            cx,
            &files,
            |file: &FileRow| file.id.clone(),
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .md(|look| look.grid_cols(3)),
            )
            .children(rows.into_iter().map(|row| {
                FileTile::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .on_remove({
                        let on_remove = on_remove.clone();
                        move |event| on_remove.call(event)
                    })
            }))
    }
}

pub struct FileUpload12 {
    key: Key,
}

component!(FileUpload12);
ndekoui_gpui::default_new!(FileUpload12);

#[allow(dead_code)]
impl FileUpload12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            multiple: true,
            max_files: Some(MAX_FILES),
            max_size: Some(MAX_SIZE),
            initial_files: initial_files(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = tile_variants_of(should_reduce_motion());
        let rows = rows_of(&upload.files.read());
        let errors = upload.errors.read();
        let is_dragging = upload.is_dragging;
        let count = rows.len();
        let has_files = count > 0;
        let first_error = errors.first().cloned();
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
                                                        .child("Files")
                                                        .child(
                                                            div()
                                                                .look(count_look())
                                                                .child(count.to_string()),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().gap_2())
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Outline)
                                                                .size(ButtonSize::Sm)
                                                                .on_click({
                                                                    let actions = actions.clone();
                                                                    move |_| {
                                                                        actions.open_file_dialog()
                                                                    }
                                                                })
                                                                .child(
                                                                    UploadIcon::new().look(
                                                                        Look::new()
                                                                            .ml_neg_0p5()
                                                                            .size_3p5()
                                                                            .opacity(0.6),
                                                                    ),
                                                                )
                                                                .child("Add files"),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Outline)
                                                                .size(ButtonSize::Sm)
                                                                .on_click({
                                                                    let actions = actions.clone();
                                                                    move |_| actions.clear_files()
                                                                })
                                                                .child(
                                                                    Trash2Icon::new().look(
                                                                        Look::new()
                                                                            .ml_neg_0p5()
                                                                            .size_3p5()
                                                                            .opacity(0.6),
                                                                    ),
                                                                )
                                                                .child("Remove all"),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            FileGrid::new(rows, motion).on_remove(
                                                move |id: String| actions.remove_file(&id),
                                            ),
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
                                            .child("Drop your files here"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!(
                                                "Max {MAX_FILES} files · Up to {max_size_text}"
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
                                            .child("Select files"),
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
