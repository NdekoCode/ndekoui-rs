//! The demo of cropper, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const CROP_IMAGE: &str = "/images/scenes/scene-03.svg";

#[component]
pub fn CropperDemo() -> Element {
    rsx! {
        div { class: "w-full",
            Cropper { class: "h-56", image: CROP_IMAGE,
                CropperDescription {}
                CropperImage {}
                CropperCropArea {}
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        CropperDemo {}
    }
}
