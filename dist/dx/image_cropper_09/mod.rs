use dioxus::prelude::*;

use self::parts::placeholder_image::use_placeholder_image;
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const MIN_ZOOM: f64 = 2.0;

const MAX_ZOOM: f64 = 10.0;

/// A cropper that zooms from 2x to 10x.
#[component]
pub fn ImageCropper09() -> Element {
    let image = use_placeholder_image();

    rsx! {
        div { class: "w-full",
            if let Some(image) = image {
                Cropper {
                    class: "h-80",
                    image,
                    min_zoom: MIN_ZOOM,
                    max_zoom: MAX_ZOOM,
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
