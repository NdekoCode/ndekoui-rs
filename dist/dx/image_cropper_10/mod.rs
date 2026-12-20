use dioxus::prelude::*;
use ndekoui_dioxus::cropper::CropArea;

use self::parts::placeholder_image::use_placeholder_image;
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const CROP_PADDING: f64 = 20.0;

/// `JSON.stringify(area, null, 2)`.
fn crop_data_of(area: CropArea) -> String {
    let CropArea {
        x,
        y,
        width,
        height,
    } = area;
    format!("{{\n  \"x\": {x},\n  \"y\": {y},\n  \"width\": {width},\n  \"height\": {height}\n}}")
}

/// A cropper that shows the part of the image its crop area covers, in the
/// image's own pixels.
#[component]
pub fn ImageCropper10() -> Element {
    let image = use_placeholder_image();
    let mut crop_data = use_signal(|| None::<CropArea>);
    let crop_text = crop_data().map(crop_data_of);

    rsx! {
        div { class: "flex w-full flex-col gap-4",
            if let Some(image) = image {
                Cropper {
                    class: "h-80",
                    crop_padding: CROP_PADDING,
                    image,
                    on_crop_change: move |area: Option<CropArea>| crop_data.set(area),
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
            if let Some(text) = crop_text {
                pre { class: "bg-foreground/[0.025] hairline-ring ring-border overflow-auto rounded-xl px-4 py-3 font-mono text-xs tabular-nums",
                    code { "{text}" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
