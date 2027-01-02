use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleUserRoundIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize};

const ACCEPTED_TYPES: &str = "image/*";

fn drop_area_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_16()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_full()
        .group("group")
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .has_data("disabled", |look| look.pointer_events_none().opacity(0.5))
        .when_data("dragging", |look| {
            look.scale(1.04)
                .border_color(theme().primary.opacity(0.5))
                .bg(theme().primary.opacity(0.04))
        })
        .when_data("filled", |look| look.border_color(theme().border))
        .motion_reduce(|look| {
            look.active(|look| look.scale(1.0))
                .when_data("dragging", |look| look.scale(1.0))
        })
}

fn avatar_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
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

fn avatar_action_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change image";
    }
    "Upload image"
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

pub struct FileUpload03 {
    key: Key,
}

component!(FileUpload03);
ndekoui_gpui::default_new!(FileUpload03);

#[allow(dead_code)]
impl FileUpload03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let files = upload.files.read();
        let is_dragging = upload.is_dragging;
        let preview_url = preview_of(&files);
        let file_name = name_of(&files);
        let image_id = id_of(&files);
        let has_image = preview_url.is_some();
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
                        actions.drop_area(
                            html::button()
                                .look(drop_area_look())
                                .on_click(move |_| actions.open_file_dialog())
                                .data("dragging", presence_of(is_dragging()).is_some())
                                .data("dragging=true", presence_of(is_dragging()).is_some())
                                .data("filled", presence_of(has_image).is_some())
                                .data("filled=true", presence_of(has_image).is_some())
                                .aria_label(avatar_action_of(has_image))
                                .map(|parent| {
                                    if let Some(url) = preview_url {
                                        return parent.child(
                                            div()
                                                .look(cn([
                                                    Look::new()
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover),
                                                    background_of(&url),
                                                ]))
                                                .role(Role::Image)
                                                .when_some(file_name, |parent, text| {
                                                    parent.aria_label(text)
                                                }),
                                        );
                                    }
                                    parent
                                        .child(CircleUserRoundIcon::new().look(avatar_icon_look()))
                                }),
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
    }
}
