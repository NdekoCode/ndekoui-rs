use dioxus::prelude::*;
use ndekoui_dioxus::cropper::CropArea;

use self::parts::cropped_image::{cropped_url_of, replace_cropped_url, use_cropped_url};
use self::parts::placeholder_image::use_placeholder_image;
use crate::components::button::Button;
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

fn background_of(url: &str) -> String {
    format!("background-image:url({url})")
}

/// The cropped image, or an empty slot until there is one.
#[component]
fn CroppedPreview(#[props(!optional)] url: Option<String>) -> Element {
    let Some(url) = url else {
        return rsx! {
            div { class: "bg-foreground/[0.04] text-muted-foreground flex aspect-square w-full shrink-0 items-center justify-center rounded-lg p-2 text-center text-xs",
                "Image preview"
            }
        };
    };
    rsx! {
        div {
            role: "img",
            aria_label: "Cropped result",
            class: "hairline-ring ring-border aspect-square w-full shrink-0 rounded-lg bg-cover bg-center",
            style: background_of(&url),
        }
    }
}

/// A cropper beside a button that crops the image and shows the result.
#[component]
pub fn ImageCropper11() -> Element {
    let image = use_placeholder_image();
    let mut crop_area = use_signal(|| None::<CropArea>);
    let cropped_url = use_cropped_url();
    let can_crop = crop_area().is_some();
    let image_to_crop = image.clone();
    let crop_preview = move |_| {
        let url = image_to_crop.clone();
        let ready = url.zip(crop_area());
        let Some((url, area)) = ready else {
            return;
        };
        spawn(async move {
            let made = cropped_url_of(url, area).await;
            replace_cropped_url(cropped_url, made);
        });
    };

    rsx! {
        div { class: "flex w-full flex-col gap-4 md:flex-row",
            if let Some(image) = image {
                Cropper {
                    class: "h-64 md:flex-1",
                    image,
                    on_crop_change: move |area: Option<CropArea>| crop_area.set(area),
                    CropperDescription {}
                    CropperImage {}
                    CropperCropArea {}
                }
            } else {
                div {
                    aria_hidden: "true",
                    class: "bg-foreground/[0.04] h-64 w-full rounded-xl md:flex-1",
                }
            }
            div { class: "flex w-28 flex-col gap-4",
                Button { onclick: crop_preview, disabled: !can_crop, "Crop preview" }
                CroppedPreview { url: cropped_url() }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
