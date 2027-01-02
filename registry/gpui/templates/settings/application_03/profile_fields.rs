use gpui::ClickEvent;
use ndekoui_gpui::file_drop::{FileData, FileInput, use_window_file_drop};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ImageUpIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::{Avatar, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::data::{PHOTO_MAX_BYTES, PHOTO_TYPES};
use super::settings_kit::{ErrorPresence, SettingsRow};

fn photo_problem_of(media_type: &str, size_bytes: u64) -> Option<&'static str> {
    let is_allowed_type = PHOTO_TYPES.contains(&media_type);
    if !is_allowed_type {
        return Some("Pick a PNG, JPEG or WebP image");
    }
    let max_bytes = u64::from(PHOTO_MAX_BYTES);
    let is_small_enough = size_bytes <= max_bytes;
    if !is_small_enough {
        return Some("Pick an image under 2 MB");
    }
    None
}

fn utf16_length_of(text: &str) -> usize {
    text.encode_utf16().count()
}

pub struct PhotoRow {
    key: Key,
    photo: String,
    seed: &'static str,
    error: Option<String>,
    on_photo_change: EventHandler<String>,
    on_error: EventHandler<Option<String>>,
}

component!(PhotoRow);
ndekoui_gpui::default_new!(PhotoRow);

#[allow(dead_code)]
impl PhotoRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            photo: String::new(),
            seed: "",
            error: None,
            on_photo_change: Callback::new(|_| {}),
            on_error: Callback::new(|_| {}),
        }
    }

    pub fn photo(mut self, photo: impl Into<String>) -> Self {
        self.photo = photo.into();
        self
    }

    pub fn seed(mut self, seed: &'static str) -> Self {
        self.seed = seed;
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn on_photo_change(mut self, on_photo_change: impl Fn(String) + 'static) -> Self {
        self.on_photo_change = Callback::new(on_photo_change);
        self
    }

    pub fn on_error(mut self, on_error: impl Fn(Option<String>) + 'static) -> Self {
        self.on_error = Callback::new(on_error);
        self
    }
}

impl RenderOnce for PhotoRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            photo,
            seed,
            error,
            on_photo_change,
            on_error,
            ..
        } = self;

        let error_id = use_id(window, cx);
        let has_photo = !photo.is_empty();
        let picker = use_window_file_drop(window, cx, true);
        let open_picker = move |_: ClickEvent| picker.open_picker();
        let pick_photo = {
            let on_error = on_error.clone();
            let on_photo_change = on_photo_change.clone();
            move |files: Vec<FileData>| {
                let Some(file) = files.into_iter().next() else {
                    return;
                };
                let problem = photo_problem_of(&file.media_type(), file.size());
                on_error.call(problem.map(str::to_string));
                if problem.is_some() {
                    return;
                }
                let path = file.path().to_string_lossy();
                on_photo_change.call(path.into_owned());
            }
        };
        let remove_photo = move |_: ClickEvent| {
            on_error.call(None);
            on_photo_change.call(String::new());
        };
        SettingsRow::new()
            .label("Photo")
            .line(
                "PNG, JPEG or WebP under 2 MB, shown on your tasks and comments".into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Avatar::new()
                            .look(Look::new().size_11())
                            .seed(seed)
                            .when(has_photo, |parent| {
                                parent.child(AvatarImage::new().src(photo).alt(""))
                            }),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(open_picker)
                            .child(ImageUpIcon::new())
                            .child("Upload photo"),
                    )
                    .when(has_photo, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(remove_photo)
                                .child("Remove"),
                        )
                    })
                    .child(
                        FileInput::new(picker)
                            .accept(PHOTO_TYPES.join(","))
                            .on_change(pick_photo),
                    ),
            )
            .child(
                ErrorPresence::new()
                    .id(error_id)
                    .when_some(error, |parent, error| parent.error(error)),
            )
    }
}

pub struct BioRow {
    key: Key,
    value: String,
    max_length: usize,
    on_value_change: EventHandler<String>,
}

component!(BioRow);
ndekoui_gpui::default_new!(BioRow);

#[allow(dead_code)]
impl BioRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            max_length: 0,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = max_length;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for BioRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            max_length,
            on_value_change,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let length = utf16_length_of(&value);
        let count_text = format!("{length} of {max_length}");
        let max_length_text = max_length.to_string();
        let label_for = field_id.clone();
        div()
            .look(Look::new().flex().flex_col().gap_2().px_4().py_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(label_for)
                            .child("Bio"),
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
                            .child(count_text),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_neg_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Two lines on your profile card, plain text"),
            )
            .child(
                Textarea::new()
                    .id(field_id)
                    .value(value)
                    .rows(2)
                    .maxlength(max_length_text)
                    .on_value_change(move |event| on_value_change.call(event)),
            )
    }
}
