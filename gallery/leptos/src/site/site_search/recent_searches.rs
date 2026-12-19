//! The last searches, kept in the browser as
//! `app/_site/site-search/recent-searches.ts` keeps them: a JSON list under
//! one key. Storage can be blocked (private windows, strict settings): the
//! search then has no history.

use js_sys::{Array, JSON};
use leptos::prelude::window;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Storage;

use super::search_copy::{MAX_RECENT_SEARCHES, RECENT_SEARCHES_KEY};

fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

/// The stored list, when it is one and holds only texts.
fn stored_searches() -> Option<Vec<String>> {
    let stored = storage()?.get_item(RECENT_SEARCHES_KEY).ok().flatten()?;
    let parsed = JSON::parse(&stored).ok()?;
    let list = parsed.dyn_into::<Array>().ok()?;
    let texts = list.iter().map(|item| item.as_string());
    texts.collect()
}

pub fn read_recent_searches() -> Vec<String> {
    let stored = stored_searches();
    let mut searches = stored.unwrap_or_default();
    searches.truncate(MAX_RECENT_SEARCHES);
    searches
}

pub fn store_recent_searches(searches: &[String]) {
    let list: Array = searches.iter().map(JsValue::from).collect();
    let Ok(text) = JSON::stringify(&list) else {
        return;
    };
    let text = String::from(text);
    if let Some(storage) = storage() {
        let _ = storage.set_item(RECENT_SEARCHES_KEY, &text);
    }
}
