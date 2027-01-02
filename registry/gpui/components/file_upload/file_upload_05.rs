use gpui::Role;
use ndekoui_gpui::icons::{CircleAlertIcon, ImageIcon, UploadIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/svg+xml,image/png,image/jpeg,image/jpg,image/gif";

const MAX_SIZE: u64 = 2 * 1024 * 1024;

const SIZE_DECIMALS: i32 = 2;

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

fn presence_of(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some("true");
    }
    None
}

fn background_of(url: &str) -> Look {
    Look::new().picture(url)
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

fn name_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    let name = image.file.name();
    Some(name)
}

fn id_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    let id = image.id.clone();
    Some(id)
}

pub struct FileUpload05 {
    key: Key,
}

component!(FileUpload05);
ndekoui_gpui::default_new!(FileUpload05);

#[allow(dead_code)]
impl FileUpload05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            max_size: Some(MAX_SIZE),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let files = upload.files.read();
        let errors = upload.errors.read();
        let is_dragging = upload.is_dragging;
        let preview_url = preview_of(&files);
        let file_name = name_of(&files);
        let image_id = id_of(&files);
        let has_image = preview_url.is_some();
        let first_error = errors.first().cloned();
        let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
        let remove_image = {
            let actions = actions.clone();
            move |_| {
                let Some(id) = image_id.clone() else {
                    return;
                };
                actions.remove_file(&id);
            }
        };
        div()
            .look(Look::new().flex().w_full().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        actions
                            .drop_area(
                                div()
                                    .look(drop_zone_look())
                                    .data("dragging", presence_of(is_dragging()).is_some())
                                    .data("dragging=true", presence_of(is_dragging()).is_some())
                                    .map(|parent| {
                                        if let Some(url) = preview_url {
                                            return parent
                                                .child(
                                                    div()
                                                        .look(Look::new().absolute().inset_0().p_4())
                                                        .child(
                                                            div()
                                                                .look(
                                                                    cn([
                                                                        Look::new().size_full().object_fit(ObjectFit::Contain),
                                                                        background_of(&url),
                                                                    ]),
                                                                )
                                                                .role(Role::Image)
                                                                .when_some(
                                                                    file_name,
                                                                    |parent, text| parent.aria_label(text),
                                                                ),
                                                        ),
                                                );
                                        }
                                        parent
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
                                                            .child("Drop your image here"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(
                                                                format!("SVG, PNG, JPG or GIF (max. {max_size_text})"),
                                                            ),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .look(Look::new().mt_4())
                                                            .variant(ButtonVariant::Outline)
                                                            .on_click(move |_| actions.open_file_dialog())
                                                            .child(
                                                                UploadIcon::new().look(Look::new().ml_neg_1().opacity(0.6)),
                                                            )
                                                            .child("Select image"),
                                                    ),
                                            )
                                    }),
                            ),
                    )
                    .when(
                        has_image,
                        |parent| {
                            parent
                                .child(
                                    Button::new()
                                        .look(Look::new().absolute().right_3().top_3())
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::IconSm)
                                        .on_click(remove_image)
                                        .aria_label("Remove image")
                                        .child(XIcon::new()),
                                )
                        },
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
    }
}
