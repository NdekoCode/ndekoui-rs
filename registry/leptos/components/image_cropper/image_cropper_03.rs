use leptos::prelude::*;

use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const ASPECT_RATIO: f64 = 16.0 / 9.0;

/// A cropper whose crop area keeps a 16:9 ratio.
#[component]
pub fn ImageCropper03() -> impl IntoView {
    let image = use_placeholder_image();
    let has_image = move || image.with(Option::is_some);
    let source = Signal::derive(move || image.get().unwrap_or_default());

    view! {
        <div class="w-full">
            <Show
                when=has_image
                fallback=|| view! { <div aria-hidden="true" class="bg-foreground/[0.04] h-80 w-full rounded-xl"></div> }
            >
                <Cropper class="h-80" image=source aspect_ratio=ASPECT_RATIO>
                    <CropperDescription />
                    <CropperImage />
                    <CropperCropArea />
                </Cropper>
            </Show>
        </div>
    }
}
