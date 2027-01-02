use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

use super::parts::placeholder_image::use_placeholder_image;

const CROP_PADDING: f64 = 0.0;

pub struct ImageCropper06 {
    key: Key,
}

component!(ImageCropper06);
ndekoui_gpui::default_new!(ImageCropper06);

#[allow(dead_code)]
impl ImageCropper06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let image = use_placeholder_image();

        div()
            .look(Look::new().flex().w_full().justify_center())
            .map(|parent| {
                if let Some(image) = image {
                    return parent.child(
                        Cropper::new()
                            .look(Look::new().aspect_square().size_80())
                            .image(image)
                            .crop_padding(CROP_PADDING)
                            .child(CropperDescription::new())
                            .child(CropperImage::new())
                            .child(
                                CropperCropArea::new()
                                    .look(Look::new().border_color(theme().primary).border_4()),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .aspect_square()
                                .size_80()
                                .rounded(theme().radius_xl),
                        )
                        .data("aria-hidden", true),
                )
            })
    }
}
