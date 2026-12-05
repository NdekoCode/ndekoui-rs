use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleUserRoundIcon, XIcon};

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
pub fn FileUpload03() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let is_dragging = upload.is_dragging;
    let preview_url = move || files.with(|files| preview_of(files));
    let file_name = move || files.with(|files| name_of(files));
    let has_image = move || preview_url().is_some();
    let remove_image = move |_| {
        let id = files.with_untracked(|files| id_of(files));
        let Some(id) = id else {
            return;
        };
        actions.remove_file(&id);
    };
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
                    data-filled=move || presence_of(has_image())
                    aria-label=move || avatar_action_of(has_image())
                >
                    {move || {
                        preview_url()
                            .map(|url| {
                                let style = background_of(&url);
                                view! {
                                    <div
                                        role="img"
                                        aria-label=file_name
                                        class="size-full bg-cover bg-center"
                                        style=style
                                    />
                                }
                            })
                    }}
                    <Show when=move || !has_image()>
                        <CircleUserRoundIcon class=AVATAR_ICON />
                    </Show>
                </button>
                <Show when=has_image>
                    <Button
                        size=ButtonSize::Icon
                        on_click=remove_image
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
        </div>
    }
}
