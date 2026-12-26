#![allow(dead_code, reason = "a page uses only some of the parts")]

use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function};
use leptos::web_sys::{Blob, BlobPropertyBag, HtmlElement, Url};
use ndekoui_leptos::effect::start_timeout;

const TEXT_TYPE: &str = "text/plain;charset=utf-8";

const PRINT_SCRIPT: &str = r#"
const frame = document.createElement("iframe");
frame.setAttribute("aria-hidden", "true");
frame.style.cssText = "position:fixed;width:0;height:0;border:0";
document.body.append(frame);
const page = frame.contentDocument;
const sheet = page.createElement("pre");
sheet.textContent = text;
page.body.append(sheet);
frame.contentWindow.addEventListener("afterprint", () => frame.remove());
frame.contentWindow.focus();
frame.contentWindow.print();
"#;

fn text_url_of(text: &str) -> Option<String> {
    let part = JsValue::from_str(text);
    let parts = Array::of1(&part);
    let options = BlobPropertyBag::new();
    options.set_type(TEXT_TYPE);
    let file = Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    Url::create_object_url_with_blob(&file).ok()
}

pub fn download_sheet(file_name: &str, text: &str) {
    let Some(url) = text_url_of(text) else {
        return;
    };
    let Ok(link) = document().create_element("a") else {
        return;
    };
    let _ = link.set_attribute("href", &url);
    let _ = link.set_attribute("download", file_name);
    let Ok(link) = link.dyn_into::<HtmlElement>() else {
        return;
    };
    link.click();
    start_timeout(
        move || {
            let _ = Url::revoke_object_url(&url);
        },
        0,
    );
}

pub fn print_sheet(text: &str) {
    let script = Function::new_with_args("text", PRINT_SCRIPT);
    let text = JsValue::from_str(text);
    let _ = script.call1(&JsValue::NULL, &text);
}
