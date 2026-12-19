use leptos::prelude::*;

use super::data::QUESTIONS;

const ANCHOR_PREFIX: &str = "faq-";

pub fn anchor_of(question_id: &str) -> String {
    format!("{ANCHOR_PREFIX}{question_id}")
}

fn question_id_of_hash(hash: &str) -> Option<&'static str> {
    let anchor = hash.replacen('#', "", 1);
    let found = QUESTIONS
        .iter()
        .find(|question| anchor_of(question.id) == anchor);
    found.map(|question| question.id)
}

/// The address of the page with the question as its hash.
pub fn link_of(question_id: &str) -> String {
    let location = window().location();
    let origin = location.origin().unwrap_or_default();
    let pathname = location.pathname().unwrap_or_default();
    let anchor = anchor_of(question_id);
    format!("{origin}{pathname}#{anchor}")
}

fn current_hash() -> String {
    let location = window().location();
    location.hash().unwrap_or_default()
}

/// The question the address links to, followed as its hash changes. None on the server and
/// while the page is first drawn, as React's server snapshot.
pub fn use_linked_question() -> Signal<Option<&'static str>> {
    let hash = RwSignal::new(String::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        hash.set(current_hash());
        let on_change = window_event_listener_untyped("hashchange", move |_| {
            hash.try_set(current_hash());
        });
        on_cleanup(move || on_change.remove());
    });
    Signal::derive(move || hash.with(|hash| question_id_of_hash(hash)))
}
