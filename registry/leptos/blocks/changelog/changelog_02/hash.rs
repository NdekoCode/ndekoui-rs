use leptos::prelude::*;

use super::data::ENTRIES;

const ANCHOR_PREFIX: &str = "changelog-";

pub fn anchor_of(entry_id: &str) -> String {
    format!("{ANCHOR_PREFIX}{entry_id}")
}

fn entry_id_of_hash(hash: &str) -> Option<&'static str> {
    let anchor = hash.replacen('#', "", 1);
    let found = ENTRIES.iter().find(|entry| anchor_of(entry.id) == anchor);
    found.map(|entry| entry.id)
}

/// The address of the page with the entry as its hash.
pub fn link_of(entry_id: &str) -> String {
    let location = window().location();
    let origin = location.origin().unwrap_or_default();
    let pathname = location.pathname().unwrap_or_default();
    let anchor = anchor_of(entry_id);
    format!("{origin}{pathname}#{anchor}")
}

fn current_hash() -> String {
    let location = window().location();
    location.hash().unwrap_or_default()
}

/// The entry the address links to, followed as its hash changes. None on the server and while
/// the page is first drawn, as React's server snapshot.
pub fn use_linked_entry() -> Signal<Option<&'static str>> {
    let hash = RwSignal::new(String::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        hash.set(current_hash());
        let on_change = window_event_listener_untyped("hashchange", move |_| {
            hash.try_set(current_hash());
        });
        on_cleanup(move || on_change.remove());
    });
    Signal::derive(move || hash.with(|hash| entry_id_of_hash(hash)))
}
