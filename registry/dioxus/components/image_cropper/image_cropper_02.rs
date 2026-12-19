use dioxus::prelude::*;

use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

/// Drags the image under the crop area, and zooms it with the wheel or a pinch.
#[component]
pub fn ImageCropper02() -> Element {
    let image = use_placeholder_image();

    rsx! {
        div { class: "w-full",
            if let Some(image) = image {
                Cropper { class: "h-80", image,
                    CropperDescription {}
                    CropperImage {}
                    CropperCropArea {}
                }
            } else {
                div {
                    aria_hidden: "true",
                    class: "bg-foreground/[0.04] h-80 w-full rounded-xl",
                }
            }
        }
    }
}
