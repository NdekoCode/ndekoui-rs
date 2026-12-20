//! The word that says the figures or the words of a demo are made up.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

/// The word that says the figures or the words of a demo are made up:
/// "Illustrative", "Sample quote".
#[component]
pub fn SampleNote(#[props(into)] text: String, #[props(into)] class: Option<String>) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["text-muted-foreground text-xs", &caller_classes]);
    rsx! {
        span { class: classes, "{text}" }
    }
}
