use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CircleAlertIcon, DownloadIcon, FileArchiveIcon, FileIcon, FileSpreadsheetIcon, FileTextIcon,
    HeadphonesIcon, ImageIcon, Trash2Icon, UploadCloudIcon, UploadIcon, VideoIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

fn file_icon_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_4()
}

fn drop_zone_look() -> Look {
    Look::new()
        .flex()
        .min_h_56()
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
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("files", |look| look.hidden())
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

fn row_action_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn table_frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn table_row_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .when_data("state=selected", |look| {
            look.bg(theme().primary.opacity(0.06))
        })
}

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

#[derive(Clone, Debug, PartialEq)]
struct FileRow {
    id: String,
    name: String,
    size: u64,
    media_type: String,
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
        FileKind::Image => ImageIcon::new().look(file_icon_look()).into_any_element(),
        FileKind::Other => FileIcon::new().look(file_icon_look()).into_any_element(),
    }
}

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

struct DownloadAction {
    key: Key,
    url: Option<String>,
    name: String,
}

component!(DownloadAction);

impl DownloadAction {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            url: None,
            name: String::new(),
        }
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

impl RenderOnce for DownloadAction {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { url, name, .. } = self;

        let Some(url) = url else {
            return Empty.into_any_element();
        };
        let label = format!("Download {name}");
        Button::new()
            .look(row_action_look())
            .size(ButtonSize::Icon)
            .variant(ButtonVariant::Ghost)
            .aria_label(label)
            .href(url)
            .download(name)
            .child(DownloadIcon::new())
            .into_any_element()
    }
}

struct FileTableRow {
    key: Key,
    file: FileRow,
    presence: PresenceRow,
    on_remove: EventHandler<String>,
}

component!(FileTableRow);

impl FileTableRow {
    #[track_caller]
    pub fn new(file: FileRow, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            file,
            presence,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileTableRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            presence,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, ROW_VARIANTS);
        let kind = kind_of(&file.media_type, &file.name);
        let type_label = type_label_of(&file.name);
        let size_text = format_bytes(file.size, SIZE_DECIMALS);
        let remove_label = format!("Remove {}", file.name);
        let removed_id = file.id.clone();
        html::table_row()
            .look(cn([table_row_look(), presence.look()]))
            .data("slot=table-row", true)
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .max_w_48()
                            .py_2()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(Look::new().flex_shrink_0())
                                    .data("aria-hidden", true)
                                    .child(file_icon_of(kind)),
                            )
                            .child(div().look(Look::new().truncate()).child(file.name.clone())),
                    ),
            )
            .child(
                TableCell::new()
                    .look(Look::new().text_color(theme().muted_foreground).py_2())
                    .child(type_label),
            )
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .py_2()
                            .text_right()
                            .tabular(),
                    )
                    .child(size_text),
            )
            .child(
                TableCell::new()
                    .look(Look::new().py_2().text_right().whitespace_nowrap())
                    .child(
                        DownloadAction::new()
                            .when_some(file.local_url.clone(), |parent, url| parent.url(url))
                            .name(file.name.clone()),
                    )
                    .child(
                        Button::new()
                            .look(row_action_look())
                            .size(ButtonSize::Icon)
                            .variant(ButtonVariant::Ghost)
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(removed_id.clone()))
                            .child(Trash2Icon::new()),
                    ),
            )
            .carried(presence)
    }
}

struct FileTable {
    key: Key,
    files: Vec<FileRow>,
    on_remove: EventHandler<String>,
}

component!(FileTable);

impl FileTable {
    #[track_caller]
    pub fn new(files: Vec<FileRow>) -> Self {
        Self {
            key: Key::here(),
            files,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            files, on_remove, ..
        } = self;

        let list = use_presence_list(
            window,
            cx,
            &files,
            |file: &FileRow| file.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        Table::new()
            .child(
                TableHeader::new().child(
                    TableRow::new()
                        .look(Look::new().hover(|look| look.bg(transparent_black())))
                        .child(TableHead::new().look(Look::new().h_9()).child("Name"))
                        .child(TableHead::new().look(Look::new().h_9()).child("Type"))
                        .child(
                            TableHead::new()
                                .look(Look::new().h_9().text_right())
                                .child("Size"),
                        )
                        .child(
                            TableHead::new()
                                .look(Look::new().h_9().w_0().text_right())
                                .child(div().look(Look::new().sr_only()).child("Actions")),
                        ),
                ),
            )
            .child(TableBody::new().children(rows.into_iter().map(|row| {
                FileTableRow::new(row.item, row.presence)
                    .key(row.key.clone())
                    .on_remove({
                        let on_remove = on_remove.clone();
                        move |event| on_remove.call(event)
                    })
            })))
    }
}

pub struct FileUpload11 {
    key: Key,
}

component!(FileUpload11);
ndekoui_gpui::default_new!(FileUpload11);

#[allow(dead_code)]
impl FileUpload11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            multiple: true,
            max_files: Some(MAX_FILES),
            max_size: Some(MAX_SIZE),
            initial_files: initial_files(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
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
                                        .child(FileIcon::new().look(Look::new().size_4())),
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
                                        .on_click({
                                            let actions = actions.clone();
                                            move |_| actions.open_file_dialog()
                                        })
                                        .child(
                                            UploadIcon::new()
                                                .look(Look::new().ml_neg_1().opacity(0.6)),
                                        )
                                        .child("Select files"),
                                ),
                        ),
                ),
            )
            .when(has_files, |parent| {
                parent
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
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
                                    .child(div().look(count_look()).child(count.to_string())),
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
                                                move |_| actions.open_file_dialog()
                                            })
                                            .child(UploadCloudIcon::new().look(
                                                Look::new().ml_neg_0p5().size_3p5().opacity(0.6),
                                            ))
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
                                            .child(Trash2Icon::new().look(
                                                Look::new().ml_neg_0p5().size_3p5().opacity(0.6),
                                            ))
                                            .child("Remove all"),
                                    ),
                            ),
                    )
                    .child(div().look(table_frame_look()).child(
                        FileTable::new(rows).on_remove(move |id: String| actions.remove_file(&id)),
                    ))
            })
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
