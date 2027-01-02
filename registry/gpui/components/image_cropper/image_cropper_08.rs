use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::ui::slider::Slider;

use super::parts::placeholder_image::use_placeholder_image;
use super::parts::zoom_spring::use_zoom_spring;

const MIN_ZOOM: f64 = 1.0;

const MAX_ZOOM: f64 = 3.0;

const ZOOM_STEP: f64 = 0.1;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn zoom_label_of(zoom: f64) -> String {
    let tenths = (zoom * 10.0).round();
    let shortest = tenths / 10.0;
    format!("{shortest}x")
}

pub struct ImageCropper08 {
    key: Key,
}

component!(ImageCropper08);
ndekoui_gpui::default_new!(ImageCropper08);

#[allow(dead_code)]
impl ImageCropper08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let image = use_placeholder_image();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let target_zoom = use_signal(window, cx, || MIN_ZOOM);
        let zoom_spring = use_zoom_spring(window, cx, MIN_ZOOM);
        let slider_value = vec![target_zoom()];
        let thumb_labels = vec!["Zoom".to_string()];
        let zoom_label = zoom_label_of(target_zoom());
        let change_zoom_from_slider = {
            let target_zoom = target_zoom.clone();
            let zoom_spring = zoom_spring.clone();
            move |values: Vec<f64>| {
                let next_zoom = first_value_of(&values);
                target_zoom.set(next_zoom);
                if should_reduce_motion() {
                    zoom_spring.jump(next_zoom);
                    return;
                }
                zoom_spring.set(next_zoom);
            }
        };
        let follow_cropper_zoom = {
            let zoom_spring = zoom_spring.clone();
            move |next_zoom: f64| {
                target_zoom.set(next_zoom);
                zoom_spring.jump(next_zoom);
            }
        };

        div()
            .look(Look::new().flex().w_full().flex_col().gap_4())
            .map(|parent| {
                if let Some(image) = image {
                    return parent.child(
                        Cropper::new()
                            .look(Look::new().h_80())
                            .image(image)
                            .zoom(zoom_spring.value())
                            .min_zoom(MIN_ZOOM)
                            .max_zoom(MAX_ZOOM)
                            .on_zoom_change(follow_cropper_zoom)
                            .child(CropperDescription::new())
                            .child(CropperImage::new())
                            .child(CropperCropArea::new()),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .h_80()
                                .w_full()
                                .rounded(theme().radius_xl),
                        )
                        .data("aria-hidden", true),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w_80()
                            .items_center()
                            .gap_3(),
                    )
                    .child(
                        Slider::new()
                            .value(slider_value)
                            .min(MIN_ZOOM)
                            .max(MAX_ZOOM)
                            .step(ZOOM_STEP)
                            .on_value_change(change_zoom_from_slider)
                            .thumb_labels(thumb_labels),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .w_10()
                                    .flex_shrink_0()
                                    .text_right()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(zoom_label),
                    ),
            )
    }
}
