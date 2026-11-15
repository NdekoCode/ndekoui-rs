//! The page's clipboard, as `navigator.clipboard` reaches it.

use js_sys::Reflect;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Clipboard;

const CLIPBOARD: &str = "clipboard";

/// Writes `text` to the clipboard, and says whether the browser accepted.
/// A page that has no clipboard, such as one served without HTTPS, refuses.
pub async fn write_text(text: &str) -> bool {
    let Some(clipboard) = page_clipboard() else {
        return false;
    };
    let promise = clipboard.write_text(text);
    let written = JsFuture::from(promise).await;
    written.is_ok()
}

/// The page's clipboard, when it has one.
fn page_clipboard() -> Option<Clipboard> {
    let navigator = window().navigator();
    let key = JsValue::from_str(CLIPBOARD);
    let found = Reflect::get(&navigator, &key).ok()?;
    found.dyn_into::<Clipboard>().ok()
}
