use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

use super::parts::placeholder_image::use_placeholder_image;

const MIN_ZOOM: f64 = 2.0;

const MAX_ZOOM: f64 = 10.0;

pub struct ImageCropper09 {
    key: Key,
}

component!(ImageCropper09);
ndekoui_gpui::default_new!(ImageCropper09);

#[allow(dead_code)]
impl ImageCropper09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let image = use_placeholder_image();

        div().look(Look::new().w_full()).map(|parent| {
            if let Some(image) = image {
                return parent.child(
                    Cropper::new()
                        .look(Look::new().h_80())
                        .image(image)
                        .min_zoom(MIN_ZOOM)
                        .max_zoom(MAX_ZOOM)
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
    }
}
