use leptos::prelude::*;

use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

/// A cropper with a light mask in the card colour around the crop area.
#[component]
pub fn ImageCropper05() -> impl IntoView {
    let image = use_placeholder_image();
    let has_image = move || image.with(Option::is_some);
    let source = Signal::derive(move || image.get().unwrap_or_default());

    view! {
        <div class="w-full">
            <Show
                when=has_image
                fallback=|| view! { <div aria-hidden="true" class="bg-foreground/[0.04] h-80 w-full rounded-xl"></div> }
            >
                <Cropper class="h-80" image=source>
                    <CropperDescription />
                    <CropperImage />
                    <CropperCropArea class="border-primary shadow-[0_0_0_9999px_color-mix(in_oklab,var(--card)_70%,transparent)]" />
                </Cropper>
            </Show>
        </div>
    }
}
