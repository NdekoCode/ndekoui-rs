//! The demo of cropper, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const CROP_IMAGE: &str = "/images/scenes/scene-03.svg";

#[component]
pub fn CropperDemo() -> impl IntoView {
    view! {
        <div class="w-full">
            <Cropper class="h-56" image=CROP_IMAGE>
                <CropperDescription />
                <CropperImage />
                <CropperCropArea />
            </Cropper>
        </div>
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <CropperDemo /> }.into_any()
}
