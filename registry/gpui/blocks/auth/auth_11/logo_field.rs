use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::parts::focus_title;

const ACCEPTED_TYPES: &str = "image/*";

const MAX_BYTES: u64 = 2 * 1024 * 1024;

fn tile_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .flex()
        .size_16()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .text_xl()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(white())
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

fn id_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    Some(image.id.clone())
}

fn upload_label_of(has_image: bool) -> &'static str {
    if has_image {
        return "Replace";
    }
    "Upload logo"
}

pub struct LogoTile {
    key: Key,
    initial: String,
    color: String,
    preview: Option<String>,
    look: Option<Look>,
}

component!(LogoTile);
ndekoui_gpui::default_new!(LogoTile);

#[allow(dead_code)]
impl LogoTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            initial: String::new(),
            color: String::new(),
            preview: None,
            look: None,
        }
    }

    pub fn initial(mut self, initial: impl Into<String>) -> Self {
        self.initial = initial.into();
        self
    }

    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }

    pub fn preview(mut self, preview: impl Into<String>) -> Self {
        self.preview = Some(preview.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for LogoTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            initial,
            color,
            preview,
            look,
            ..
        } = self;

        let extra = look.unwrap_or_default();
        let looks = cn([tile_look(), extra]);
        div()
            .look(cn([looks, Look::new().bg(css_color(&color))]))
            .data("aria-hidden", true)
            .map(|parent| {
                if let Some(url) = preview {
                    return parent.child(
                        img(url)
                            .look(Look::new().size_full().object_fit(ObjectFit::Cover))
                            .aria_label(""),
                    );
                }
                parent.child(
                    Swap::new()
                        .swap_key(initial.clone())
                        .content(move || initial.clone()),
                )
            })
    }
}

pub struct LogoField {
    key: Key,
    initial: String,
    color: String,
    preview: Signal<Option<String>>,
}

component!(LogoField);

#[allow(dead_code)]
impl LogoField {
    #[track_caller]
    pub fn new(preview: Signal<Option<String>>) -> Self {
        Self {
            key: Key::here(),
            initial: String::new(),
            color: String::new(),
            preview,
        }
    }

    pub fn initial(mut self, initial: impl Into<String>) -> Self {
        self.initial = initial.into();
        self
    }

    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }
}

impl RenderOnce for LogoField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            initial,
            color,
            preview,
            ..
        } = self;

        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            max_size: Some(MAX_BYTES),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let image_id = id_of(&upload.files.read());
        let has_image = preview.read().is_some();
        let problem = upload.errors.read().first().cloned();
        use_effect(window, cx, {
            let preview = preview.clone();
            move || {
                let next = preview_of(&upload.files.read());
                if next.is_some() {
                    preview.set(next);
                }
            }
        });
        let remove = {
            let actions = actions.clone();
            let preview = preview.clone();
            move |_| {
                if let Some(id) = image_id.clone() {
                    actions.remove_file(&id);
                }
                preview.set(None);
                focus_title();
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        LogoTile::new()
                            .initial(initial)
                            .color(color)
                            .when_some(preview(), |parent, preview| parent.preview(preview)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(Look::new().relative().flex().flex_wrap().gap_1p5())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| actions.open_file_dialog())
                                            .child(upload_label_of(has_image)),
                                    )
                                    .when(has_image, |parent| {
                                        parent.child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click(remove)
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
                                    .child("A square image, up to 2 MB"),
                            ),
                    ),
            )
            .when_some(problem, |parent, problem| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .role(Role::Alert)
                        .child(problem),
                )
            })
    }
}
