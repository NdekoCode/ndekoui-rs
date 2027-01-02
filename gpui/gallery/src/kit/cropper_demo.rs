use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const CROP_IMAGE: &str = "/images/scenes/scene-03.svg";

pub struct CropperDemo {
    key: Key,
}

component!(CropperDemo);
ndekoui_gpui::default_new!(CropperDemo);

#[allow(dead_code)]
impl CropperDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CropperDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(Look::new().w_full()).child(
            Cropper::new()
                .look(Look::new().h_56())
                .image(CROP_IMAGE)
                .child(CropperDescription::new())
                .child(CropperImage::new())
                .child(CropperCropArea::new()),
        )
    }
}
