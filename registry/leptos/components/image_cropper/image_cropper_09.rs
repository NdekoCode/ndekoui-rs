use leptos::prelude::*;

use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const MIN_ZOOM: f64 = 2.0;

const MAX_ZOOM: f64 = 10.0;

/// A cropper that zooms from 2x to 10x.
#[component]
pub fn ImageCropper09() -> impl IntoView {
    let image = use_placeholder_image();
    let has_image = move || image.with(Option::is_some);
    let source = Signal::derive(move || image.get().unwrap_or_default());

    view! {
        <div class="w-full">
            <Show
                when=has_image
                fallback=|| view! { <div aria-hidden="true" class="bg-foreground/[0.04] h-80 w-full rounded-xl"></div> }
            >
                <Cropper class="h-80" image=source min_zoom=MIN_ZOOM max_zoom=MAX_ZOOM>
                    <CropperDescription />
                    <CropperImage />
                    <CropperCropArea />
                </Cropper>
            </Show>
        </div>
    }
}
