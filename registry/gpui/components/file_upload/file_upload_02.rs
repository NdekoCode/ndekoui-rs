use ndekoui_gpui::icons::{CircleUserRoundIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/*";

fn avatar_action_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change image";
    }
    "Upload image"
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

pub struct FileUpload02 {
    key: Key,
}

component!(FileUpload02);
ndekoui_gpui::default_new!(FileUpload02);

#[allow(dead_code)]
impl FileUpload02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let files = upload.files.read();
        let preview_url = preview_of(&files);
        let file_name = name_of(&files);
        let image_id = id_of(&files);
        let has_image = image_id.is_some();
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
            .look(Look::new().flex().flex_col().items_center().gap_2())
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .child(
                        Button::new()
                            .look(Look::new().size_16().overflow_hidden().p_0())
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| actions.open_file_dialog())
                            .aria_label(avatar_action_of(has_image))
                            .child(
                                Avatar::new()
                                    .look(
                                        Look::new()
                                            .size_full()
                                            .bg(transparent_black())
                                            .ring_width(px(0.0)),
                                    )
                                    .when_some(preview_url, |parent, url| {
                                        parent.child(
                                            AvatarImage::new()
                                                .src(url)
                                                .alt("Preview of uploaded image"),
                                        )
                                    })
                                    .child(
                                        AvatarFallback::new()
                                            .look(Look::new().bg(transparent_black()))
                                            .child(
                                                CircleUserRoundIcon::new()
                                                    .look(Look::new().opacity(0.6)),
                                            ),
                                    ),
                            ),
                    )
                    .when(has_image, |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .border_color(theme().background)
                                        .absolute()
                                        .right_neg_1()
                                        .top_neg_1()
                                        .size_6()
                                        .border_2()
                                        .ring_width(px(0.0)),
                                )
                                .size(ButtonSize::Icon)
                                .on_click(remove_image)
                                .aria_label("Remove image")
                                .child(XIcon::new().look(Look::new().size_3p5())),
                        )
                    }),
            )
            .when_some(file_name, |parent, name| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(name),
                )
            })
    }
}
