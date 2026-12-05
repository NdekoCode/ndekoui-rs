use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleAlertIcon, ImageIcon, UploadIcon, XIcon};

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/svg+xml,image/png,image/jpeg,image/jpg,image/gif";

const MAX_SIZE: u64 = 2 * 1024 * 1024;

const SIZE_DECIMALS: i32 = 2;

const DROP_ZONE: &str = "relative flex min-h-52 flex-col items-center justify-center overflow-hidden rounded-xl p-4 group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25";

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

/// A drop zone with a select button that shows the image inside it.
#[component]
pub fn FileUpload05() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        max_size: Some(MAX_SIZE),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let errors = upload.errors;
    let is_dragging = upload.is_dragging;
    let preview_url = move || files.with(|files| preview_of(files));
    let file_name = move || files.with(|files| name_of(files));
    let has_image = move || preview_url().is_some();
    let first_error = move || errors.with(|errors| errors.first().cloned());
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    let remove_image = move |_| {
        let id = files.with_untracked(|files| id_of(files));
        let Some(id) = id else {
            return;
        };
        actions.remove_file(&id);
    };
    view! {
        <div class="flex w-full flex-col gap-2">
            <div class="relative">
                <div
                    on:dragenter=move |event| actions.handle_drag_enter(&event)
                    on:dragleave=move |event| actions.handle_drag_leave(&event)
                    on:dragover=move |event| actions.handle_drag_over(&event)
                    on:drop=move |event| actions.handle_drop(&event)
                    data-dragging=move || presence_of(is_dragging.get())
                    class=DROP_ZONE
                >
                    <input
                        type="file"
                        accept=actions.accept()
                        multiple=actions.multiple()
                        node_ref=actions.input_ref()
                        on:change=move |event| actions.handle_file_change(&event)
                        class="sr-only"
                        aria-label="Upload image file"
                    />
                    {move || {
                        preview_url()
                            .map(|url| {
                                let style = background_of(&url);
                                view! {
                                    <div class="absolute inset-0 p-4">
                                        <div
                                            role="img"
                                            aria-label=file_name
                                            class="size-full bg-contain bg-center bg-no-repeat"
                                            style=style
                                        />
                                    </div>
                                }
                            })
                    }}
                    <Show when=move || !has_image()>
                        <div class="flex flex-col items-center justify-center px-4 py-3 text-center">
                            <div class=ICON_TILE aria-hidden="true">
                                <ImageIcon class="size-4" />
                            </div>
                            <p class="mb-1 text-[13px] font-medium">"Drop your image here"</p>
                            <p class="text-muted-foreground text-xs">
                                "SVG, PNG, JPG or GIF (max. " {max_size_text.clone()} ")"
                            </p>
                            <Button
                                variant=ButtonVariant::Outline
                                class="mt-4"
                                on_click=move |_| actions.open_file_dialog()
                            >
                                <UploadIcon class="-ms-1 opacity-60" />
                                "Select image"
                            </Button>
                        </div>
                    </Show>
                </div>
                <Show when=has_image>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        on_click=remove_image
                        attr:aria-label="Remove image"
                        class="absolute end-3 top-3"
                    >
                        <XIcon />
                    </Button>
                </Show>
            </div>
            {move || {
                first_error()
                    .map(|error| {
                        view! {
                            <p
                                role="alert"
                                class="text-destructive-ink flex items-center gap-1.5 text-xs"
                            >
                                <CircleAlertIcon class="size-3.5 shrink-0" />
                                <span>{error}</span>
                            </p>
                        }
                    })
            }}
        </div>
    }
}
