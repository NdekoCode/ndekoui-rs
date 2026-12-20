use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use self::parts::placeholder_image::use_placeholder_image;
use self::parts::zoom_spring::use_zoom_spring;
use crate::components::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::slider::Slider;

const MIN_ZOOM: f64 = 1.0;

const MAX_ZOOM: f64 = 3.0;

const ZOOM_STEP: f64 = 0.1;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

/// `zoomLabelOf`: the zoom with one decimal at most, as `1.5x` or `2x`.
fn zoom_label_of(zoom: f64) -> String {
    let tenths = (zoom * 10.0).round();
    let shortest = tenths / 10.0;
    format!("{shortest}x")
}

/// A cropper with a slider under it that springs the zoom to its value,
/// and a readout of the zoom.
#[component]
pub fn ImageCropper08() -> Element {
    let image = use_placeholder_image();
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut target_zoom = use_signal(|| MIN_ZOOM);
    let zoom_spring = use_zoom_spring(MIN_ZOOM);
    let slider_value = vec![target_zoom()];
    let thumb_labels = vec!["Zoom".to_string()];
    let zoom_label = zoom_label_of(target_zoom());
    let change_zoom_from_slider = move |values: Vec<f64>| {
        let next_zoom = first_value_of(&values);
        target_zoom.set(next_zoom);
        if should_reduce_motion() {
            zoom_spring.jump(next_zoom);
            return;
        }
        zoom_spring.set(next_zoom);
    };
    let follow_cropper_zoom = move |next_zoom: f64| {
        target_zoom.set(next_zoom);
        zoom_spring.jump(next_zoom);
    };

    rsx! {
        div { class: "flex w-full flex-col gap-4",
            if let Some(image) = image {
                Cropper {
                    class: "h-80",
                    image,
                    zoom: zoom_spring.value(),
                    min_zoom: MIN_ZOOM,
                    max_zoom: MAX_ZOOM,
                    on_zoom_change: follow_cropper_zoom,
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
            div { class: "mx-auto flex w-full max-w-80 items-center gap-3",
                Slider {
                    value: slider_value,
                    min: MIN_ZOOM,
                    max: MAX_ZOOM,
                    step: ZOOM_STEP,
                    on_value_change: change_zoom_from_slider,
                    thumb_labels,
                }
                output { class: "w-10 shrink-0 text-right text-[13px] font-medium tabular-nums",
                    "{zoom_label}"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
