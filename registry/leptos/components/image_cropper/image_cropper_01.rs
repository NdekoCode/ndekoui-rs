use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::cropper::CropArea;
use ndekoui_leptos::icons::{ArrowLeftIcon, CircleUserRoundIcon, XIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::cropped_image::{cropped_url_of, use_cropped_url};
use super::parts::zoom_spring::use_zoom_spring;
use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogTitle, InitialFocusTarget, InteractionType,
};
use crate::components::ui::slider::Slider;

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

/// A round avatar slot: a picked or dropped image opens a dialog to drag
/// and zoom it under a crop area, and the part kept becomes the avatar.
#[component]
pub fn ImageCropper01() -> impl IntoView {
    let cropped_url = use_cropped_url();
    let is_dialog_open = RwSignal::new(false);
    let crop_area = RwSignal::new(None::<CropArea>);
    let target_zoom = RwSignal::new(MIN_ZOOM);
    let apply_button_id = StoredValue::new(use_id());
    let should_reduce_motion = use_prefers_reduced_motion();
    let zoom_spring = use_zoom_spring(MIN_ZOOM);
    let jump_to_zoom = move |next_zoom: f64| {
        target_zoom.set(next_zoom);
        zoom_spring.jump(next_zoom);
    };
    let start_cropping = Callback::new(move |_added: Vec<FileWithPreview>| {
        crop_area.set(None);
        jump_to_zoom(MIN_ZOOM);
        is_dialog_open.set(true);
    });
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        on_files_added: Some(start_cropping),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let is_dragging = upload.is_dragging;
    let preview_url = Signal::derive(move || files.with(|files| preview_of(files)));
    let has_preview = move || preview_url.with(Option::is_some);
    let has_no_preview = Signal::derive(move || preview_url.with(Option::is_none));
    let preview_source = Signal::derive(move || preview_url.get().unwrap_or_default());
    let has_cropped_image = move || cropped_url.with(Option::is_some);
    let slider_value = Signal::derive(move || vec![target_zoom.get()]);
    let close_dialog = move || is_dialog_open.set(false);
    let change_zoom_from_slider = move |values: Vec<f64>| {
        let next_zoom = first_value_of(&values);
        if should_reduce_motion.get_untracked() {
            jump_to_zoom(next_zoom);
            return;
        }
        target_zoom.set(next_zoom);
        zoom_spring.set(next_zoom);
    };
    let set_crop_area = move |area: Option<CropArea>| crop_area.set(area);
    let remove_cropped_image = move |_| cropped_url.set(None);
    let apply_crop = move |_| {
        let preview = preview_url.get_untracked();
        let area = crop_area.get_untracked();
        let ready = preview.zip(area);
        let Some((url, area)) = ready else {
            close_dialog();
            return;
        };
        spawn_local(async move {
            let made = cropped_url_of(&url, area).await;
            let _ = is_dialog_open.try_set(false);
            let Some(made) = made else {
                return;
            };
            let _ = cropped_url.try_set(Some(made));
        });
    };
    let focus_apply_button = Callback::new(move |_: Option<InteractionType>| {
        let id = apply_button_id.get_value();
        let found = document().get_element_by_id(&id);
        let Some(button) = found else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(button)
    });

    view! {
        <div class="flex flex-col items-center gap-2">
            <div class="relative inline-flex">
                <button
                    type="button"
                    class=DROP_AREA
                    on:click=move |_| actions.open_file_dialog()
                    on:dragenter=move |event| actions.handle_drag_enter(&event)
                    on:dragleave=move |event| actions.handle_drag_leave(&event)
                    on:dragover=move |event| actions.handle_drag_over(&event)
                    on:drop=move |event| actions.handle_drop(&event)
                    data-dragging=move || presence_of(is_dragging.get())
                    data-filled=move || presence_of(has_cropped_image())
                    aria-label=move || avatar_action_of(has_cropped_image())
                >
                    {move || {
                        cropped_url
                            .get()
                            .map(|url| {
                                let style = background_of(&url);
                                view! {
                                    <div
                                        role="img"
                                        aria-label="Your avatar"
                                        class="size-full bg-cover bg-center"
                                        style=style
                                    />
                                }
                            })
                    }}
                    <Show when=move || !has_cropped_image()>
                        <CircleUserRoundIcon class=AVATAR_ICON />
                    </Show>
                </button>
                <Show when=has_cropped_image>
                    <Button
                        size=ButtonSize::Icon
                        on_click=remove_cropped_image
                        attr:aria-label="Remove image"
                        class="border-background absolute -end-1 -top-1 size-6 border-2 ring-0"
                    >
                        <XIcon class="size-3.5" />
                    </Button>
                </Show>
                <input
                    type="file"
                    accept=actions.accept()
                    multiple=actions.multiple()
                    node_ref=actions.input_ref()
                    on:change=move |event| actions.handle_file_change(&event)
                    class="sr-only"
                    aria-label="Upload image file"
                    tabindex="-1"
                />
            </div>
            <Dialog open=is_dialog_open on_open_change=move |open: bool| is_dialog_open.set(open)>
                <DialogContent
                    show_close_button=false
                    initial_focus=focus_apply_button
                    class="gap-0 p-0 sm:max-w-140"
                >
                    <DialogDescription class="sr-only">
                        "Drag the image and zoom to choose the part to keep."
                    </DialogDescription>
                    <div class="flex items-center justify-between gap-2 p-4">
                        <div class="flex items-center gap-2">
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Icon
                                class="text-muted-foreground -my-1"
                                on_click=move |_| close_dialog()
                                attr:aria-label="Cancel"
                            >
                                <ArrowLeftIcon />
                            </Button>
                            <DialogTitle class="text-base">"Crop image"</DialogTitle>
                        </div>
                        <Button
                            attr:id=apply_button_id.get_value()
                            class="-my-1"
                            on_click=apply_crop
                            disabled=has_no_preview
                        >
                            "Apply"
                        </Button>
                    </div>
                    <Show when=has_preview>
                        <Cropper
                            class="h-96 rounded-none sm:h-120"
                            image=preview_source
                            zoom=zoom_spring.value()
                            min_zoom=MIN_ZOOM
                            max_zoom=MAX_ZOOM
                            on_crop_change=set_crop_area
                            on_zoom_change=jump_to_zoom
                        >
                            <CropperDescription />
                            <CropperImage />
                            <CropperCropArea />
                        </Cropper>
                    </Show>
                    <div class="px-4 py-6">
                        <div class="mx-auto flex w-full max-w-80 items-center gap-4">
                            <ZoomOutIcon class="text-muted-foreground size-4 shrink-0" />
                            <Slider
                                value=slider_value
                                min=MIN_ZOOM
                                max=MAX_ZOOM
                                step=ZOOM_STEP
                                on_value_change=change_zoom_from_slider
                                thumb_labels=vec!["Zoom".to_string()]
                            />
                            <ZoomInIcon class="text-muted-foreground size-4 shrink-0" />
                        </div>
                    </div>
                </DialogContent>
            </Dialog>
        </div>
    }
}
