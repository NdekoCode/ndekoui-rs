//! The search of the site, as `app/_site/site-search` draws it: a field in
//! the bar, or its icon on a narrow screen, that opens a palette over the
//! page. ⌘K or Ctrl+K opens and closes it from anywhere, and `/` opens it
//! while nothing is being typed.

mod recent_searches;
#[path = "../../../shared/site_search/search_copy.rs"]
mod search_copy;
#[path = "../../../shared/site_search/search_index.rs"]
mod search_index;
#[path = "../../../shared/site_search/search_keys.rs"]
mod search_keys;
#[path = "../../../shared/site_search/search_kinds.rs"]
mod search_kinds;
mod search_palette;
mod search_results;
#[path = "../../../shared/site_search/search_score.rs"]
mod search_score;
#[path = "../../../shared/site_search/search_sections.rs"]
mod search_sections;
mod search_trigger;

use dioxus::prelude::*;
use serde::Deserialize;

use self::recent_searches::{open_page, read_recent_searches};
use self::search_copy::recent_with;
use self::search_palette::SearchPalette;
use self::search_trigger::{SearchField, SearchIconButton};
use super::page_events::use_page_events;

/// Sends `toggle` on ⌘K or Ctrl+K, and `open` on `/` while nothing is being
/// typed, and keeps the browser from acting on them, until it receives
/// `null`.
const SHORTCUT_WATCH: &str = r#"
const fields = "input, textarea, select";
function isTypingTarget(target) {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  return target.matches(fields) || target.isContentEditable;
}
function isToggleShortcut(event) {
  const isKKey = event.key.toLowerCase() === "k";
  const hasCommand = event.metaKey || event.ctrlKey;
  const hasOtherModifier = event.altKey || event.shiftKey;
  const isPlainCommand = hasCommand && !hasOtherModifier;
  return isKKey && isPlainCommand;
}
function isSlashShortcut(event) {
  const isSlash = event.key === "/";
  const hasCommand = event.metaKey || event.ctrlKey;
  const hasModifier = hasCommand || event.altKey;
  const isBusy = hasModifier || isTypingTarget(event.target);
  return isSlash && !isBusy;
}
function followShortcuts(event) {
  if (event.repeat) {
    return;
  }
  if (isToggleShortcut(event)) {
    event.preventDefault();
    dioxus.send("toggle");
    return;
  }
  if (isSlashShortcut(event)) {
    event.preventDefault();
    dioxus.send("open");
  }
}
document.addEventListener("keydown", followShortcuts);
await dioxus.recv();
document.removeEventListener("keydown", followShortcuts);
"#;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Shortcut {
    Toggle,
    Open,
}

#[component]
pub fn SiteSearch() -> Element {
    let mut is_open = use_signal(|| false);
    let mut recent_searches = use_signal(Vec::new);
    // Read before the palette opens, so the recent searches come first in
    // its list from the start.
    use_future(move || async move {
        let stored = read_recent_searches().await;
        recent_searches.set(stored);
    });
    use_page_events(SHORTCUT_WATCH, move |shortcut: Shortcut| match shortcut {
        Shortcut::Toggle => is_open.toggle(),
        Shortcut::Open => is_open.set(true),
    });
    let open_search = move |()| is_open.set(true);
    // The palette leaves the page as it closes, so the search, which stays,
    // opens the page.
    let open_href = move |(query, href): (String, String)| {
        let kept = recent_with(&query, &recent_searches.peek());
        recent_searches.set(kept.clone());
        is_open.set(false);
        open_page(kept, href);
    };
    rsx! {
        SearchField { on_open: open_search }
        SearchIconButton { on_open: open_search }
        SearchPalette {
            open: is_open(),
            on_open_change: move |next_open| is_open.set(next_open),
            recent_searches,
            on_open_href: open_href,
        }
    }
}
