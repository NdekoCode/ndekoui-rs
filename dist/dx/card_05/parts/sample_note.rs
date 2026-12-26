use dioxus::prelude::*;
use ndekoui_dioxus::cn;

#[component]
pub fn SampleNote(#[props(into)] text: String, #[props(into)] class: Option<String>) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["text-muted-foreground text-xs", &caller_classes]);
    rsx! {
        span { class: classes, "{text}" }
    }
}
