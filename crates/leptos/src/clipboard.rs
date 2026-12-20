use js_sys::Reflect;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Clipboard;

const CLIPBOARD: &str = "clipboard";

pub async fn write_text(text: &str) -> bool {
    let Some(clipboard) = page_clipboard() else {
        return false;
    };
    let promise = clipboard.write_text(text);
    let written = JsFuture::from(promise).await;
    written.is_ok()
}

fn page_clipboard() -> Option<Clipboard> {
    let navigator = window().navigator();
    let key = JsValue::from_str(CLIPBOARD);
    let found = Reflect::get(&navigator, &key).ok()?;
    found.dyn_into::<Clipboard>().ok()
}
