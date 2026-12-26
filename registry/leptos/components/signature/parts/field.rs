use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

pub fn focus_on(id: &str) {
    let found = document().get_element_by_id(id);
    let place = found.and_then(|element| element.dyn_into::<HtmlElement>().ok());
    if let Some(place) = place {
        let _ = place.focus();
    }
}
