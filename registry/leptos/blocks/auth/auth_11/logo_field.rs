use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)] initial: Signal<String>,
    #[prop(into)] color: Signal<String>,
    #[prop(into)] preview: Signal<Option<String>>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let fill = move || format!("background:{}", color.get());
    let content = move || {
        let Some(url) = preview.get() else {
            return view! { <Swap swap_key=initial>{move || initial.get()}</Swap> }.into_any();
        };
        view! { <img src=url alt="" class="size-full object-cover" /> }.into_any()
    };
    view! {
        <span aria-hidden="true" class=cn(&[TILE, class]) style=fill>
            {content}
        </span>
    }
}

#[component]
pub fn LogoField(
    #[prop(into)] initial: Signal<String>,
    #[prop(into)] color: Signal<String>,
    preview: RwSignal<Option<String>>,
) -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        max_size: Some(MAX_BYTES),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let errors = upload.errors;
    let has_image = Memo::new(move |_| preview.with(Option::is_some));
    Effect::new(move |_| {
        let next = files.with(|files| preview_of(files));
        if next.is_some() {
            preview.set(next);
        }
    });
    let remove = move |_: ev::MouseEvent| {
        let image_id = files.with_untracked(|files| id_of(files));
        if let Some(id) = image_id {
            actions.remove_file(&id);
        }
        preview.set(None);
        focus_title();
    };
    let remove_button = move || {
        has_image.get().then(|| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=remove
                >
                    "Remove"
                </Button>
            }
        })
    };
    let problem = move || {
        let problem = errors.with(|errors| errors.first().cloned())?;
        let shown = view! {
            <p role="alert" class="text-destructive-ink text-xs">
                {problem}
            </p>
        };
        Some(shown)
    };
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex items-center gap-4">
                <LogoTile initial=initial color=color preview=preview />
                <div class="flex flex-col gap-1.5">
                    <div class="relative flex flex-wrap gap-1.5">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| actions.open_file_dialog()
                        >
                            {move || upload_label_of(has_image.get())}
                        </Button>
                        {remove_button}
                        <input
                            type="file"
                            accept=actions.accept()
                            multiple=actions.multiple()
                            node_ref=actions.input_ref()
                            on:change=move |event| actions.handle_file_change(&event)
                            class="sr-only"
                            aria-label="Logo file"
                            tabindex="-1"
                        />
                    </div>
                    <p class="text-muted-foreground text-xs">"A square image, up to 2 MB"</p>
                </div>
            </div>
            {problem}
        </div>
    }
}
