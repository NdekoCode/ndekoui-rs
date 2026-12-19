use leptos::prelude::*;

use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

/// A cropper with a round crop area, for avatars.
#[component]
pub fn ImageCropper07() -> impl IntoView {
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
                    <CropperCropArea class="rounded-full" />
                </Cropper>
            </Show>
        </div>
    }
}
