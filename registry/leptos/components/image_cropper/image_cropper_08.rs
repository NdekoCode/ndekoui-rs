use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::parts::placeholder_image::use_placeholder_image;
use super::parts::zoom_spring::use_zoom_spring;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::ui::slider::Slider;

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
pub fn ImageCropper08() -> impl IntoView {
    let image = use_placeholder_image();
    let should_reduce_motion = use_prefers_reduced_motion();
    let target_zoom = RwSignal::new(MIN_ZOOM);
    let zoom_spring = use_zoom_spring(MIN_ZOOM);
    let has_image = move || image.with(Option::is_some);
    let source = Signal::derive(move || image.get().unwrap_or_default());
    let slider_value = Signal::derive(move || vec![target_zoom.get()]);
    let zoom_label = move || zoom_label_of(target_zoom.get());
    let change_zoom_from_slider = move |values: Vec<f64>| {
        let next_zoom = first_value_of(&values);
        target_zoom.set(next_zoom);
        if should_reduce_motion.get_untracked() {
            zoom_spring.jump(next_zoom);
            return;
        }
        zoom_spring.set(next_zoom);
    };
    let follow_cropper_zoom = move |next_zoom: f64| {
        target_zoom.set(next_zoom);
        zoom_spring.jump(next_zoom);
    };

    view! {
        <div class="flex w-full flex-col gap-4">
            <Show
                when=has_image
                fallback=|| view! { <div aria-hidden="true" class="bg-foreground/[0.04] h-80 w-full rounded-xl"></div> }
            >
                <Cropper
                    class="h-80"
                    image=source
                    zoom=zoom_spring.value()
                    min_zoom=MIN_ZOOM
                    max_zoom=MAX_ZOOM
                    on_zoom_change=follow_cropper_zoom
                >
                    <CropperDescription />
                    <CropperImage />
                    <CropperCropArea />
                </Cropper>
            </Show>
            <div class="mx-auto flex w-full max-w-80 items-center gap-3">
                <Slider
                    value=slider_value
                    min=MIN_ZOOM
                    max=MAX_ZOOM
                    step=ZOOM_STEP
                    on_value_change=change_zoom_from_slider
                    thumb_labels=vec!["Zoom".to_string()]
                />
                <output class="w-10 shrink-0 text-right text-[13px] font-medium tabular-nums">
                    {zoom_label}
                </output>
            </div>
        </div>
    }
}
