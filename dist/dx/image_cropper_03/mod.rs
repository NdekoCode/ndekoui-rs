use dioxus::prelude::*;

use self::parts::placeholder_image::use_placeholder_image;
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const ASPECT_RATIO: f64 = 16.0 / 9.0;

/// A cropper whose crop area keeps a 16:9 ratio.
#[component]
pub fn ImageCropper03() -> Element {
    let image = use_placeholder_image();

    rsx! {
        div { class: "w-full",
            if let Some(image) = image {
                Cropper { class: "h-80", image, aspect_ratio: ASPECT_RATIO,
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

/// The parts this component shares with others of its category.
pub mod parts;
