use ndekoui_gpui::cropper::CropArea;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

use super::parts::placeholder_image::use_placeholder_image;

const CROP_PADDING: f64 = 20.0;

fn crop_data_of(area: CropArea) -> String {
    let CropArea {
        x,
        y,
        width,
        height,
    } = area;
    format!("{{\n  \"x\": {x},\n  \"y\": {y},\n  \"width\": {width},\n  \"height\": {height}\n}}")
}

pub struct ImageCropper10 {
    key: Key,
}

component!(ImageCropper10);
ndekoui_gpui::default_new!(ImageCropper10);

#[allow(dead_code)]
impl ImageCropper10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let image = use_placeholder_image();
        let crop_data = use_signal(window, cx, || None::<CropArea>);
        let crop_text = crop_data().map(crop_data_of);

        div()
            .look(Look::new().flex().w_full().flex_col().gap_4())
            .map(|parent| {
                if let Some(image) = image {
                    return parent.child(
                        Cropper::new()
                            .look(Look::new().h_80())
                            .crop_padding(CROP_PADDING)
                            .image(image)
                            .on_crop_change(move |area: Option<CropArea>| crop_data.set(area))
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
            .when_some(crop_text, |parent, text| {
                parent.child(
                    html::inline()
                        .look(cn([
                            Look::new().font_family(MONO),
                            Look::new()
                                .bg(theme().foreground.opacity(0.025))
                                .ring(theme().hairline, theme().border)
                                .overflow_scroll()
                                .rounded(theme().radius_xl)
                                .px_4()
                                .py_3()
                                .font_family(MONO)
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        ]))
                        .child(div().look(Look::new().font_family(MONO)).child(text)),
                )
            })
    }
}
