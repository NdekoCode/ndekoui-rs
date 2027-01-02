use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

use super::parts::placeholder_image::use_placeholder_image;

pub struct ImageCropper04 {
    key: Key,
}

component!(ImageCropper04);
ndekoui_gpui::default_new!(ImageCropper04);

#[allow(dead_code)]
impl ImageCropper04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper04 {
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
                        .child(
                            CropperCropArea::new().look(Look::new().border_color(theme().primary)),
                        ),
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
