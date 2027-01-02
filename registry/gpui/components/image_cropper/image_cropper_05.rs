use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

use super::parts::placeholder_image::use_placeholder_image;

pub struct ImageCropper05 {
    key: Key,
}

component!(ImageCropper05);
ndekoui_gpui::default_new!(ImageCropper05);

#[allow(dead_code)]
impl ImageCropper05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper05 {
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
                            CropperCropArea::new().look(
                                Look::new().border_color(theme().primary).shadow_css(&[
                                    BoxShadow::new(px(0.0), px(0.0), theme().card.opacity(0.7))
                                        .spread_radius(px(9999.0)),
                                ]),
                            ),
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
