use gpui::{Bounds, Corners, ImageSource, ImgResourceLoader, canvas, point, size};
use ndekoui_gpui::cropper::CropArea;
use ndekoui_gpui::paint::{natural_size, source_of};
use ndekoui_gpui::prelude::*;

/// The part of a picture that was kept.
#[derive(Clone, PartialEq)]
pub struct Cropped {
    pub source: String,
    pub area: CropArea,
}

fn paint_cropped(
    cropped: &Cropped,
    corner: Pixels,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let ImageSource::Resource(resource) = source_of(&cropped.source) else {
        return;
    };
    let Some(Ok(image)) = window.use_asset::<ImgResourceLoader>(&resource, cx) else {
        return;
    };
    let area = cropped.area;
    let (natural_width, natural_height) = natural_size(&cropped.source, &image);
    let scale = f32::from(bounds.size.width) / area.width as f32;
    let left = px(area.x as f32 * scale);
    let top = px(area.y as f32 * scale);
    let width = px(natural_width * scale);
    let height = px(natural_height * scale);
    let origin = bounds.origin - point(left, top);
    let whole = Bounds::new(origin, size(width, height));
    let corners = Corners::all(corner);
    let _ = window.paint_image(bounds, whole, corners, image, 0, false);
}

/// Fills its box with the kept part.
pub fn cropped_picture(cropped: Cropped, corner: Pixels) -> impl IntoElement {
    let paint = move |bounds, (), window: &mut Window, cx: &mut App| {
        paint_cropped(&cropped, corner, bounds, window, cx);
    };
    canvas(|_, _, _| (), paint).size_full()
}
