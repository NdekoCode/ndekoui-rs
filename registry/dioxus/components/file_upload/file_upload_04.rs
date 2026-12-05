use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleAlertIcon, ImageUpIcon, XIcon};

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/*";

const MAX_SIZE: u64 = 5 * 1024 * 1024;

const SIZE_DECIMALS: i32 = 2;

const DROP_ZONE: &str = "relative flex min-h-52 cursor-pointer flex-col items-center justify-center overflow-hidden rounded-xl p-4 group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 hover:bg-foreground/[0.025] data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25 has-disabled:pointer-events-none has-disabled:opacity-50 data-filled:border-solid data-filled:border-border";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

fn presence_of(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some("true");
    }
    None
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

/// A zone you click or drop on that fills with the image, within a size limit.
#[component]
pub fn FileUpload04() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        max_size: Some(MAX_SIZE),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files.read();
    let errors = upload.errors.read();
    let is_dragging = upload.is_dragging;
    let preview_url = preview_of(&files);
    let file_name = name_of(&files);
    let image_id = id_of(&files);
    let has_image = preview_url.is_some();
    let first_error = errors.first().cloned();
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    let remove_image = move |_| {
        let Some(id) = image_id.clone() else {
            return;
        };
        actions.remove_file(&id);
    };
    rsx! {
        div { class: "flex w-full flex-col gap-2",
            div { class: "relative",
                div {
                    role: "button",
                    onclick: move |_| actions.open_file_dialog(),
                    ondragenter: move |event| actions.handle_drag_enter(event),
                    ondragleave: move |event| actions.handle_drag_leave(event),
                    ondragover: move |event| actions.handle_drag_over(event),
                    ondrop: move |event| actions.handle_drop(event),
                    "data-dragging": presence_of(is_dragging()),
                    "data-filled": presence_of(has_image),
                    class: DROP_ZONE,
                    input {
                        r#type: "file",
                        accept: actions.accept(),
                        multiple: actions.multiple(),
                        "data-ndekoui-upload-input": actions.input_mark(),
                        onmounted: move |event| actions.on_input_mounted(event),
                        onchange: move |event| actions.handle_file_change(event),
                        class: "sr-only",
                        aria_label: "Upload image file",
                    }
                    if let Some(url) = preview_url {
                        div {
                            role: "img",
                            aria_label: file_name,
                            class: "absolute inset-0 bg-cover bg-center",
                            style: background_of(&url),
                        }
                    } else {
                        div { class: "flex flex-col items-center justify-center px-4 py-3 text-center",
                            div { class: ICON_TILE, aria_hidden: "true",
                                ImageUpIcon { class: "size-4" }
                            }
                            p { class: "mb-1 text-[13px] font-medium",
                                "Drop your image here or click to browse"
                            }
                            p { class: "text-muted-foreground text-xs", "Max size: {max_size_text}" }
                        }
                    }
                }
                if has_image {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        onclick: remove_image,
                        aria_label: "Remove image",
                        class: "absolute end-3 top-3",
                        XIcon {}
                    }
                }
            }
            if let Some(error) = first_error {
                p {
                    role: "alert",
                    class: "text-destructive-ink flex items-center gap-1.5 text-xs",
                    CircleAlertIcon { class: "size-3.5 shrink-0" }
                    span { "{error}" }
                }
            }
        }
    }
}
