use dioxus::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/png,image/jpeg,image/webp";

const MAX_BYTES: u64 = 2 * 1024 * 1024;

const PICTURE: &str = "size-full object-cover transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureShape {
    Round,
    Square,
}

fn frame_of(shape: PictureShape) -> &'static str {
    match shape {
        PictureShape::Round => {
            "bg-foreground/[0.04] text-muted-foreground flex size-16 shrink-0 items-center justify-center overflow-hidden rounded-full"
        }
        PictureShape::Square => {
            "bg-foreground/[0.04] text-muted-foreground flex size-14 shrink-0 items-center justify-center overflow-hidden rounded-xl"
        }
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

#[component]
pub fn PicturePicker(
    shape: PictureShape,
    #[props(into)] label: String,
    on_picture: EventHandler<Option<String>>,
    fallback: Element,
) -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_string(),
        max_size: Some(MAX_BYTES),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    use_effect(move || {
        let preview = preview_of(&upload.files.read());
        on_picture.call(preview);
    });
    let picture = preview_of(&upload.files.read());
    let error = first_error_of(&upload.errors.read());
    let has_picture = picture.is_some();
    let action = action_of(has_picture);
    rsx! {
        div { class: "flex items-center gap-4",
            span { class: frame_of(shape),
                if let Some(url) = picture {
                    img { src: url, alt: "{label}", class: PICTURE }
                } else {
                    {fallback}
                }
            }
            div { class: "flex min-w-0 flex-col items-start gap-1.5",
                div { class: "flex items-center gap-1.5",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        class: "rounded-md",
                        size: ButtonSize::Sm,
                        onclick: move |_| actions.open_file_dialog(),
                        aria_label: "{action} {label}",
                        "{action}"
                    }
                    if has_picture {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| actions.clear_files(),
                            aria_label: "Remove {label}",
                            "Remove"
                        }
                    }
                }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs text-pretty",
                    if let Some(error) = error {
                        span { class: "text-destructive-ink", "{error}" }
                    } else {
                        "PNG, JPEG or WebP, up to 2 MB"
                    }
                }
            }
            input {
                r#type: "file",
                accept: actions.accept(),
                multiple: actions.multiple(),
                "data-ndekoui-upload-input": actions.input_mark(),
                onmounted: move |event| actions.on_input_mounted(event),
                onchange: move |event| actions.handle_file_change(event),
                class: "sr-only",
                aria_label: "{label}",
                tabindex: "-1",
            }
        }
    }
}
