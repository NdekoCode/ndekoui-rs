use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleUserRoundIcon, XIcon};

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize};

const ACCEPTED_TYPES: &str = "image/*";

const DROP_AREA: &str = "relative flex size-16 cursor-pointer items-center justify-center overflow-hidden rounded-full outline-none group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.04] motion-reduce:data-dragging:scale-100 active:scale-[0.97] motion-reduce:active:scale-100 hover:bg-foreground/[0.025] data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25 has-disabled:pointer-events-none has-disabled:opacity-50 data-filled:border-solid data-filled:border-border";

const AVATAR_ICON: &str = "text-muted-foreground size-4 transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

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

fn background_of(url: &str) -> String {
    format!("background-image:url({url})")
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

/// A round dashed slot that takes a dropped or picked image as the avatar.
#[component]
pub fn FileUpload03() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files.read();
    let is_dragging = upload.is_dragging;
    let preview_url = preview_of(&files);
    let file_name = name_of(&files);
    let image_id = id_of(&files);
    let has_image = preview_url.is_some();
    let remove_image = move |_| {
        let Some(id) = image_id.clone() else {
            return;
        };
        actions.remove_file(&id);
    };
    rsx! {
        div { class: "flex flex-col items-center gap-2",
            div { class: "relative inline-flex",
                button {
                    r#type: "button",
                    class: DROP_AREA,
                    onclick: move |_| actions.open_file_dialog(),
                    ondragenter: move |event| actions.handle_drag_enter(event),
                    ondragleave: move |event| actions.handle_drag_leave(event),
                    ondragover: move |event| actions.handle_drag_over(event),
                    ondrop: move |event| actions.handle_drop(event),
                    "data-dragging": presence_of(is_dragging()),
                    "data-filled": presence_of(has_image),
                    aria_label: avatar_action_of(has_image),
                    if let Some(url) = preview_url {
                        div {
                            role: "img",
                            aria_label: file_name,
                            class: "size-full bg-cover bg-center",
                            style: background_of(&url),
                        }
                    } else {
                        CircleUserRoundIcon { class: AVATAR_ICON }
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
        }
    }
}
