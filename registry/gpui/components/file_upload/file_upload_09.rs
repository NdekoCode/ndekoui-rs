use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CircleAlertIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon, FileUpIcon,
    HeadphonesIcon, Icon, ImageIcon, VideoIcon, XIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileMetadata, FileUploadOptions, FileWithPreview, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MAX_SIZE: u64 = 100 * 1024 * 1024;

const MAX_FILES: usize = 10;

const SIZE_DECIMALS: i32 = 2;

const DOCUMENT_EXTENSIONS: [&str; 3] = [".pdf", ".doc", ".docx"];

const ARCHIVE_EXTENSIONS: [&str; 2] = [".zip", ".rar"];

const SPREADSHEET_EXTENSIONS: [&str; 2] = [".xls", ".xlsx"];

fn file_icon_look() -> Look {
    Look::new().size_4()
}

fn drop_zone_look() -> Look {
    Look::new()
        .flex()
        .min_h_40()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .p_4()
        .group("group")
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .has_data("disabled", |look| look.pointer_events_none().opacity(0.5))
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

fn row_icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn file_row_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_2()
        .pr_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

#[derive(Clone, PartialEq)]
struct FileRow {
    id: String,
    name: String,
    size: u64,
    media_type: String,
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

fn has_extension(name: &str, extensions: &[&str]) -> bool {
    extensions.iter().any(|extension| name.ends_with(extension))
}

fn is_document(media_type: &str, name: &str) -> bool {
    let is_pdf_type = media_type.contains("pdf");
    let is_word_type = media_type.contains("word");
    let has_document_extension = has_extension(name, &DOCUMENT_EXTENSIONS);
    is_pdf_type || is_word_type || has_document_extension
}

fn is_archive(media_type: &str, name: &str) -> bool {
    let is_zip_type = media_type.contains("zip");
    let is_archive_type = media_type.contains("archive");
    let has_archive_extension = has_extension(name, &ARCHIVE_EXTENSIONS);
    is_zip_type || is_archive_type || has_archive_extension
}

fn is_spreadsheet(media_type: &str, name: &str) -> bool {
    let is_excel_type = media_type.contains("excel");
    let is_xlsx_type = media_type.contains("xlsx");
    let has_spreadsheet_extension = has_extension(name, &SPREADSHEET_EXTENSIONS);
    is_excel_type || is_xlsx_type || has_spreadsheet_extension
}

fn file_icon_of(media_type: &str, name: &str) -> Icon {
    let name = name.to_lowercase();
    if is_document(media_type, &name) {
        return FileTextIcon;
    }
    if is_archive(media_type, &name) {
        return FileArchiveIcon;
    }
    if is_spreadsheet(media_type, &name) {
        return FileSpreadsheetIcon;
    }
    if media_type.starts_with("video/") {
        return VideoIcon;
    }
    if media_type.starts_with("audio/") {
        return HeadphonesIcon;
    }
    if media_type.starts_with("image/") {
        return ImageIcon;
    }
    FileIcon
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

pub struct FileUpload09 {
    key: Key,
}

component!(FileUpload09);
ndekoui_gpui::default_new!(FileUpload09);

#[allow(dead_code)]
impl FileUpload09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload09 {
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
        let item_motion = item_variants_of(should_reduce_motion());
        let files = upload.files.read();
        let errors = upload.errors.read();
        let is_dragging = upload.is_dragging;
        let has_several_files = files.len() > 1;
        let first_error = errors.first().cloned();
        let file_rows = rows_of(&files);
        let rows = use_presence_list(
            window,
            cx,
            &file_rows,
            |row: &FileRow| row.id.clone(),
            PresenceMode::Sync,
        );
        let list_rows = rows.rows();
        let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
        div()
            .look(Look::new().flex().w_full().flex_col().gap_2())
            .child(
                actions
                    .drop_area(
                        html::tag()
                            .look(drop_zone_look())
                            .role(Role::Button)
                            .on_click({
                                let actions = actions.clone();
                                move |_| actions.open_file_dialog()
                            })
                            .data("dragging", presence_of(is_dragging()).is_some())
                            .data("dragging=true", presence_of(is_dragging()).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .text_center(),
                                    )
                                    .child(
                                        div()
                                            .look(icon_tile_look())
                                            .data("aria-hidden", true)
                                            .child(FileUpIcon::new().look(Look::new().size_4())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mb_1()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Upload files"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .mb_2()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Drag and drop or click to browse"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground.opacity(0.75))
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(
                                                format!(
                                                    "All files · Max {MAX_FILES} files · Up to {max_size_text}"
                                                ),
                                            ),
                                    ),
                            ),
                    ),
            )
            .when_some(
                first_error,
                |parent, error| {
                    parent
                        .child(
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
                                .child(
                                    CircleAlertIcon::new()
                                        .look(Look::new().size_3p5().flex_shrink_0()),
                                )
                                .child(div().child(error)),
                        )
                },
            )
            .child(
                div()
                    .look(Look::new().my_neg_1().flex().flex_col())
                    .children(
                        list_rows
                            .into_iter()
                            .map(|row| {
                                FileItem::new(row.item, row.presence, item_motion)
                                    .key(row.key.clone())
                                    .on_remove({
                                        let actions = actions.clone();
                                        move |id: String| actions.remove_file(&id)
                                    })
                            }),
                    ),
            )
            .when(
                has_several_files,
                |parent| {
                    parent
                        .child(
                            div()
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| actions.clear_files())
                                        .child("Remove all files"),
                                ),
                        )
                },
            )
    }
}

struct FileItem {
    key: Key,
    file: FileRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(FileItem);

impl FileItem {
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

impl RenderOnce for FileItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let size_text = format_bytes(file.size, SIZE_DECIMALS);
        let file_icon = file_icon_of(&file.media_type, &file.name);
        let glyph = file_icon.draw().look(file_icon_look()).into_any_element();
        let name = file.name;
        let removed = file.id;
        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1().py_1(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(file_row_look())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3().overflow_hidden())
                            .child(
                                div()
                                    .look(row_icon_tile_look())
                                    .data("aria-hidden", true)
                                    .child(glyph),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(name.clone()),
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
                                            .child(size_text),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mr_neg_2()
                                    .hover(|look| look.text_color(theme().foreground)),
                            )
                            .size(ButtonSize::Icon)
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_remove.call(removed.clone()))
                            .aria_label(format!("Remove {name}"))
                            .child(XIcon::new()),
                    ),
            )
            .carried(presence)
    }
}
