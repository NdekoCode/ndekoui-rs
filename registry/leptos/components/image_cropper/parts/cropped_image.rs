use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::futures::JsFuture;
use leptos::web_sys::js_sys::{Array, Function, Promise, Reflect};
use leptos::web_sys::{Blob, HtmlCanvasElement, HtmlImageElement, Url};
use ndekoui_leptos::cropper::CropArea;

const PNG: &str = "image/png";

/// `loadImage`: the image at `url`, once loaded for a canvas to read.
async fn load_image(url: &str) -> Option<HtmlImageElement> {
    let image = HtmlImageElement::new().ok()?;
    let loading = image.clone();
    let mut wait_for_load = |resolve: Function, reject: Function| {
        loading.set_onload(Some(&resolve));
        loading.set_onerror(Some(&reject));
        loading.set_cross_origin(Some("anonymous"));
        loading.set_src(url);
    };
    let promise = Promise::new(&mut wait_for_load);
    let loaded = JsFuture::from(promise).await;
    loaded.ok()?;
    Some(image)
}

/// Draws the part `area` of `image` at the top left of the canvas
/// `context`, as `drawImage` does.
fn draw_part(context: &JsValue, image: &HtmlImageElement, area: CropArea) -> Option<()> {
    let key = JsValue::from_str("drawImage");
    let found = Reflect::get(context, &key).ok()?;
    let draw_image = found.dyn_into::<Function>().ok()?;
    let x = f64::from(area.x);
    let y = f64::from(area.y);
    let width = f64::from(area.width);
    let height = f64::from(area.height);
    let arguments = Array::new();
    arguments.push(image);
    for value in [x, y, width, height, 0.0, 0.0, width, height] {
        let number = JsValue::from_f64(value);
        arguments.push(&number);
    }
    let drawn = Reflect::apply(&draw_image, context, &arguments);
    drawn.ok()?;
    Some(())
}

/// `canvas.toBlob(resolve, 'image/png')`: the canvas as a PNG, none when
/// the canvas cannot be read.
async fn blob_of(canvas: &HtmlCanvasElement) -> Option<Blob> {
    let mut ask_for_blob = |resolve: Function, _reject: Function| {
        let asked = canvas.to_blob_with_type(&resolve, PNG);
        if asked.is_err() {
            let _ = resolve.call1(&JsValue::NULL, &JsValue::NULL);
        }
    };
    let promise = Promise::new(&mut ask_for_blob);
    let settled = JsFuture::from(promise).await;
    let made = settled.ok()?;
    made.dyn_into::<Blob>().ok()
}

/// `croppedBlobOf`, as an address: a `blob:` URL of the part `area` of the
/// image at `url` as a PNG, none when the image cannot be read.
pub async fn cropped_url_of(url: &str, area: CropArea) -> Option<String> {
    let image = load_image(url).await?;
    let created = document().create_element("canvas").ok()?;
    let canvas = created.dyn_into::<HtmlCanvasElement>().ok()?;
    canvas.set_width(area.width);
    canvas.set_height(area.height);
    let asked = canvas.get_context("2d");
    let found = asked.ok().flatten()?;
    let context = JsValue::from(found);
    draw_part(&context, &image, area)?;
    let blob = blob_of(&canvas).await?;
    Url::create_object_url_with_blob(&blob).ok()
}

fn revoke(url: Option<String>) {
    let Some(url) = url else {
        return;
    };
    let _ = Url::revoke_object_url(&url);
}

/// The address of the cropped image, revoked when another replaces it or
/// the item goes, as React's effect revokes it.
pub fn use_cropped_url() -> RwSignal<Option<String>> {
    let cropped_url = RwSignal::new(None::<String>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let url = cropped_url.get();
        on_cleanup(move || revoke(url));
    });
    cropped_url
}
