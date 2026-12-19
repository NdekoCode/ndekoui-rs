use leptos::prelude::*;
use ndekoui_leptos::cropper::CropArea;

use super::parts::placeholder_image::use_placeholder_image;
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};

const CROP_PADDING: f64 = 20.0;

/// `JSON.stringify(area, null, 2)`.
fn crop_data_of(area: CropArea) -> String {
    let CropArea {
        x,
        y,
        width,
        height,
    } = area;
    format!("{{\n  \"x\": {x},\n  \"y\": {y},\n  \"width\": {width},\n  \"height\": {height}\n}}")
}

/// A cropper that shows the part of the image its crop area covers, in the
/// image's own pixels.
#[component]
pub fn ImageCropper10() -> impl IntoView {
    let image = use_placeholder_image();
    let crop_data = RwSignal::new(None::<CropArea>);
    let has_image = move || image.with(Option::is_some);
    let source = Signal::derive(move || image.get().unwrap_or_default());
    let set_crop_data = move |area: Option<CropArea>| crop_data.set(area);
    let crop_data_view = move || {
        let area = crop_data.get()?;
        let text = crop_data_of(area);
        let shown = view! {
            <pre class="bg-foreground/[0.025] hairline-ring ring-border overflow-auto rounded-xl px-4 py-3 font-mono text-xs tabular-nums">
                <code>{text}</code>
            </pre>
        };
        Some(shown)
    };

    view! {
        <div class="flex w-full flex-col gap-4">
            <Show
                when=has_image
                fallback=|| view! { <div aria-hidden="true" class="bg-foreground/[0.04] h-80 w-full rounded-xl"></div> }
            >
                <Cropper
                    class="h-80"
                    crop_padding=CROP_PADDING
                    image=source
                    on_crop_change=set_crop_data
                >
                    <CropperDescription />
                    <CropperImage />
                    <CropperCropArea />
                </Cropper>
            </Show>
            {crop_data_view}
        </div>
    }
}
