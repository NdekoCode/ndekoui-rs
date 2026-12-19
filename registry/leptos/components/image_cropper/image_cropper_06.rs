use leptos::prelude::*;

use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const CROP_PADDING: f64 = 0.0;

/// A square cropper whose crop area fills it, with no padding.
#[component]
pub fn ImageCropper06() -> impl IntoView {
    let image = use_placeholder_image();
    let has_image = move || image.with(Option::is_some);
    let source = Signal::derive(move || image.get().unwrap_or_default());

    view! {
        <div class="flex w-full justify-center">
            <Show
                when=has_image
                fallback=|| view! { <div aria-hidden="true" class="bg-foreground/[0.04] aspect-square size-80 rounded-xl"></div> }
            >
                <Cropper class="aspect-square size-80" image=source crop_padding=CROP_PADDING>
                    <CropperDescription />
                    <CropperImage />
                    <CropperCropArea class="border-primary border-4" />
                </Cropper>
            </Show>
        </div>
    }
}
