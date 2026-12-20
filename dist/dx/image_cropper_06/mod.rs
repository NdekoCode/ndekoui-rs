use dioxus::prelude::*;

use self::parts::placeholder_image::use_placeholder_image;
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const CROP_PADDING: f64 = 0.0;

/// A square cropper whose crop area fills it, with no padding.
#[component]
pub fn ImageCropper06() -> Element {
    let image = use_placeholder_image();

    rsx! {
        div { class: "flex w-full justify-center",
            if let Some(image) = image {
                Cropper {
                    class: "aspect-square size-80",
                    image,
                    crop_padding: CROP_PADDING,
                    CropperDescription {}
                    CropperImage {}
                    CropperCropArea { class: "border-primary border-4" }
                }
            } else {
                div {
                    aria_hidden: "true",
                    class: "bg-foreground/[0.04] aspect-square size-80 rounded-xl",
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
