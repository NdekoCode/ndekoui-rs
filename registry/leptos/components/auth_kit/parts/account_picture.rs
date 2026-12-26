use leptos::prelude::*;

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
    label: &'static str,
    #[prop(into)] on_picture: Callback<Option<String>>,
    #[prop(into)] fallback: ViewFn,
) -> impl IntoView {
    let report = Callback::new(move |files: Vec<FileWithPreview>| {
        let preview = preview_of(&files);
        on_picture.run(preview);
    });
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_string(),
        max_size: Some(MAX_BYTES),
        on_files_change: Some(report),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let errors = upload.errors;
    let has_picture = move || files.with(|files| preview_of(files).is_some());
    let action = move || action_of(has_picture());
    let action_label = move || format!("{} {label}", action());
    let picture = move || {
        let url = files.with(|files| preview_of(files));
        let Some(url) = url else {
            return fallback.run();
        };
        view! { <img src=url alt=label class=PICTURE /> }.into_any()
    };
    let hint = move || {
        let error = errors.with(|errors| first_error_of(errors));
        let Some(error) = error else {
            return "PNG, JPEG or WebP, up to 2 MB".into_any();
        };
        view! { <span class="text-destructive-ink">{error}</span> }.into_any()
    };
    view! {
        <div class="flex items-center gap-4">
            <span class=frame_of(shape)>{picture}</span>
            <div class="flex min-w-0 flex-col items-start gap-1.5">
                <div class="flex items-center gap-1.5">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        class="rounded-md"
                        size=ButtonSize::Sm
                        on_click=move |_| actions.open_file_dialog()
                        attr:aria-label=action_label
                    >
                        {action}
                    </Button>
                    <Show when=has_picture>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=move |_| actions.clear_files()
                            attr:aria-label=format!("Remove {label}")
                        >
                            "Remove"
                        </Button>
                    </Show>
                </div>
                <p aria-live="polite" class="text-muted-foreground text-xs text-pretty">
                    {hint}
                </p>
            </div>
            <input
                type="file"
                accept=actions.accept()
                multiple=actions.multiple()
                node_ref=actions.input_ref()
                on:change=move |event| actions.handle_file_change(&event)
                class="sr-only"
                aria-label=label
                tabindex="-1"
            />
        </div>
    }
}
