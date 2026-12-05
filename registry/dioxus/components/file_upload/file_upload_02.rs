use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleUserRoundIcon, XIcon};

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

/// A round button that shows the chosen avatar, with a remove badge.
#[component]
pub fn FileUpload02() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files.read();
    let preview_url = preview_of(&files);
    let file_name = name_of(&files);
    let image_id = id_of(&files);
    let has_image = image_id.is_some();
    let remove_image = move |_| {
        let Some(id) = image_id.clone() else {
            return;
        };
        actions.remove_file(&id);
    };
    rsx! {
        div { class: "flex flex-col items-center gap-2",
            div { class: "relative inline-flex",
                Button {
                    variant: ButtonVariant::Outline,
                    class: "size-16 overflow-hidden p-0",
                    onclick: move |_| actions.open_file_dialog(),
                    aria_label: avatar_action_of(has_image),
                    Avatar { class: "size-full bg-transparent ring-0",
                        if let Some(url) = preview_url {
                            AvatarImage { src: url, alt: "Preview of uploaded image" }
                        }
                        AvatarFallback { class: "bg-transparent",
                            CircleUserRoundIcon { class: "opacity-60" }
                        }
                    }
                }
                if has_image {
                    Button {
                        size: ButtonSize::Icon,
                        onclick: remove_image,
                        aria_label: "Remove image",
                        class: "border-background absolute -end-1 -top-1 size-6 border-2 ring-0",
                        XIcon { class: "size-3.5" }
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
                    aria_label: "Upload image file",
                    tabindex: "-1",
                }
            }
            if let Some(name) = file_name {
                p { class: "text-muted-foreground text-xs", "{name}" }
            }
        }
    }
}
