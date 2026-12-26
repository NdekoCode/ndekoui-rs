use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::parts::focus_title;

const ACCEPTED_TYPES: &str = "image/*";

const MAX_BYTES: u64 = 2 * 1024 * 1024;

const TILE: &str = "hairline-ring ring-foreground/10 flex size-16 shrink-0 items-center justify-center overflow-hidden rounded-xl text-xl font-semibold text-white transition-colors duration-200";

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

#[component]
pub fn LogoTile(
    initial: String,
    color: String,
    preview: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let extra = class.unwrap_or_default();
    let classes = cn(&[TILE, &extra]);
    rsx! {
        span { "aria-hidden": "true", class: classes, style: "background-color:{color}",
            if let Some(url) = preview {
                img { src: "{url}", alt: "", class: "size-full object-cover" }
            } else {
                Swap { swap_key: initial.clone(), "{initial}" }
            }
        }
    }
}

#[component]
pub fn LogoField(initial: String, color: String, mut preview: Signal<Option<String>>) -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        max_size: Some(MAX_BYTES),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let image_id = id_of(&upload.files.read());
    let has_image = preview.read().is_some();
    let problem = upload.errors.read().first().cloned();
    use_effect(move || {
        let next = preview_of(&upload.files.read());
        if next.is_some() {
            preview.set(next);
        }
    });
    let remove = move |_| {
        if let Some(id) = image_id.clone() {
            actions.remove_file(&id);
        }
        preview.set(None);
        focus_title();
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center gap-4",
                LogoTile { initial, color, preview: preview() }
                div { class: "flex flex-col gap-1.5",
                    div { class: "relative flex flex-wrap gap-1.5",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| actions.open_file_dialog(),
                            {upload_label_of(has_image)}
                        }
                        if has_image {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: remove,
                                "Remove"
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
                            aria_label: "Logo file",
                            tabindex: "-1",
                        }
                    }
                    p { class: "text-muted-foreground text-xs", "A square image, up to 2 MB" }
                }
            }
            if let Some(problem) = problem {
                p { role: "alert", class: "text-destructive-ink text-xs", "{problem}" }
            }
        }
    }
}
