use dioxus::prelude::*;
use ndekoui_dioxus::cropper::CropArea;
use ndekoui_dioxus::icons::{ArrowLeftIcon, CircleUserRoundIcon, XIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::cropped_image::{cropped_url_of, replace_cropped_url, use_cropped_url};
use self::parts::zoom_spring::{ZoomSpring, use_zoom_spring};
use crate::components::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogTitle, InitialFocusTarget, InteractionType,
};
use crate::components::slider::Slider;

const ACCEPTED_TYPES: &str = "image/*";

const MIN_ZOOM: f64 = 1.0;

const MAX_ZOOM: f64 = 3.0;

const ZOOM_STEP: f64 = 0.1;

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

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

/// `jumpToZoom`: the slider and the zoom go to `next_zoom` at once.
fn jump_to_zoom(mut target_zoom: Signal<f64>, zoom_spring: ZoomSpring, next_zoom: f64) {
    target_zoom.set(next_zoom);
    zoom_spring.jump(next_zoom);
}

/// A round avatar slot: a picked or dropped image opens a dialog to drag
/// and zoom it under a crop area, and the part kept becomes the avatar.
#[component]
pub fn ImageCropper01() -> Element {
    let cropped_url = use_cropped_url();
    let mut is_dialog_open = use_signal(|| false);
    let mut crop_area = use_signal(|| None::<CropArea>);
    let mut target_zoom = use_signal(|| MIN_ZOOM);
    let apply_button_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let zoom_spring = use_zoom_spring(MIN_ZOOM);
    let start_cropping = use_callback(move |_added: Vec<FileWithPreview>| {
        crop_area.set(None);
        jump_to_zoom(target_zoom, zoom_spring, MIN_ZOOM);
        is_dialog_open.set(true);
    });
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        on_files_added: Some(start_cropping),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let is_dragging = upload.is_dragging;
    let preview_url = preview_of(&upload.files.read());
    let has_preview = preview_url.is_some();
    let has_cropped_image = cropped_url().is_some();
    let slider_value = vec![target_zoom()];
    let thumb_labels = vec!["Zoom".to_string()];
    let focus_id = apply_button_id.clone();
    let focus_apply_button = use_callback(move |_: Option<InteractionType>| {
        let target_id = focus_id.clone();
        InitialFocusTarget::Element(target_id)
    });
    let change_zoom_from_slider = move |values: Vec<f64>| {
        let next_zoom = first_value_of(&values);
        if should_reduce_motion() {
            jump_to_zoom(target_zoom, zoom_spring, next_zoom);
            return;
        }
        target_zoom.set(next_zoom);
        zoom_spring.set(next_zoom);
    };
    let preview_to_crop = preview_url.clone();
    let apply_crop = move |_| {
        let preview = preview_to_crop.clone();
        let ready = preview.zip(crop_area());
        let Some((url, area)) = ready else {
            is_dialog_open.set(false);
            return;
        };
        spawn(async move {
            let made = cropped_url_of(url, area).await;
            is_dialog_open.set(false);
            let Some(made) = made else {
                return;
            };
            replace_cropped_url(cropped_url, Some(made));
        });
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
                    "data-filled": presence_of(has_cropped_image),
                    aria_label: avatar_action_of(has_cropped_image),
                    if let Some(url) = cropped_url() {
                        div {
                            role: "img",
                            aria_label: "Your avatar",
                            class: "size-full bg-cover bg-center",
                            style: background_of(&url),
                        }
                    } else {
                        CircleUserRoundIcon { class: AVATAR_ICON }
                    }
                }
                if has_cropped_image {
                    Button {
                        size: ButtonSize::Icon,
                        onclick: move |_| replace_cropped_url(cropped_url, None),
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
            Dialog {
                open: is_dialog_open(),
                on_open_change: move |open: bool| is_dialog_open.set(open),
                DialogContent {
                    show_close_button: false,
                    initial_focus: focus_apply_button,
                    class: "gap-0 p-0 sm:max-w-140",
                    DialogDescription { class: "sr-only", "Drag the image and zoom to choose the part to keep." }
                    div { class: "flex items-center justify-between gap-2 p-4",
                        div { class: "flex items-center gap-2",
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Icon,
                                class: "text-muted-foreground -my-1",
                                onclick: move |_| is_dialog_open.set(false),
                                aria_label: "Cancel",
                                ArrowLeftIcon {}
                            }
                            DialogTitle { class: "text-base", "Crop image" }
                        }
                        Button {
                            id: apply_button_id,
                            class: "-my-1",
                            onclick: apply_crop,
                            disabled: !has_preview,
                            "Apply"
                        }
                    }
                    if let Some(url) = preview_url {
                        Cropper {
                            class: "h-96 rounded-none sm:h-120",
                            image: url,
                            zoom: zoom_spring.value(),
                            min_zoom: MIN_ZOOM,
                            max_zoom: MAX_ZOOM,
                            on_crop_change: move |area: Option<CropArea>| crop_area.set(area),
                            on_zoom_change: move |next_zoom: f64| jump_to_zoom(target_zoom, zoom_spring, next_zoom),
                            CropperDescription {}
                            CropperImage {}
                            CropperCropArea {}
                        }
                    }
                    div { class: "px-4 py-6",
                        div { class: "mx-auto flex w-full max-w-80 items-center gap-4",
                            ZoomOutIcon { class: "text-muted-foreground size-4 shrink-0" }
                            Slider {
                                value: slider_value,
                                min: MIN_ZOOM,
                                max: MAX_ZOOM,
                                step: ZOOM_STEP,
                                on_value_change: change_zoom_from_slider,
                                thumb_labels,
                            }
                            ZoomInIcon { class: "text-muted-foreground size-4 shrink-0" }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
