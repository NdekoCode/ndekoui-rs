use gpui::Role;
use ndekoui_gpui::icons::{CircleAlertIcon, ImageIcon, UploadIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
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
        .justify_center()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_4()
        .group("group")
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong)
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

pub struct FileUpload07 {
    key: Key,
}

component!(FileUpload07);
ndekoui_gpui::default_new!(FileUpload07);

#[allow(dead_code)]
impl FileUpload07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload07 {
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
                actions.drop_area(
                    div()
                        .look(drop_zone_look())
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
                                        .on_click({
                                            let actions = actions.clone();
                                            move |_| actions.open_file_dialog()
                                        })
                                        .child(
                                            UploadIcon::new()
                                                .look(Look::new().ml_neg_1().opacity(0.6)),
                                        )
                                        .child("Select images"),
                                ),
                        ),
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
            .child(
                div()
                    .look(Look::new().my_neg_1().flex().flex_col())
                    .children(list_rows.into_iter().map(|row| {
                        FileItem::new(row.item, row.presence, item_motion)
                            .key(row.key.clone())
                            .on_remove({
                                let actions = actions.clone();
                                move |id: String| actions.remove_file(&id)
                            })
                    })),
            )
            .when(has_several_files, |parent| {
                parent.child(
                    div().child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| actions.clear_files())
                            .child("Remove all files"),
                    ),
                )
            })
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
        let name = file.name.clone();
        let removed = file.id.clone();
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
                            .child(Thumbnail::new(file))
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

struct Thumbnail {
    key: Key,
    file: FileRow,
}

component!(Thumbnail);

impl Thumbnail {
    #[track_caller]
    pub fn new(file: FileRow) -> Self {
        Self {
            key: Key::here(),
            file,
        }
    }
}

impl RenderOnce for Thumbnail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { file, .. } = self;

        let Some(url) = file.preview else {
            return div()
                .look(
                    Look::new()
                        .bg(theme().primary.opacity(0.15))
                        .flex()
                        .size_10()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .role(Role::Image)
                .aria_label(file.name.clone())
                .child(
                    ImageIcon::new().look(
                        Look::new()
                            .text_color(theme().primary_ink.opacity(0.7))
                            .size_4(),
                    ),
                )
                .into_any_element();
        };
        div()
            .look(cn([
                Look::new()
                    .size_10()
                    .flex_shrink_0()
                    .rounded(theme().radius_lg)
                    .object_fit(ObjectFit::Cover),
                background_of(&url),
            ]))
            .role(Role::Image)
            .aria_label(file.name.clone())
            .into_any_element()
    }
}
