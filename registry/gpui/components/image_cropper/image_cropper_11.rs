use gpui::Role;
use ndekoui_gpui::cropper::CropArea;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

use super::parts::cropped_image::{Cropped, cropped_picture};
use super::parts::placeholder_image::use_placeholder_image;

struct CroppedPreview {
    key: Key,
    cropped: Option<Cropped>,
}

component!(CroppedPreview);

impl CroppedPreview {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            cropped: None,
        }
    }

    pub fn cropped(mut self, cropped: Option<Cropped>) -> Self {
        self.cropped = cropped;
        self
    }
}

impl RenderOnce for CroppedPreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { cropped, .. } = self;

        let Some(cropped) = cropped else {
            return div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.04))
                        .text_color(theme().muted_foreground)
                        .flex()
                        .aspect_square()
                        .w_full()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg)
                        .p_2()
                        .text_center()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Image preview")
                .into_any_element();
        };
        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .aspect_square()
                    .w_full()
                    .flex_shrink_0()
                    .rounded(theme().radius_lg),
            )
            .role(Role::Image)
            .aria_label("Cropped result")
            .child(cropped_picture(cropped, theme().radius_lg))
            .into_any_element()
    }
}

pub struct ImageCropper11 {
    key: Key,
}

component!(ImageCropper11);
ndekoui_gpui::default_new!(ImageCropper11);

#[allow(dead_code)]
impl ImageCropper11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let image = use_placeholder_image();
        let crop_area = use_signal(window, cx, || None::<CropArea>);
        let cropped = use_signal(window, cx, || None::<Cropped>);
        let can_crop = crop_area().is_some();
        let image_to_crop = image.clone();
        let crop_preview = {
            let crop_area = crop_area.clone();
            move |_| {
                let url = image_to_crop.clone();
                let ready = url.zip(crop_area());
                let Some((source, area)) = ready else {
                    return;
                };
                cropped.set(Some(Cropped { source, area }));
            }
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .gap_4()
                    .md(|look| look.flex_row()),
            )
            .map(|parent| {
                if let Some(image) = image {
                    return parent.child(
                        Cropper::new()
                            .look(Look::new().h_64().md(|look| look.flex_1()))
                            .image(image)
                            .on_crop_change(move |area: Option<CropArea>| crop_area.set(area))
                            .child(CropperDescription::new())
                            .child(CropperImage::new())
                            .child(CropperCropArea::new()),
                    );
                }
                parent.child(
                    div().look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .h_64()
                            .w_full()
                            .rounded(theme().radius_xl)
                            .md(|look| look.flex_1()),
                    ),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().w(rems(7.0)).flex_col().gap_4())
                    .child(
                        Button::new()
                            .on_click(crop_preview)
                            .disabled(!can_crop)
                            .child("Crop preview"),
                    )
                    .child(CroppedPreview::new().cropped(cropped())),
            )
    }
}
