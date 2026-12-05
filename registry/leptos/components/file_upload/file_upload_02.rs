use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleUserRoundIcon, XIcon};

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
pub fn FileUpload02() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let preview_url = move || files.with(|files| preview_of(files));
    let file_name = move || files.with(|files| name_of(files));
    let has_image = move || files.with(|files| !files.is_empty());
    let remove_image = move |_| {
        let id = files.with_untracked(|files| id_of(files));
        let Some(id) = id else {
            return;
        };
        actions.remove_file(&id);
    };
    let open_file_dialog = move |_| actions.open_file_dialog();
    view! {
        <div class="flex flex-col items-center gap-2">
            <div class="relative inline-flex">
                <Button
                    variant=ButtonVariant::Outline
                    class="size-16 overflow-hidden p-0"
                    on_click=open_file_dialog
                    attr:aria-label=move || avatar_action_of(has_image())
                >
                    <Avatar class="size-full bg-transparent ring-0">
                        {move || {
                            preview_url()
                                .map(|url| {
                                    view! {
                                        <AvatarImage src=url attr:alt="Preview of uploaded image" />
                                    }
                                })
                        }}
                        <AvatarFallback class="bg-transparent">
                            <CircleUserRoundIcon class="opacity-60" />
                        </AvatarFallback>
                    </Avatar>
                </Button>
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
            {move || {
                file_name()
                    .map(|name| {
                        view! { <p class="text-muted-foreground text-xs">{name}</p> }
                    })
            }}
        </div>
    }
}
