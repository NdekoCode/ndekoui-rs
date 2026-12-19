use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::cropper::CropArea;

use super::parts::cropped_image::{cropped_url_of, use_cropped_url};
use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::button::Button;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

fn background_of(url: &str) -> String {
    format!("background-image:url({url})")
}

/// The cropped image, or an empty slot until there is one.
#[component]
fn CroppedPreview(#[prop(into)] url: Signal<Option<String>>) -> impl IntoView {
    move || {
        let Some(url) = url.get() else {
            return view! {
                <div class="bg-foreground/[0.04] text-muted-foreground flex aspect-square w-full shrink-0 items-center justify-center rounded-lg p-2 text-center text-xs">
                    "Image preview"
                </div>
            }
            .into_any();
        };
        let style = background_of(&url);
        view! {
            <div
                role="img"
                aria-label="Cropped result"
                class="hairline-ring ring-border aspect-square w-full shrink-0 rounded-lg bg-cover bg-center"
                style=style
            ></div>
        }
        .into_any()
    }
}

/// A cropper beside a button that crops the image and shows the result.
#[component]
pub fn ImageCropper11() -> impl IntoView {
    let image = use_placeholder_image();
    let crop_area = RwSignal::new(None::<CropArea>);
    let cropped_url = use_cropped_url();
    let has_image = move || image.with(Option::is_some);
    let source = Signal::derive(move || image.get().unwrap_or_default());
    let cannot_crop = Signal::derive(move || crop_area.with(Option::is_none));
    let set_crop_area = move |area: Option<CropArea>| crop_area.set(area);
    let crop_preview = move |_| {
        let url = image.get_untracked();
        let area = crop_area.get_untracked();
        let ready = url.zip(area);
        let Some((url, area)) = ready else {
            return;
        };
        spawn_local(async move {
            let made = cropped_url_of(&url, area).await;
            let _ = cropped_url.try_set(made);
        });
    };

    view! {
        <div class="flex w-full flex-col gap-4 md:flex-row">
            <Show
                when=has_image
                fallback=|| view! { <div aria-hidden="true" class="bg-foreground/[0.04] h-64 w-full rounded-xl md:flex-1"></div> }
            >
                <Cropper class="h-64 md:flex-1" image=source on_crop_change=set_crop_area>
                    <CropperDescription />
                    <CropperImage />
                    <CropperCropArea />
                </Cropper>
            </Show>
            <div class="flex w-28 flex-col gap-4">
                <Button on_click=crop_preview disabled=cannot_crop>
                    "Crop preview"
                </Button>
                <CroppedPreview url=cropped_url />
            </div>
        </div>
    }
}
