use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

use super::option_list::keep_row_in_view;

fn element_of(id: &str) -> Option<HtmlElement> {
    let found = document().get_element_by_id(id)?;
    found.dyn_into::<HtmlElement>().ok()
}

pub fn use_active_row_in_view(list_id: String, row_id: Signal<Option<String>>) {
    Effect::new(move |_| {
        let Some(row_id) = row_id.get() else {
            return;
        };
        let Some(list) = element_of(&list_id) else {
            return;
        };
        let Some(row) = element_of(&row_id) else {
            return;
        };
        keep_row_in_view(&list, &row);
    });
}
