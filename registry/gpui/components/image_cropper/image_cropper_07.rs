use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

use super::parts::placeholder_image::use_placeholder_image;

pub struct ImageCropper07 {
    key: Key,
}

component!(ImageCropper07);
ndekoui_gpui::default_new!(ImageCropper07);

#[allow(dead_code)]
impl ImageCropper07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let image = use_placeholder_image();

        div().look(Look::new().w_full()).map(|parent| {
            if let Some(image) = image {
                return parent.child(
                    Cropper::new()
                        .look(Look::new().h_80())
                        .image(image)
                        .child(CropperDescription::new())
                        .child(CropperImage::new())
                        .child(CropperCropArea::new().look(Look::new().rounded_full())),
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
