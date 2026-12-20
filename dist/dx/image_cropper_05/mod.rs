use dioxus::prelude::*;

use self::parts::placeholder_image::use_placeholder_image;
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

/// A cropper with a light mask in the card colour around the crop area.
#[component]
pub fn ImageCropper05() -> Element {
    let image = use_placeholder_image();

    rsx! {
        div { class: "w-full",
            if let Some(image) = image {
                Cropper { class: "h-80", image,
                    CropperDescription {}
                    CropperImage {}
                    CropperCropArea { class: "border-primary shadow-[0_0_0_9999px_color-mix(in_oklab,var(--card)_70%,transparent)]" }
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
