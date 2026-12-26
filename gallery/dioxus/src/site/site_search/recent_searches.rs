use dioxus::prelude::*;

use super::search_copy::{MAX_RECENT_SEARCHES, RECENT_SEARCHES_KEY};

const READ_SEARCHES: &str = r#"
const key = await dioxus.recv();
function readSearches() {
  try {
    const stored = window.localStorage.getItem(key);
    const parsed = JSON.parse(stored ?? "[]");
    const isList = Array.isArray(parsed);
    const isTextList = isList && parsed.every((item) => typeof item === "string");
    if (isTextList) {
      return parsed;
    }
    return [];
  } catch {
    return [];
  }
}
return readSearches();
"#;

const STORE_AND_OPEN: &str = r#"
const [key, searches, href] = await dioxus.recv();
try {
  window.localStorage.setItem(key, JSON.stringify(searches));
} catch {
  // Blocked storage: the search keeps working without a history.
}
window.location.assign(href);
"#;

pub async fn read_recent_searches() -> Vec<String> {
    let script = document::eval(READ_SEARCHES);
    let _ = script.send(RECENT_SEARCHES_KEY);
    let stored = script.join::<Vec<String>>().await;
    let mut searches = stored.unwrap_or_default();
    searches.truncate(MAX_RECENT_SEARCHES);
    searches
}

pub fn open_page(searches: Vec<String>, href: String) {
    let script = document::eval(STORE_AND_OPEN);
    let _ = script.send((RECENT_SEARCHES_KEY, searches, href));
}
