use gpui::Empty;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/png,image/jpeg,image/webp";

const MAX_BYTES: u64 = 2 * 1024 * 1024;

fn picture_look() -> Look {
    Look::new()
        .size_full()
        .object_fit(ObjectFit::Cover)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureShape {
    Round,
    Square,
}

fn frame_of(shape: PictureShape) -> Look {
    match shape {
        PictureShape::Round => Look::new()
            .bg(theme().foreground.opacity(0.04))
            .text_color(theme().muted_foreground)
            .flex()
            .size_16()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded_full(),
        PictureShape::Square => Look::new()
            .bg(theme().foreground.opacity(0.04))
            .text_color(theme().muted_foreground)
            .flex()
            .size(rems(3.5))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(theme().radius_xl),
    }
}

fn action_of(has_picture: bool) -> &'static str {
    if has_picture {
        return "Replace";
    }
    "Upload"
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let picture = files.first()?;
    picture.preview.clone()
}

fn first_error_of(errors: &[String]) -> Option<String> {
    let error = errors.first()?;
    Some(error.clone())
}

pub struct PicturePicker {
    key: Key,
    shape: PictureShape,
    label: String,
    on_picture: EventHandler<Option<String>>,
    fallback: AnyElement,
}

component!(PicturePicker);

#[allow(dead_code)]
impl PicturePicker {
    #[track_caller]
    pub fn new(shape: PictureShape) -> Self {
        Self {
            key: Key::here(),
            shape,
            label: String::new(),
            on_picture: Callback::new(|_| {}),
            fallback: Empty.into_any_element(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_picture(mut self, on_picture: impl Fn(Option<String>) + 'static) -> Self {
        self.on_picture = Callback::new(on_picture);
        self
    }

    pub fn fallback(mut self, fallback: impl IntoElement) -> Self {
        self.fallback = fallback.into_any_element();
        self
    }
}

impl RenderOnce for PicturePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shape,
            label,
            on_picture,
            fallback,
            ..
        } = self;

        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_string(),
            max_size: Some(MAX_BYTES),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        use_effect(window, cx, {
            let upload = upload.clone();
            move || {
                let preview = preview_of(&upload.files.read());
                on_picture.call(preview);
            }
        });
        let picture = preview_of(&upload.files.read());
        let error = first_error_of(&upload.errors.read());
        let has_picture = picture.is_some();
        let action = action_of(has_picture);
        div()
            .look(Look::new().flex().items_center().gap_4())
            .child(div().look(frame_of(shape)).map(|parent| {
                if let Some(url) = picture {
                    let picture = img(url).look(picture_look()).aria_label(label.clone());
                    return parent.child(picture);
                }
                parent.child(fallback)
            }))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .items_start()
                            .gap_1p5(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                Button::new()
                                    .look(Look::new().rounded(theme().radius_md))
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let actions = actions.clone();
                                        move |_| actions.open_file_dialog()
                                    })
                                    .aria_label(format!("{action} {label}"))
                                    .child(action),
                            )
                            .when(has_picture, |parent| {
                                parent.child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| actions.clear_files())
                                        .aria_label(format!("Remove {label}"))
                                        .child("Remove"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .map(|parent| {
                                if let Some(error) = error {
                                    return parent.child(
                                        div()
                                            .look(Look::new().text_color(theme().destructive_ink))
                                            .child(error),
                                    );
                                }
                                parent.child("PNG, JPEG or WebP, up to 2 MB")
                            }),
                    ),
            )
    }
}
